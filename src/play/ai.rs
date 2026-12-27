//! Computer players. Off the ball, attackers rate spots across the pitch and run
//! to the best one; defenders split into one presser, one cover and markers.
use crate::abilities::update_abilities;
use crate::dribble::{self, knock_on};
use crate::duel::{ai_slides, resolve_slides, update_pressure};
use crate::keeper::{clear_the_box, goal_kick, update_keeper};
use crate::luck::gen_range;
use crate::mind;
use crate::passing::{
    HIGH, aerial_safety, aerial_speed, arc_point, intercept, pass_safety, pass_speed, plan_pass,
    shot_speed, through_speed, travel_time,
};
use crate::squad::{BACK, FORMATIONS, FRONT, LEFT, RIGHT, archetype};
use crate::*;

const CENTER_Y: f32 = H * 0.5;
pub(crate) const GOAL_HALF: f32 = H * 0.15;

/// How much a team values each quality of a position. Kept per team so two
/// versions can be compared against each other in `--diagnose` matches.
#[derive(Clone, Copy)]
pub(crate) struct Weights {
    space: f32,
    lane: f32,
    danger: f32,
    spread: f32,
    shape: f32,
    travel: f32,
    box_run: f32,
    // How good a pass must look before giving up the ball.
    pub(crate) pass_threshold: f32,
    // What follows is a team's system. The defaults are plain football.
    /// The place everybody looks for first.
    pub(crate) feed: Option<usize>,
    /// How many of them chase the ball.
    pub(crate) pressers: usize,
    /// How much they like to go over the top, from 0 to 1.
    pub(crate) long_ball: f32,
    /// The furthest they shoot from.
    pub(crate) range: f32,
    /// Seconds of all-out attack after winning the ball.
    pub(crate) counter: f32,
    /// How far up the pitch they stand compared to others, as a share of its length.
    pub(crate) line: f32,
    /// Seconds between changes of formation. Zero keeps the one they have.
    pub(crate) shuffle: f32,
    /// The player at the back goes forward too.
    pub(crate) overload: bool,
    /// Skill they gain for every minute on the clock.
    pub(crate) late: f32,
    /// What the whole team likes to do, on top of what each of them does: see `Mind`.
    pub(crate) dribble: f32,
    pub(crate) one_two: f32,
    pub(crate) cross: f32,
    pub(crate) lead: f32,
    /// How much they would rather keep the ball than force it, from 0 to 1.
    pub(crate) patience: f32,
    /// How narrow they defend: 0 follows people, 1 guards the middle.
    pub(crate) compact: f32,
}

impl Default for Weights {
    fn default() -> Self {
        Self {
            space: 1.0,
            lane: 0.9,
            danger: 1.0,
            spread: 1.4,
            shape: 0.9,
            travel: 0.35,
            box_run: 0.9,
            pass_threshold: 0.62,
            feed: None,
            pressers: 1,
            long_ball: 0.0,
            range: 400.0,
            counter: 0.0,
            line: 0.0,
            shuffle: 0.0,
            overload: false,
            late: 0.0,
            dribble: 0.0,
            one_two: 0.0,
            cross: 0.0,
            lead: 0.0,
            patience: 0.0,
            compact: 0.0,
        }
    }
}

/// A value of a team's way of playing: what it is called, and how far it can go.
pub(crate) type Dial<'a> = (&'static str, &'a mut f32, (f32, f32));

impl Weights {
    /// Everything about a team that is a matter of more or less, for the test tools.
    pub(crate) fn parts(&mut self) -> [Dial<'_>; 13] {
        [
            ("Fussy passing", &mut self.pass_threshold, (0.3, 1.0)),
            ("Long balls", &mut self.long_ball, (0.0, 1.0)),
            ("Shooting range", &mut self.range, (200.0, 900.0)),
            ("Counter-attack", &mut self.counter, (0.0, 6.0)),
            ("How high up", &mut self.line, (-0.3, 0.3)),
            ("Reshuffle every", &mut self.shuffle, (0.0, 30.0)),
            ("Better with time", &mut self.late, (0.0, 0.3)),
            ("Dribbling", &mut self.dribble, (-1.0, 1.0)),
            ("One-twos", &mut self.one_two, (-1.0, 1.0)),
            ("Crosses", &mut self.cross, (-1.0, 1.0)),
            ("Calling runs", &mut self.lead, (-1.0, 1.0)),
            ("Patience", &mut self.patience, (0.0, 1.0)),
            ("Narrow defence", &mut self.compact, (0.0, 1.0)),
        ]
    }
}

pub(crate) fn clamp_pitch(pos: Vec2, r: f32) -> Vec2 {
    vec2(
        pos.x.clamp(32. + r, W - 32. - r),
        pos.y.clamp(34. + r, H - 34. - r),
    )
}

pub(crate) fn nrm(v: Vec2) -> Vec2 {
    if v.length_squared() > 0.001 {
        v.normalize()
    } else {
        vec2(1., 0.)
    }
}

pub(crate) fn player_speed(p: &Player) -> f32 {
    let mut speed = 81.0 + p.stats.speed * 19.0;
    if p.keeper {
        speed = speed.max(140.0 + p.stats.agility * 8.0);
    }
    if p.free_sprint > 0.0 {
        speed *= 1.2;
    }
    speed * (1.0 + p.snowball * 0.04 + p.blood * 0.03 + p.aura + p.pace).max(0.3) * p.mire
}

// The goal this side attacks.
pub(crate) fn target_goal(side: Side) -> Vec2 {
    let x = if side == Side::Home { W - 32. } else { 32. };
    vec2(x, CENTER_Y)
}

pub(crate) fn own_goal(side: Side) -> Vec2 {
    target_goal(side.other())
}

// The angle between the posts as seen from `pos`: small when far out or wide.
pub(crate) fn open_angle(side: Side, pos: Vec2) -> f32 {
    let goal = target_goal(side);
    let post = vec2(0.0, GOAL_HALF - BALL_R);
    (goal + post - pos).angle_between(goal - post - pos).abs()
}

// 0 to 1: how dangerous it is for `side` to have the ball at `pos`.
pub(crate) fn threat(side: Side, pos: Vec2) -> f32 {
    let closeness = (1.0 - pos.distance(target_goal(side)) / 800.0).clamp(0.0, 1.0);
    closeness * (0.35 + 0.65 * (open_angle(side, pos) / 0.9).min(1.0))
}

pub(crate) fn in_corner(side: Side, pos: Vec2) -> bool {
    (target_goal(side).x - pos.x).abs() < 170.0 && (pos.y - CENTER_Y).abs() > H * 0.28
}

fn is_wide_attack(side: Side, pos: Vec2) -> bool {
    (target_goal(side).x - pos.x).abs() < W * 0.36 && (pos.y - CENTER_Y).abs() > H * 0.20
}

/// A ball from a wide attacking position to a place in front of goal,
/// whether that is ahead of the passer or waiting for a cut-back.
pub(crate) fn is_cross_option(game: &Game, from: usize, receiver: Vec2) -> bool {
    let side = game.players[from].side;
    is_wide_attack(side, game.players[from].pos)
        && (receiver.y - CENTER_Y).abs() < H * 0.22
        && (target_goal(side).x - receiver.x).abs() < 300.0
}

// Where a player belongs when nothing better is on. The shape moves with the ball.
fn shape_target(
    index: usize,
    ball: Vec2,
    formation: usize,
    attacking: bool,
    weights: &Weights,
) -> Vec2 {
    let home = index < 5;
    let (x, y) = FORMATIONS[formation].spots[index % 5];
    let progress = if home { ball.x / W } else { 1.0 - ball.x / W } - 0.5;
    let shift = if attacking {
        progress * 0.60 + 0.06
    } else {
        progress * 0.40 - 0.05
    };
    let furthest = if index % 5 == BACK && !weights.overload {
        0.62
    } else {
        0.86
    };
    let line = if attacking {
        weights.line * 0.4
    } else {
        weights.line
    };
    let x = (x + shift + line).clamp(0.10, furthest);
    let y = (y + (ball.y / H - 0.5) * 0.2).clamp(0.14, 0.86);
    vec2(W * if home { x } else { 1.0 - x }, H * y)
}

fn formation_of(game: &Game, side: Side) -> usize {
    game.formations[side.idx()]
}

/// They have just won the ball and are breaking forward.
fn on_the_break(game: &Game, side: Side) -> bool {
    game.ball.last_side == side && game.since_turnover < game.weights[side.idx()].counter
}

/// Change velocity by at most `grip` per second, so nobody turns on the spot.
pub(crate) fn steer(p: &mut Player, wanted: Vec2, grip: f32, dt: f32) {
    p.vel += (wanted - p.vel).clamp_length_max(grip * p.footing * dt);
    if p.vel.length() > 15.0 {
        p.facing = nrm(p.vel);
    }
    p.pos = clamp_pitch(p.pos + p.vel * dt, PLAYER_R * 0.92);
}

pub(crate) fn move_toward(p: &mut Player, target: Vec2, speed: f32, dt: f32) {
    let delta = target - p.pos;
    // Slow down on arrival instead of overshooting and coming back.
    let speed = speed.min(delta.length() * 9.0);
    steer(p, delta.normalize_or_zero() * speed, 1500.0, dt);
}

// Distance from the straight line a-b to the nearest outfield opponent of `side`.
pub(crate) fn lane_clearance(players: &[Player], side: Side, a: Vec2, b: Vec2) -> f32 {
    let segment = b - a;
    let length_sq = segment.length_squared().max(1.0);
    players
        .iter()
        .filter(|p| p.side != side && !p.keeper)
        .map(|p| {
            let t = ((p.pos - a).dot(segment) / length_sq).clamp(0.0, 1.0);
            p.pos.distance(a + segment * t)
        })
        .fold(300.0_f32, f32::min)
}

pub(crate) fn nearest_opponent_to(game: &Game, side: Side, point: Vec2) -> f32 {
    game.players
        .iter()
        .filter(|p| p.side != side && !p.keeper)
        .map(|p| p.pos.distance(point))
        .fold(500.0_f32, f32::min)
}

// Rate spots over the whole pitch and return the best place to offer a pass.
fn support_spot(game: &Game, i: usize, ball: Vec2) -> Vec2 {
    let me = &game.players[i];
    let side = me.side;
    let weights = &game.weights[side.idx()];
    let base = shape_target(i, ball, formation_of(game, side), true, weights);
    let eager = archetype(me.role).eager;
    let danger = weights.danger
        * match i % 5 {
            BACK if !weights.overload => 0.1,
            FRONT => 1.1 + eager,
            _ => 0.9 + eager,
        };
    let star = weights.feed == Some(i % 5);
    let skill = &game.skill[side.idx()];
    let mind = mind::mind(game, i);
    let danger = danger
        + if star { 0.25 } else { 0.0 }
        + if i % 5 == BACK {
            0.0
        } else {
            0.25 * (mind.runs - 0.5)
        }
        + if on_the_break(game, side) && i % 5 != BACK {
            0.7
        } else {
            0.0
        };
    let teammates: Vec<Vec2> = game
        .players
        .iter()
        .enumerate()
        .filter(|(j, p)| *j != i && p.side == side && !p.keeper)
        .map(|(j, p)| {
            // Plan around where computer teammates are going, not where they are now.
            let moving = game.ball.carrier != Some(j) && p.run_timer > 0.0;
            if moving { p.run_target } else { p.pos }
        })
        .collect();
    // A teammate in trouble needs somebody close. The good ones see that.
    let trouble = if game.ball.carrier.is_some() {
        game.strain() * skill.teamwork
    } else {
        0.0
    };
    // And they stay out of the way of whoever is running at goal with it.
    let carrying = game.ball.carrier.map(|c| &game.players[c]);
    let their_way = carrying.map(|c| c.pos + nrm(c.vel) * 120.0);
    let rate = |spot: Vec2| {
        let crowding: f32 = teammates
            .iter()
            .map(|mate| (1.0 - mate.distance(spot) / 215.0).max(0.0))
            .sum();
        let range = spot.distance(ball);
        let out_of_range = ((range - 430.0) / 200.0).max(0.0) + ((130.0 - range) / 100.0).max(0.0);
        let mut score = weights.space * nearest_opponent_to(game, side, spot).min(170.0) / 170.0
            + weights.lane * lane_clearance(&game.players, side, ball, spot).min(80.0) / 80.0
            + danger * threat(side, spot)
            - weights.spread * crowding
            - weights.shape * spot.distance(base) / 400.0
            - weights.travel * spot.distance(me.pos) / 600.0
            - out_of_range;
        if in_corner(side, spot) {
            score -= 0.5;
        }
        if spot.distance(me.run_target) < 60.0 {
            score += 0.15;
        }
        score -= 0.45 * trouble * ((range - 240.0) / 200.0).max(0.0);
        if let Some(way) = their_way {
            score -= 0.5 * skill.teamwork * (1.0 - spot.distance(way) / 110.0).max(0.0);
        }
        score
    };
    let mut best = (base, rate(base));
    for column in 0..12 {
        for row in 0..8 {
            let spot = vec2(
                W * (0.08 + column as f32 * 0.0764),
                H * (0.12 + row as f32 * 0.1086),
            );
            let score = rate(spot);
            if score > best.1 {
                best = (spot, score);
            }
        }
    }
    // With the ball out wide, attack the near post, the far post and the penalty spot.
    if is_wide_attack(side, ball) && i % 5 != BACK {
        let goal = target_goal(side);
        let flank = (ball.y - CENTER_Y).signum();
        for (depth, across) in [(95.0, 75.0), (95.0, -100.0), (185.0, -10.0)] {
            let spot = goal + vec2(-side.sign() * depth, flank * across);
            let score = rate(spot) + weights.box_run;
            if score > best.1 {
                best = (spot, score);
            }
        }
    }
    best.0
}

struct Order {
    player: usize,
    target: Vec2,
    mark: Option<usize>,
    pressing: bool,
}

// Share out the defending: one player presses, one covers behind them, and the
// rest each take the most dangerous opponent still free.
fn defensive_orders(
    game: &Game,
    side: Side,
    focus: Vec2,
    focus_player: Option<usize>,
    controlled: Option<usize>,
) -> Vec<Order> {
    let goal = own_goal(side);
    let skill = game.skill[side.idx()];
    let ours = |i: usize| {
        let p = &game.players[i];
        p.side == side && !p.keeper && p.stun_timer <= 0.0
    };
    let mut free: Vec<usize> = (0..10)
        .filter(|i| ours(*i) && Some(*i) != controlled)
        .collect();
    let mut orders = Vec::new();
    let mut give = |target: Vec2, mark: Option<usize>, pressing: bool, prefer_anchor: bool| {
        // Staying on the same opponent is worth 35 pixels, so jobs do not flicker.
        let cost = |i: usize| {
            let p = &game.players[i];
            let same = mark.is_some() && p.mark == mark;
            let anchor = prefer_anchor && i % 5 == BACK;
            p.pos.distance(target) - if same { 35.0 } else { 0.0 } - if anchor { 60.0 } else { 0.0 }
        };
        let nearest = (0..free.len()).min_by(|a, b| cost(free[*a]).total_cmp(&cost(free[*b])));
        if let Some(slot) = nearest {
            orders.push(Order {
                player: free.swap_remove(slot),
                target,
                mark,
                pressing,
            });
        }
    };
    let human_presses =
        controlled.is_some_and(|c| ours(c) && game.players[c].pos.distance(focus) < 85.0);
    if !human_presses {
        let target = if game.ball.carrier.is_some() {
            focus + nrm(goal - focus) * skill.pressing_gap()
        } else {
            focus
        };
        give(target, focus_player, true, false);
    }
    if game.weights[side.idx()].pressers > 1 {
        // The second one comes from behind, so there is no way back.
        give(focus - nrm(goal - focus) * 42.0, None, true, false);
    }
    let depth = (focus.distance(goal) * 0.5).min(165.0);
    give(focus + nrm(goal - focus) * depth, None, false, true);

    let mut threats: Vec<usize> = (0..10)
        .filter(|i| {
            let p = &game.players[*i];
            p.side != side && !p.keeper && Some(*i) != focus_player
        })
        .collect();
    let danger = |i: usize| threat(side.other(), game.players[i].pos);
    threats.sort_by(|a, b| danger(*b).total_cmp(&danger(*a)));
    for t in threats {
        let pos = game.players[t].pos;
        // Goal side of the opponent and a step toward the ball.
        let tight =
            pos + nrm(goal - pos) * skill.marking_gap() + nrm(focus - pos) * 30.0 * skill.defence;
        // Far from goal, guard the space in front of goal instead of following.
        let far = ((pos.distance(goal) - W * 0.45) / (W * 0.25)).clamp(0.0, 1.0);
        // That space is narrow: protect the middle, and leave the wings.
        let zone = vec2(
            goal.x + (focus.x - goal.x) * (0.35 + game.weights[side.idx()].line),
            pos.y + (CENTER_Y - pos.y) * 0.4,
        );
        // Weaker teams hold their shape more than they follow anyone.
        // Nobody can keep an eye on a ghost.
        let unseen = game.players[t].has(Ability::Ghost) as u8 as f32;
        let loose = (far * 0.7)
            .max(0.8 - 0.6 * skill.defence)
            .max(0.75 * game.weights[side.idx()].compact)
            .max(0.85 * unseen);
        give(tight.lerp(zone, loose), Some(t), false, false);
    }
    orders
}

fn dribble_direction(game: &Game, i: usize) -> Vec2 {
    let p = &game.players[i];
    let (side, pos) = (p.side, p.pos);
    let rate = |direction: Vec2| {
        let wanted = pos + direction * 130.0;
        let point = clamp_pitch(wanted, PLAYER_R);
        let mut score = 0.9 * nearest_opponent_to(game, side, point).min(170.0) / 170.0
            + 0.7 * lane_clearance(&game.players, side, pos, point).min(70.0) / 70.0
            + 3.2 * (threat(side, point) - threat(side, pos))
            + 0.18 * direction.dot(p.facing)
            + 0.15 * direction.x * side.sign()
            - 1.2 * wanted.distance(point) / 130.0;
        if in_corner(side, point) {
            score -= 1.0;
        }
        score
    };
    (0..16)
        .map(|k| Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.0))
        .max_by(|a, b| rate(*a).total_cmp(&rate(*b)))
        .unwrap_or(vec2(side.sign(), 0.0))
}

struct ShotPlan {
    point: Vec2,
    bow: f32,
    clear: f32,
}

// The emptiest part of the goal and the path there: straight, or curled around
// whoever is in the way.
fn plan_shot(game: &Game, i: usize) -> ShotPlan {
    let p = &game.players[i];
    let goal = target_goal(p.side);
    let keeper = game.players[if p.side == Side::Home { 9 } else { 4 }].pos;
    let curl = p.max_curl(true);
    let mut best = ShotPlan {
        point: goal,
        bow: 0.0,
        clear: 0.0,
    };
    let mut best_score = f32::MIN;
    // The good ones pick their corner. The others hit it and hope.
    let hope = 70.0 * (1.0 - game.skill[p.side.idx()].attack).powi(2);
    for k in -2..=2 {
        let point = vec2(goal.x, CENTER_Y + k as f32 * 49.0);
        let from_keeper = (keeper - p.pos).perp_dot(nrm(point - p.pos)).abs();
        let from_keeper = from_keeper + gen_range(0.0, hope.max(0.01));
        for bow in [0.0, -curl, curl] {
            let clear = (1..=6)
                .map(|s| {
                    let spot = arc_point(p.pos, point, bow, s as f32 / 6.0);
                    nearest_opponent_to(game, p.side, spot)
                })
                .fold(f32::MAX, f32::min);
            // A curled shot is harder for a keeper to read, so mix them in.
            let variety = if bow == 0.0 {
                8.0
            } else {
                gen_range(0.0, 18.0)
            };
            let score = clear.min(60.0) + from_keeper.min(90.0) + variety;
            if score > best_score {
                best_score = score;
                best = ShotPlan { point, bow, clear };
            }
        }
    }
    best
}

fn ai_shoot(game: &mut Game, i: usize, plan: &ShotPlan, high: bool) {
    let p = &game.players[i];
    let pos = p.pos;
    let far = pos.distance(plan.point) > 220.0;
    let speed = shot_speed(p, if far { 0.85 } else { 0.6 });
    let kick = Kick {
        bow: plan.bow,
        full_power: far,
        rise: if high { HIGH } else { 0.0 },
        ..Kick::shot(plan.point, speed)
    };
    game.strike(i, kick);
    let phrases = ["HAVE A GO!", "TOP BINS!", "LET IT FLY!", "WHY NOT?!"];
    let color = Color::from_rgba(255, 237, 166, 255);
    game.phrase(phrases[gen_range(0, phrases.len())], Some(i), pos, color);
}

// Fast players look to push the ball past a defender and win the race.
fn try_knock_on(game: &mut Game, i: usize, direction: Vec2) -> bool {
    let p = &game.players[i];
    let spot = p.pos + direction * 230.0;
    if p.stats.speed < 6.5 || p.stamina_now < 45.0 || spot != clamp_pitch(spot, 40.0) {
        return false;
    }
    let mine = travel_time(p, spot);
    let beaten = game
        .players
        .iter()
        .filter(|o| o.side != p.side)
        .all(|o| travel_time(o, spot) > mine + 0.12);
    let defender_near = nearest_opponent_to(game, p.side, p.pos) < 120.0;
    beaten
        && defender_near
        && lane_clearance(&game.players, p.side, p.pos, spot) > 34.0
        && knock_on(game, i, direction)
}

/// Play the pass the player asked for, if it is on. Returns true after a kick.
pub(crate) fn answer_call(game: &mut Game, i: usize) -> bool {
    let Some((point, life)) = game.call.as_ref().map(|c| (c.point, c.life)) else {
        return false;
    };
    let (p, me) = (&game.players[i], &game.players[game.selected]);
    if game.hold_time < 0.12 || i == game.selected || p.side == Side::Away {
        return false;
    }
    // Aim where they will be: on the way to the spot, or ahead of their own run.
    let run = if me.move_target.is_some() {
        (point - me.pos).clamp_length_max(player_speed(me) * 1.2)
    } else {
        me.vel * 0.7
    };
    let to = clamp_pitch(me.pos + run, PLAYER_R);
    let through = run.length() > PLAYER_R * 2.5;
    let distance = p.pos.distance(to);
    let ground = if through {
        through_speed(p, me, to)
    } else {
        pass_speed(p, distance, 240.0)
    };
    let curl = p.max_curl(false);
    let safety = |bow: f32| pass_safety(game, i, game.selected, to, bow, ground);
    let bow = [0.0, -curl, curl]
        .into_iter()
        .max_by(|a, b| safety(*a).total_cmp(&safety(*b)))
        .unwrap_or(0.0);
    let high = aerial_safety(game, i, game.selected, to);
    let aerial = safety(bow) < 0.35 && distance > 150.0 && high > safety(bow);
    // Look for a good moment first, then play it anyway.
    let chance = if aerial { high } else { safety(bow) };
    if chance < 0.35 && life > CALL_LIFE - 0.7 {
        return false;
    }
    let pos = p.pos;
    let kick = Kick {
        to,
        speed: if aerial {
            aerial_speed(p, distance)
        } else {
            ground
        },
        bow,
        receiver: Some(game.selected),
        through,
        aerial,
        ..Kick::along(to, ground)
    };
    game.strike(i, kick);
    game.phrase("YOURS!", Some(i), pos, WHITE);
    true
}

// While their keeper has the ball in the box: two go long and two come short,
// each to whichever of their spots is most open.
fn goal_kick_run(game: &Game, i: usize) -> Vec2 {
    let p = &game.players[i];
    let (depth, lanes): (f32, &[f32]) = match i % 5 {
        FRONT => (0.66, &[0.35, 0.50, 0.65]),
        RIGHT => (0.54, &[0.15, 0.85]),
        LEFT => (0.36, &[0.30, 0.70]),
        _ => (0.22, &[0.16, 0.84]),
    };
    let x = if p.side == Side::Home {
        depth
    } else {
        1.0 - depth
    };
    let room = |spot: Vec2| {
        let near = if spot.distance(p.run_target) < 40.0 {
            40.0
        } else {
            0.0
        };
        nearest_opponent_to(game, p.side, spot) - spot.distance(p.pos) * 0.15 + near
    };
    lanes
        .iter()
        .map(|y| vec2(W * x, H * y))
        .max_by(|a, b| room(*a).total_cmp(&room(*b)))
        .unwrap_or(p.pos)
}

// Shoot, pass, burst away or dribble.
// Returns where to run, or None after a kick.
pub(crate) fn carry_ball(game: &mut Game, i: usize, dt: f32) -> Option<Vec2> {
    let p = &game.players[i];
    let (side, pos) = (p.side, p.pos);
    let called = game.call.is_some() && side == Side::Home;
    if called && answer_call(game, i) {
        return None;
    }
    // A return pass goes first time or not at all.
    if !called && game.hold_time > 0.06 && game.hold_time < 1.1 && mind::play_it_back(game, i) {
        return None;
    }
    if take_on(game, i, dt) {
        return Some(game.players[i].run_target);
    }
    let p = &game.players[i];
    if p.decision_timer > 0.0 {
        return Some(p.run_target);
    }
    let may_shoot = p.may_shoot();
    let playmaker = p.keeper && !may_shoot;
    if !called && !p.keeper && dragons::play_off_a_light(game, i) {
        return None;
    }
    let wits = game.skill[side.idx()];
    let mind = mind::mind(game, i);
    game.players[i].decision_timer = gen_range(0.18, 0.32) + 0.20 * (1.0 - wits.attack);
    let strain = game.strain();
    let angle = open_angle(side, pos);
    let distance = pos.distance(target_goal(side));
    // Take a touch first, unless someone is already closing in.
    let settling = game.hold_time < 0.35 && strain < 0.3;
    // Or wait for whoever is running for the return.
    let settling =
        settling || (game.hold_time < 0.9 && strain < 0.5 && mind::partner(game, i).is_some());
    // Snipers see a goal from further out than others.
    let p = &game.players[i];
    let sniper =
        if p.role == PlayerRole::Sniper || p.has(Ability::LongShot) || p.has(Ability::Comet) {
            500.0
        } else if p.role == PlayerRole::Enforcer {
            440.0
        } else {
            0.0
        };
    let mut range = game.weights[side.idx()].range.max(sniper) + 90.0 * (mind.shoot - 0.6).max(0.0);
    if game.players[i].keeper {
        // Tap-ins only.
        range = 270.0;
    }
    if may_shoot && !called && distance < range {
        let plan = plan_shot(game, i);
        // Those who shoot from far away have to live with a smaller target.
        let wide = 0.62 * 400.0 / range;
        let tight = 0.38 * 400.0 / range;
        // Those who can lift it over somebody do so when the way is shut.
        let p = &game.players[i];
        let lifts = distance > 170.0 && p.stats.shot > 4.5;
        let open = plan.clear > 24.0 || (lifts && nearest_opponent_to(game, side, pos) > 48.0);
        // From further out than others would try, they want to see the goal.
        let sees_it = distance < game.weights[side.idx()].range || plan.clear > 40.0;
        let gamble = gen_range(0.0, 1.0) < 0.10 + 0.40 * mind.shoot;
        let good = open && sees_it && (angle > wide || (angle > tight && gamble));
        let last_chance = distance < 330.0 && angle > 0.30 && strain > 0.60 && plan.clear > 18.0;
        // Somebody with an open goal gets it instead, if they are that kind of team.
        let selfless = distance > 130.0 && gen_range(0.0, 1.0) < wits.teamwork - 0.25;
        if (good || last_chance) && selfless && square_it(game, i, angle) {
            return None;
        }
        if good || last_chance {
            let high = lifts && (plan.clear < 34.0 || gen_range(0, 10) < 3);
            ai_shoot(game, i, &plan, high);
            return None;
        }
    }
    let must_release = game.corner_time > 1.0 || game.hold_time > 4.5;
    // Somebody to beat, or grass to run into: some would rather do that than pass.
    let ahead = mind::way_to_goal(game, i);
    let room = lane_clearance(&game.players, side, pos, pos + ahead * 170.0) > 55.0;
    let keen = !playmaker && !must_release && !called;
    let take_on = keen && mind::takes_them_on(game, i, ahead, &mind);
    let passing = must_release || (!called && !settling && !take_on);
    if let Some(plan) = plan_pass(game, i, must_release).filter(|_| passing) {
        let own_way = if keen && room { 0.16 } else { 0.05 } * (mind.dribble - 0.25).max(0.0);
        let threshold = game.weights[side.idx()].pass_threshold + own_way
            - mind.pass
            - 0.50 * strain
            - if playmaker { 0.12 } else { 0.05 } * game.hold_time
            - if on_the_break(game, side) { 0.15 } else { 0.0 };
        if must_release || plan.score > threshold {
            let mut kick = Kick::pass(&plan);
            if plan.aerial {
                // Less skilled teams do not land it exactly where they want.
                let miss = 200.0 * (1.0 - wits.attack);
                let off = vec2(gen_range(-miss, miss), gen_range(-miss, miss));
                kick.to = clamp_pitch(kick.to + off, PLAYER_R);
            }
            let near = pos.distance(kick.to) < 330.0 && !plan.aerial;
            game.strike(i, kick);
            // Pass, and go.
            let goes = i % 5 != BACK || game.weights[side.idx()].overload;
            if near && goes && gen_range(0.0, 1.0) < mind.one_two * (0.3 + 1.1 * wits.teamwork) {
                mind::give_and_go(game, i, plan.receiver);
            }
            let (phrases, color): (&[&str], _) = if game.ball.is_cross {
                (
                    &["BACK POST!", "ACROSS THE FACE!", "IN IT GOES!"],
                    Color::from_rgba(255, 239, 170, 255),
                )
            } else if plan.through {
                (&["RUN ONTO IT!", "THREADING IT!", "IN BEHIND!"], WHITE)
            } else {
                (&["HERE YOU GO!", "1-2!", "KEEP IT MOVING!"], WHITE)
            };
            if gen_range(0, 3) == 0 {
                game.phrase(phrases[gen_range(0, phrases.len())], Some(i), pos, color);
            }
            return None;
        }
    }
    if take_on {
        // At them, and past them when they are close enough: see `take_on`.
        let p = &mut game.players[i];
        p.taking_on = 1.0;
        p.run_target = pos + ahead * 130.0;
        return Some(p.run_target);
    }
    let direction = dribble_direction(game, i);
    if try_knock_on(game, i, direction) {
        return None;
    }
    // The one who learned total football does it for fun.
    let show_off = if game.players[i].has(Ability::TotalFootball) {
        0.25
    } else {
        0.58 - 0.24 * mind.dribble.min(1.2)
    };
    if strain > show_off && game.players[i].stamina_now > 32.0 {
        dribble::start(game, i, direction);
    }
    game.players[i].run_target = pos + direction * 130.0;
    if playmaker {
        // Never further than where the passes are made.
        let furthest = keeper::playmaker_reach(side);
        let run = &mut game.players[i].run_target;
        run.x = if side == Side::Home {
            run.x.min(furthest)
        } else {
            run.x.max(furthest)
        };
    }
    Some(game.players[i].run_target)
}

// Running at somebody. The move itself waits until they are just the right distance away.
// Returns true while they are at it.
fn take_on(game: &mut Game, i: usize, dt: f32) -> bool {
    let p = &mut game.players[i];
    if p.taking_on <= 0.0 {
        return false;
    }
    p.taking_on -= dt;
    let way = nrm(p.run_target - p.pos);
    let Some((defender, gap, _)) = mind::in_front(game, i, way) else {
        // They got out of the way.
        game.players[i].taking_on = 0.0;
        return false;
    };
    let wits = game.skill[game.players[i].side.idx()].dribbling;
    if mind::in_dribbling_range(gap, wits) || (game.strain() > 0.55 && gap < 120.0) {
        game.players[i].taking_on = 0.0;
        if mind::read_the_move(game, i, defender) {
            // They stood their ground, and the carrier runs into it.
            game.pressure += 30.0;
            let words = ["NOT PAST ME!", "SEEN IT!", "NICE TRY!"];
            chatter(game, defender, &words, 40.0, WHITE, dt);
            game.players[i].stamina_now = (game.players[i].stamina_now - 9.0).max(0.0);
            game.players[i].dribble_cooldown = 0.6;
            game.players[i].decision_timer = 0.0;
            return false;
        }
        dribble::start(game, i, way);
    }
    let p = &mut game.players[i];
    p.run_target = p.pos + way * 130.0;
    true
}

// Gives it to somebody with a much better sight of goal. Returns true after the pass.
fn square_it(game: &mut Game, i: usize, angle: f32) -> bool {
    let side = game.players[i].side;
    let Some(plan) = plan_pass(game, i, false).filter(|p| !p.aerial && p.safe > 0.85) else {
        return false;
    };
    let there = open_angle(side, plan.point);
    let mate = &game.players[plan.receiver];
    let free = nearest_opponent_to(game, side, plan.point) > 60.0;
    let better =
        there > angle * 1.35 && threat(side, plan.point) > threat(side, game.players[i].pos);
    if mate.keeper || !free || !better {
        return false;
    }
    let pos = game.players[i].pos;
    game.strike(i, Kick::pass(&plan));
    game.phrase("ALL YOURS!", Some(i), pos, WHITE);
    true
}

// Systems that change as a match goes on: new formations, or teams that wake up late.
fn change_with_the_clock(game: &mut Game, dt: f32) {
    for side in 0..2 {
        let Weights { shuffle, late, .. } = game.weights[side];
        if late > 0.0 {
            let more = late * dt / 60.0;
            game.skill[side].attack = (game.skill[side].attack + more).min(0.95);
            game.skill[side].defence = (game.skill[side].defence + more).min(0.95);
        }
        if shuffle > 0.0 && gen_range(0.0, 1.0) < dt / shuffle {
            let next = game.formations[side] + gen_range(1, FORMATIONS.len());
            game.formations[side] = next % FORMATIONS.len();
            let shouter = side * 5 + gen_range(0, 4);
            let pos = game.players[shouter].pos;
            game.phrase("ALL CHANGE!", Some(shouter), pos, WHITE);
        }
    }
}

// Whoever on this side can reach a loose ball first. A player standing still
// under human control is not counted on to go.
fn first_to_ball(game: &Game, side: Side, controlled: Option<usize>) -> Option<(usize, Vec2)> {
    (0..10)
        .filter(|i| {
            let p = &game.players[*i];
            let idle = controlled == Some(*i) && p.vel.length() < 1.0;
            p.side == side && !p.keeper && p.stun_timer <= 0.0 && !idle
        })
        .map(|i| (i, intercept(game, i)))
        .min_by(|a, b| a.1.1.total_cmp(&b.1.1))
        .map(|(i, (point, _))| (i, point))
}

fn chatter(game: &mut Game, i: usize, words: &[&str], per_second: f32, color: Color, dt: f32) {
    if game.players[i].talk_cooldown <= 0.0 && gen_range(0.0, 1.0) < per_second * dt {
        game.players[i].talk_cooldown = 4.5;
        let word = words[gen_range(0, words.len())];
        game.phrase(word, Some(i), game.players[i].pos, color);
    }
}

// Runs end when the ball is lost, when it reaches them, or after waiting a while.
fn keep_runs(game: &mut Game, attacking: Side, controlled: Option<usize>, dt: f32) {
    let taken = game.ball.carrier.or(game.ball.aim_target);
    for i in 0..game.runs.len() {
        let Some(run) = &mut game.runs[i] else {
            continue;
        };
        run.life -= dt;
        if game.players[i].pos.distance(run.to) < 30.0 {
            run.waited += dt;
        }
        let done = run.life <= 0.0 || run.waited > 2.0;
        // A one-two is off once somebody else has the ball.
        let off = match run.kind {
            RunKind::OneTwo(wall) => taken.is_some_and(|t| t != wall),
            _ => false,
        };
        let lost = attacking != game.players[i].side;
        if done || off || lost || taken == Some(i) || controlled == Some(i) {
            game.runs[i] = None;
        }
    }
}

pub(crate) fn update_ai(game: &mut Game, dt: f32, controlled: Option<usize>) {
    for p in &mut game.players {
        p.decision_timer = (p.decision_timer - dt).max(0.0);
        p.dribble_timer = (p.dribble_timer - dt).max(0.0);
        p.sprint_burst_timer = (p.sprint_burst_timer - dt).max(0.0);
        p.sprint_cooldown = (p.sprint_cooldown - dt).max(0.0);
        p.run_timer = (p.run_timer - dt).max(0.0);
        p.is_sprinting = false;
    }
    if let Some(call) = &mut game.call {
        call.life -= dt;
        if call.life <= 0.0 {
            game.call = None;
            if let Some(c) = game.ball.carrier {
                game.phrase("NO ROOM!", Some(c), game.players[c].pos, WHITE);
            }
        }
    }
    let carrier = game.ball.carrier;
    let attacking_side = carrier.map_or(game.ball.last_side, |c| game.players[c].side);
    let restart = goal_kick(game).is_some();
    let far = game.ball.pos.distance(own_goal(attacking_side)) > 380.0;
    game.restart_timer = if restart {
        1.6
    } else if far {
        0.0
    } else {
        (game.restart_timer - dt).max(0.0)
    };
    let receiver = game.ball.aim_target.filter(|_| carrier.is_none());
    keep_runs(game, attacking_side, controlled, dt);
    if !restart {
        mind::call_the_runs(game, attacking_side, controlled, dt);
    }
    // Where the attack is, or is about to be.
    let focus_player = carrier.or(receiver);
    let defending_side = attacking_side.other();
    let chaser = |side| first_to_ball(game, side, controlled).filter(|_| carrier.is_none());
    let (attack_chaser, defence_chaser) = (chaser(attacking_side), chaser(defending_side));
    let play = focus_player.map_or(game.ball.pos, |i| game.players[i].pos);
    game.since_turnover += dt;
    change_with_the_clock(game, dt);
    let skill = game.skill[defending_side.idx()];
    // Defenders need a moment to see where a pass is going.
    let press_point = match defence_chaser {
        // A ball that hangs in the air is easier to read.
        Some((_, point))
            if game.ball.age > skill.pass_reading() * if game.ball.aerial { 0.45 } else { 1.0 } =>
        {
            point
        }
        _ => play,
    };
    // Whoever can get to a high ball before it lands leaves everything else and goes up.
    let read = game.ball.age > skill.pass_reading() * 0.45;
    let header = defence_chaser.filter(|(i, point)| {
        let lands = game.ball.landing().map_or(0.0, |(_, seconds)| seconds);
        read && lands > 0.0 && travel_time(&game.players[*i], *point) < lands
    });
    let mut orders = defensive_orders(game, defending_side, press_point, focus_player, controlled);
    // Decoys draw away the presser first, then the cover.
    let decoys = game.decoys.iter();
    let fakes = decoys.filter(|d| game.players[d.player].side == attacking_side);
    for (order, decoy) in orders.iter_mut().zip(fakes) {
        order.target = decoy.pos;
    }
    for order in &orders {
        game.players[order.player].mark = order.mark;
    }

    for i in 0..10 {
        let p = &game.players[i];
        if p.keeper || Some(i) == controlled || p.slide_timer > 0.0 {
            continue;
        }
        if p.stun_timer > 0.0 {
            steer(&mut game.players[i], Vec2::ZERO, 1500.0, dt);
            continue;
        }
        let (side, pos) = (p.side, p.pos);
        let carrying = carrier == Some(i);
        let attacking = side == attacking_side;
        let mut urgent = carrying;
        let mut target = if carrying {
            match carry_ball(game, i, dt) {
                Some(target) => target,
                None => continue,
            }
        } else if receiver == Some(i) {
            urgent = true;
            intercept(game, i).0
        } else if let Some((_, point)) = (if attacking {
            attack_chaser
        } else {
            defence_chaser
        })
        .filter(|(chaser, _)| *chaser == i && receiver.is_none())
        .or(header.filter(|(who, _)| *who == i))
        {
            urgent = true;
            point
        } else if let Some(run) = game.runs.get(i).copied().flatten() {
            urgent = true;
            run.to
        } else if restart || (!attacking && game.restart_timer > 0.0) {
            urgent = true;
            if attacking {
                game.players[i].run_target = goal_kick_run(game, i);
                game.players[i].run_target
            } else {
                // Back off and let them restart, as at a real goal kick.
                let weights = &game.weights[side.idx()];
                let spot = shape_target(i, play, formation_of(game, side), false, weights);
                let goal = target_goal(side).x;
                vec2(
                    goal - side.sign() * (goal - spot.x).abs().max(430.0),
                    spot.y,
                )
            }
        } else if attacking {
            if game.players[i].run_timer <= 0.0 {
                game.players[i].run_target = support_spot(game, i, play);
                game.players[i].run_timer = gen_range(0.24, 0.40);
            }
            let spot = game.players[i].run_target;
            if nearest_opponent_to(game, side, pos) > 145.0 {
                let words = ["I'M OPEN!", "OVER HERE!", "GIMME THAT!", "IN BEHIND!"];
                chatter(game, i, &words, 0.05, WHITE, dt);
            }
            spot
        } else if let Some(order) = orders.iter().find(|o| o.player == i) {
            urgent = order.pressing;
            let (target, pressing) = (order.target, order.pressing);
            // They act on their last look, so a quick change of direction beats them.
            let p = &mut game.players[i];
            if p.run_timer <= 0.0 {
                p.run_target = target;
                p.run_timer = skill.reaction() * if pressing { 0.45 } else { 1.0 };
            }
            p.run_target
        } else {
            let weights = &game.weights[side.idx()];
            shape_target(i, play, formation_of(game, side), false, weights)
        };
        if !urgent {
            // Keep teammates from standing on each other's toes.
            for mate in game.players.iter().filter(|m| m.side == side && !m.keeper) {
                let gap = mate.pos.distance(pos);
                if gap > 0.01 && gap < 90.0 {
                    target += nrm(pos - mate.pos) * (90.0 - gap) * 0.8;
                }
            }
        }
        target = clamp_pitch(target, PLAYER_R);

        let distance = pos.distance(target);
        let strain = nearest_opponent_to(game, side, pos);
        let recovering = !attacking && (target.x - pos.x) * side.sign() < -30.0;
        if recovering {
            let words = ["TRACKING BACK!", "I'VE GOT COVER!", "DROP IN!"];
            chatter(
                game,
                i,
                &words,
                0.03,
                Color::from_rgba(220, 242, 255, 255),
                dt,
            );
        }
        let goes_forward = i % 5 != BACK || game.weights[side.idx()].overload;
        let forward_run =
            attacking && !carrying && goes_forward && (target.x - pos.x) * side.sign() > 35.0;
        let breaking = attacking && !carrying && on_the_break(game, side);
        let running_at = carrying && game.players[i].taking_on > 0.0;
        let worth_sprinting = distance > 82.0 && (recovering || urgent || forward_run)
            // A carrier with someone right on them cannot open up their stride.
            && (!carrying || strain > 60.0)
            && !running_at;
        let p = &mut game.players[i];
        if p.sprint_burst_timer <= 0.0
            && p.sprint_cooldown <= 0.0
            && p.stamina_now > 22.0
            && worth_sprinting
        {
            p.sprint_burst_timer = gen_range(0.42, 0.70) + p.stats.iq * 0.012;
            p.sprint_cooldown = gen_range(1.10, 1.72) - p.stats.iq * 0.025;
        }
        let free = p.free_sprint > 0.0;
        let sent = game.runs.get(i).is_some_and(|r| r.is_some()) && distance > 40.0;
        let bursting = p.sprint_burst_timer > 0.0 || (breaking && forward_run) || sent;
        p.is_sprinting = free || (bursting && p.stamina_now > 2.0);
        if p.is_sprinting && !free {
            let cost = 24.0 * p.sprint_cost(carrying);
            p.stamina_now = (p.stamina_now - cost * dt).max(0.0);
        } else {
            p.stamina_now = (p.stamina_now + 12.0 * (1.0 + p.recovery) * dt).min(100.0);
        }
        if carrying && p.dribble_timer > 0.0 {
            dribble::advance(game, i, dt);
            continue;
        }
        let pace = match (carrying, p.is_sprinting) {
            (true, true) => 1.20,
            (true, false) => 0.93,
            (false, true) => 1.30,
            (false, false) => 1.0,
        };
        let waiting_to_cross = carrying && is_wide_attack(side, pos) && strain > 110.0;
        let speed = player_speed(p) * if waiting_to_cross { 0.6 } else { pace };
        move_toward(p, target, speed, dt);
    }

    for keeper in [4, 9] {
        if controlled != Some(keeper) {
            update_keeper(game, keeper, dt);
        }
    }

    clear_the_box(game, dt);
    ai_slides(game, controlled, dt);
    resolve_slides(game, dt);
    update_abilities(game, dt);
    resolve_player_collisions(&mut game.players);
    update_pressure(game, dt);
}

fn resolve_player_collisions(players: &mut [Player]) {
    for _ in 0..2 {
        for a in 0..players.len() {
            for b in (a + 1)..players.len() {
                let delta = players[b].pos - players[a].pos;
                let distance = delta.length();
                let min_distance = if players[a].keeper || players[b].keeper {
                    PLAYER_R * 1.75
                } else {
                    PLAYER_R * 2.12
                };
                if distance > 0.01 && distance < min_distance {
                    let push = nrm(delta) * (min_distance - distance) * 0.5;
                    if !players[a].keeper {
                        players[a].pos -= push;
                    }
                    if !players[b].keeper {
                        players[b].pos += push;
                    }
                }
            }
        }
    }
    for p in players.iter_mut() {
        p.pos = clamp_pitch(p.pos, PLAYER_R * 0.92);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(positions: &[(usize, f32, f32)], carrier: usize) -> Game {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        game.autoplay = true;
        // Everyone else waits in the far bottom-left corner.
        for i in (0..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(70.0 + i as f32 * 40.0, 740.0);
        }
        for (i, x, y) in positions {
            game.players[*i].pos = vec2(*x, *y);
        }
        game.ball.carrier = Some(carrier);
        game.ball.last_side = game.players[carrier].side;
        game.ball.pos = game.players[carrier].pos;
        game
    }

    fn run(game: &mut Game, seconds: f32) {
        for _ in 0..(seconds / 0.011) as usize {
            gameplay::update_game(game, Vec2::ZERO, false, 0.011);
        }
    }

    #[test]
    fn a_carrier_leaves_the_corner() {
        for y in [60.0, 740.0] {
            let mut game = scene(&[(2, 1225.0, y), (0, 900.0, 400.0)], 2);
            run(&mut game, 2.5);
            let stuck = game.ball.carrier == Some(2) && in_corner(Side::Home, game.players[2].pos);
            assert!(!stuck, "still in the corner at {}", game.players[2].pos);
        }
    }

    #[test]
    fn a_cut_back_to_a_teammate_behind_the_ball_is_a_cross() {
        let game = scene(&[(2, 1180.0, 120.0), (0, 1080.0, 400.0)], 2);
        assert!(is_cross_option(&game, 2, game.players[0].pos));
        let plan = plan_pass(&game, 2, false).unwrap();
        assert!(plan.receiver == 0 && is_cross_option(&game, 2, plan.point));
    }

    #[test]
    fn the_keeper_does_not_follow_a_wide_ball_out_of_goal() {
        let mut game = scene(&[(2, 1100.0, 80.0)], 2);
        for _ in 0..400 {
            game.ball.pos = vec2(1100.0, 80.0);
            update_keeper(&mut game, 9, 0.011);
        }
        let y = game.players[9].pos.y;
        assert!(y < CENTER_Y - 30.0 && y > CENTER_Y - 95.0, "keeper at {y}");
    }

    #[test]
    fn defenders_take_different_jobs() {
        let attackers = [(5, 500.0, 400.0), (6, 420.0, 200.0), (7, 420.0, 600.0)];
        let defenders = [
            (0, 440.0, 390.0),
            (1, 430.0, 410.0),
            (2, 420.0, 400.0),
            (3, 410.0, 400.0),
        ];
        let game = scene(&[attackers.as_slice(), &defenders].concat(), 5);
        let focus = game.players[5].pos;
        let orders = defensive_orders(&game, Side::Home, focus, Some(5), None);
        assert_eq!(orders.len(), 4);
        assert_eq!(orders.iter().filter(|o| o.pressing).count(), 1);
        for a in 0..4 {
            for b in (a + 1)..4 {
                let gap = orders[a].target.distance(orders[b].target);
                assert!(gap > 90.0, "orders {a} and {b} are {gap} apart");
            }
        }
    }

    #[test]
    fn teammates_spread_out_in_attack() {
        let clump = [
            (0, 640.0, 380.0),
            (1, 620.0, 400.0),
            (2, 640.0, 420.0),
            (3, 600.0, 400.0),
        ];
        let mut game = scene(&clump, 1);
        for i in [0, 2, 3] {
            game.players[i].run_target = support_spot(&game, i, vec2(620.0, 400.0));
            game.players[i].run_timer = 1.0;
        }
        for (a, b) in [(0, 2), (0, 3), (2, 3)] {
            let gap = game.players[a]
                .run_target
                .distance(game.players[b].run_target);
            assert!(gap > 140.0, "{a} and {b} run {gap} apart");
        }
    }
}
