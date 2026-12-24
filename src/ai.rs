//! Computer players. Off the ball, attackers rate spots across the pitch and run
//! to the best one; defenders split into one presser, one cover and markers.
use super::*;
use crate::duel::{ai_slides, burst_dribble, burst_speed, resolve_slides, update_pressure};
use macroquad::rand::gen_range;

const CENTER_Y: f32 = H * 0.5;
const GOAL_HALF: f32 = H * 0.15;

/// How much a team values each quality of a position. Kept per team so two
/// versions can be compared against each other in `--diagnose` matches.
#[derive(Clone, Copy)]
pub(super) struct Weights {
    space: f32,
    lane: f32,
    danger: f32,
    spread: f32,
    shape: f32,
    travel: f32,
    box_run: f32,
    pass_threshold: f32,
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
            pass_threshold: 62.0,
        }
    }
}

pub(super) fn clamp_pitch(pos: Vec2, r: f32) -> Vec2 {
    vec2(
        pos.x.clamp(32. + r, W - 32. - r),
        pos.y.clamp(34. + r, H - 34. - r),
    )
}

pub(super) fn nrm(v: Vec2) -> Vec2 {
    if v.length_squared() > 0.001 {
        v.normalize()
    } else {
        vec2(1., 0.)
    }
}

pub(super) fn player_speed(p: &Player) -> f32 {
    106. + p.stats.speed * 14.
}

// The goal this side attacks.
fn target_goal(side: Side) -> Vec2 {
    let x = if side == Side::Home { W - 32. } else { 32. };
    vec2(x, CENTER_Y)
}

fn own_goal(side: Side) -> Vec2 {
    target_goal(side.other())
}

// The angle between the posts as seen from `pos`: small when far out or wide.
fn open_angle(side: Side, pos: Vec2) -> f32 {
    let goal = target_goal(side);
    let post = vec2(0.0, GOAL_HALF - BALL_R);
    (goal + post - pos).angle_between(goal - post - pos).abs()
}

// 0 to 1: how dangerous it is for `side` to have the ball at `pos`.
fn threat(side: Side, pos: Vec2) -> f32 {
    let closeness = (1.0 - pos.distance(target_goal(side)) / 800.0).clamp(0.0, 1.0);
    closeness * (0.35 + 0.65 * (open_angle(side, pos) / 0.9).min(1.0))
}

pub(super) fn in_corner(side: Side, pos: Vec2) -> bool {
    (target_goal(side).x - pos.x).abs() < 170.0 && (pos.y - CENTER_Y).abs() > H * 0.28
}

fn is_wide_attack(side: Side, pos: Vec2) -> bool {
    (target_goal(side).x - pos.x).abs() < W * 0.36 && (pos.y - CENTER_Y).abs() > H * 0.20
}

/// A ball from a wide attacking position to a teammate in front of goal,
/// whether they are ahead of the passer or waiting for a cut-back.
pub(super) fn is_cross_option(game: &Game, from: usize, to: usize) -> bool {
    let side = game.players[from].side;
    let receiver = game.players[to].pos;
    is_wide_attack(side, game.players[from].pos)
        && (receiver.y - CENTER_Y).abs() < H * 0.22
        && (target_goal(side).x - receiver.x).abs() < 300.0
}

// Where a player belongs when nothing better is on. The shape moves with the ball.
fn shape_target(index: usize, ball: Vec2, formation: usize, attacking: bool) -> Vec2 {
    // Striker, playmaker, winger, anchor.
    let shapes = [
        [(0.48, 0.50), (0.38, 0.27), (0.38, 0.73), (0.24, 0.50)],
        [(0.44, 0.50), (0.38, 0.17), (0.38, 0.83), (0.22, 0.50)],
        [(0.54, 0.50), (0.47, 0.28), (0.47, 0.72), (0.30, 0.50)],
    ];
    let home = index < 5;
    let (x, y) = shapes[formation % shapes.len()][index % 5];
    let progress = if home { ball.x / W } else { 1.0 - ball.x / W } - 0.5;
    let shift = if attacking {
        progress * 0.60 + 0.06
    } else {
        progress * 0.40 - 0.05
    };
    let furthest = if index % 5 == 3 { 0.62 } else { 0.86 };
    let x = (x + shift).clamp(0.10, furthest);
    let y = (y + (ball.y / H - 0.5) * 0.2).clamp(0.14, 0.86);
    vec2(W * if home { x } else { 1.0 - x }, H * y)
}

fn formation_of(game: &Game, side: Side) -> usize {
    // The formation buttons belong to the player, so the away side stays balanced.
    if side == Side::Home {
        game.formation
    } else {
        0
    }
}

fn move_toward(p: &mut Player, target: Vec2, speed: f32, dt: f32) {
    let delta = target - p.pos;
    if delta.length() > 3. {
        p.vel = nrm(delta) * speed;
        p.facing = nrm(delta);
        p.pos += p.vel * dt;
    } else {
        p.vel = Vec2::ZERO;
    }
}

fn update_keeper(game: &mut Game, idx: usize, dt: f32) {
    let side = game.players[idx].side;
    let goal = own_goal(side);
    let out = side.sign();
    let to_ball = nrm(game.ball.pos - goal);
    // Stand on the line from the goal centre to the ball, on a flat arc in front of goal.
    let mut target = goal + vec2(out * (18.0 + 50.0 * to_ball.x.abs()), 88.0 * to_ball.y);
    if game.ball.is_shot && game.ball.vel.x * out < -35.0 {
        let time = ((target.x - game.ball.pos.x) / game.ball.vel.x).clamp(0.0, 0.70);
        let reach = GOAL_HALF - 6.0;
        target.y =
            (game.ball.pos.y + game.ball.vel.y * time).clamp(CENTER_Y - reach, CENTER_Y + reach);
        let keeper = &mut game.players[idx];
        let gap = target.y - keeper.pos.y;
        if time < 0.52 && keeper.dive_cooldown <= 0.0 && gap.abs() > 17.0 {
            keeper.dive_dir = nrm(vec2(-out * 0.65, gap));
            keeper.dive_timer = 0.30;
            keeper.dive_cooldown =
                (0.52 * keeper.fatigue() / (1.0 + keeper.recovery)).max(keeper.dive_timer);
        }
    }
    let k = &mut game.players[idx];
    k.pos.x += (target.x - k.pos.x).clamp(-110.0 * dt, 110.0 * dt);
    let step = (60. + k.stats.agility * 9.5 + if k.dive_timer > 0.0 { 30.0 } else { 0. }) * dt;
    k.pos.y += (target.y - k.pos.y).clamp(-step, step);
    k.facing = vec2(out, 0.);
}

// Distance from the straight line a-b to the nearest outfield opponent of `side`.
fn lane_clearance(players: &[Player], side: Side, a: Vec2, b: Vec2) -> f32 {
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

fn nearest_opponent_to(game: &Game, side: Side, point: Vec2) -> f32 {
    game.players
        .iter()
        .filter(|p| p.side != side && !p.keeper)
        .map(|p| p.pos.distance(point))
        .fold(500.0_f32, f32::min)
}

// `any_range` is for a player who has to get rid of the ball.
fn best_ai_pass(game: &Game, from: usize, any_range: bool) -> Option<(usize, f32)> {
    let passer = &game.players[from];
    let side = passer.side;
    let range = if any_range {
        40.0..=900.0
    } else {
        70.0..=510.0
    };
    let pressure = nearest_opponent_to(game, side, passer.pos);
    let vision = passer.stats.vision + passer.stats.iq * 0.65;
    let mut best = None;
    for (i, receiver) in game.players.iter().enumerate() {
        if i == from || receiver.side != side || receiver.keeper || receiver.stun_timer > 0.0 {
            continue;
        }
        let delta = receiver.pos - passer.pos;
        let distance = delta.length();
        if !range.contains(&distance) {
            continue;
        }
        let progress = delta.x * side.sign();
        let flight = distance / (300.0 + passer.stats.pass * 18.0).max(1.0);
        let lead = receiver.pos + receiver.vel * flight.clamp(0.0, 0.34) * 0.58;
        let openness = nearest_opponent_to(game, side, lead);
        let lane = lane_clearance(&game.players, side, passer.pos, receiver.pos);
        let forward_run = receiver.vel.x * side.sign() > 16.0;
        let diagonal_switch = delta.y.abs() > H * 0.28 && progress > -35.0;
        let danger_gain = threat(side, receiver.pos) - threat(side, passer.pos);
        let mut score = progress * 0.10
            + danger_gain * 60.0
            + openness.min(210.0) * 0.24
            + lane.min(110.0) * 0.62
            + vision * 0.55
            - distance * 0.105;
        if forward_run {
            score += 14.0 + receiver.stats.speed * 1.2;
        }
        if diagonal_switch && pressure < 175.0 {
            score += 20.0 + vision * 0.45;
        }
        if is_cross_option(game, from, i) {
            score += 45.0 + receiver.stats.shot * 1.1;
        }
        if in_corner(side, receiver.pos) {
            score -= 25.0;
        }
        if lane < 26.0 {
            score -= 40.0;
        } else if lane < 42.0 {
            score -= 16.0;
        }
        if openness < 34.0 {
            score -= 12.0;
        }
        if best.is_none_or(|(_, prior)| score > prior) {
            best = Some((i, score));
        }
    }
    best
}

// Rate spots over the whole pitch and return the best place to offer a pass.
fn support_spot(game: &Game, i: usize, ball: Vec2) -> Vec2 {
    let me = &game.players[i];
    let side = me.side;
    let weights = &game.weights[side.idx()];
    let base = shape_target(i, ball, formation_of(game, side), true);
    let danger = weights.danger
        * match me.role {
            PlayerRole::Striker => 1.3,
            PlayerRole::Winger => 1.0,
            PlayerRole::Playmaker => 0.8,
            _ => 0.1,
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
    let rate = |spot: Vec2| {
        let crowding: f32 = teammates
            .iter()
            .map(|mate| (1.0 - mate.distance(spot) / 190.0).max(0.0))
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
    if is_wide_attack(side, ball) && me.role != PlayerRole::Anchor {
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
            let anchor = prefer_anchor && p.role == PlayerRole::Anchor;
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
            focus + nrm(goal - focus) * 18.0
        } else {
            focus
        };
        give(target, focus_player, true, false);
    }
    let depth = (focus.distance(goal) * 0.5).min(135.0);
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
        let tight = pos + nrm(goal - pos) * 34.0 + nrm(focus - pos) * 16.0;
        // Far from goal, guard the space in front of goal instead of following.
        let far = ((pos.distance(goal) - W * 0.45) / (W * 0.25)).clamp(0.0, 1.0);
        let zone = vec2((goal.x + focus.x) * 0.5, pos.y);
        give(tight.lerp(zone, far * 0.7), Some(t), false, false);
    }
    orders
}

// The point on the ball's path closest to `from`, or the ball itself when slow.
fn meet_ball(game: &Game, from: Vec2) -> Vec2 {
    let ball = &game.ball;
    if ball.vel.length() < 60.0 {
        return ball.pos;
    }
    let direction = nrm(ball.vel);
    let along = (from - ball.pos).dot(direction).clamp(0.0, 420.0);
    clamp_pitch(ball.pos + direction * along, PLAYER_R)
}

// The emptiest part of the goal: away from the keeper, with the clearest path.
fn best_shot(game: &Game, i: usize) -> (Vec2, f32) {
    let p = &game.players[i];
    let goal = target_goal(p.side);
    let keeper = &game.players[if p.side == Side::Home { 9 } else { 4 }];
    (-2..=2)
        .map(|k| {
            let point = vec2(goal.x, CENTER_Y + k as f32 * 46.0);
            let clear = lane_clearance(&game.players, p.side, p.pos, point);
            let to_keeper = keeper.pos - p.pos;
            let from_keeper = to_keeper.perp_dot(nrm(point - p.pos)).abs();
            (point, clear, clear.min(60.0) + from_keeper.min(80.0))
        })
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(point, clear, _)| (point, clear))
        .unwrap_or((goal, 0.0))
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

fn ai_pass(game: &mut Game, i: usize, receiver: usize) {
    let p = &game.players[i];
    let from = p.pos;
    let speed = if p.keeper {
        215.0 + p.stats.pass * 11.0 + p.pass_speed * 45.0
    } else {
        275.0 + p.stats.pass * 22.0 + p.pass_speed * 120.0
    };
    let to = &game.players[receiver];
    let flight_time = from.distance(to.pos) / speed;
    let lead = to.pos + to.vel * flight_time.clamp(0.08, 0.48) * 0.72;
    game.kick(i, nrm(lead - from) * speed, false, Some(receiver));
}

fn ai_shoot(game: &mut Game, i: usize, point: Vec2) {
    let p = &game.players[i];
    let pos = p.pos;
    let speed = 470.0 + p.stats.shot * 24.0 + p.composed_pace();
    let aim = point + vec2(0.0, gen_range(-14.0, 14.0));
    game.kick(i, nrm(aim - pos) * speed, true, None);
    let phrases = ["HAVE A GO!", "TOP BINS!", "LET IT FLY!", "WHY NOT?!"];
    game.phrase(
        phrases[gen_range(0, phrases.len())],
        Some(i),
        pos,
        Color::from_rgba(255, 237, 166, 255),
    );
}

// Shoot, pass, burst away or dribble. Returns where to run, or None after a kick.
fn carry_ball(game: &mut Game, i: usize) -> Option<Vec2> {
    let (side, pos) = (game.players[i].side, game.players[i].pos);
    if game.players[i].decision_timer <= 0.0 {
        game.players[i].decision_timer = gen_range(0.16, 0.28);
        let strain = game.strain();
        let angle = open_angle(side, pos);
        let distance = pos.distance(target_goal(side));
        let (point, clear) = best_shot(game, i);
        let good_shot = distance < 400.0
            && clear > 22.0
            && (angle > 0.62 || (angle > 0.42 && gen_range(0.0, 1.0) < 0.30));
        let last_chance = distance < 330.0 && angle > 0.30 && strain > 0.65 && clear > 18.0;
        if good_shot || last_chance {
            ai_shoot(game, i, point);
            return None;
        }
        let must_release = game.corner_time > 1.0 || game.hold_time > 4.0;
        if let Some((receiver, value)) = best_ai_pass(game, i, must_release) {
            let lane = lane_clearance(&game.players, side, pos, game.players[receiver].pos);
            let threshold = game.weights[side.idx()].pass_threshold
                - 22.0 * strain
                - (game.hold_time * 6.0).min(18.0);
            if must_release || (lane > 23.0 && value > threshold) {
                ai_pass(game, i, receiver);
                let (phrases, color): (&[&str], _) = if game.ball.is_cross {
                    (
                        &["BACK POST!", "ACROSS THE FACE!", "IN IT GOES!"],
                        Color::from_rgba(255, 239, 170, 255),
                    )
                } else {
                    (
                        &["HERE YOU GO!", "1-2!", "ON THE RUN!", "THREADING IT!"],
                        WHITE,
                    )
                };
                game.phrase(phrases[gen_range(0, phrases.len())], Some(i), pos, color);
                return None;
            }
        }
        if strain > 0.55 && game.players[i].stamina_now > 35.0 {
            let direction = dribble_direction(game, i);
            burst_dribble(game, i, direction);
        }
        game.players[i].run_target = pos + dribble_direction(game, i) * 130.0;
    }
    Some(game.players[i].run_target)
}

fn closest_ball_chaser(game: &Game, player: usize, target: Vec2) -> bool {
    let side = game.players[player].side;
    (0..10)
        .filter(|i| {
            let p = &game.players[*i];
            p.side == side && !p.keeper && p.stun_timer <= 0.0
        })
        .min_by(|a, b| {
            game.players[*a]
                .pos
                .distance(target)
                .total_cmp(&game.players[*b].pos.distance(target))
        })
        == Some(player)
}

fn chatter(game: &mut Game, i: usize, words: &[&str], per_second: f32, color: Color, dt: f32) {
    if game.players[i].talk_cooldown <= 0.0 && gen_range(0.0, 1.0) < per_second * dt {
        game.players[i].talk_cooldown = 4.5;
        let word = words[gen_range(0, words.len())];
        game.phrase(word, Some(i), game.players[i].pos, color);
    }
}

pub(super) fn update_ai(game: &mut Game, dt: f32, controlled: Option<usize>) {
    for p in &mut game.players {
        p.decision_timer = (p.decision_timer - dt).max(0.0);
        p.dribble_timer = (p.dribble_timer - dt).max(0.0);
        p.sprint_burst_timer = (p.sprint_burst_timer - dt).max(0.0);
        p.sprint_cooldown = (p.sprint_cooldown - dt).max(0.0);
        p.run_timer = (p.run_timer - dt).max(0.0);
        p.is_sprinting = false;
    }
    let carrier = game.ball.carrier;
    let attacking_side = carrier.map_or(game.ball.last_side, |c| game.players[c].side);
    let loose_target = clamp_pitch(game.ball.pos + game.ball.vel * 0.30, PLAYER_R);
    let receiver = game.ball.aim_target.filter(|_| carrier.is_none());
    // Where the attack is, or is about to be.
    let focus_player = carrier.or(receiver);
    let play = focus_player.map_or(loose_target, |i| game.players[i].pos);
    let defending_side = attacking_side.other();
    let press_point = if carrier.is_some() {
        play
    } else if let Some(r) = receiver {
        meet_ball(game, game.players[r].pos).lerp(play, 0.5)
    } else {
        loose_target
    };
    let orders = defensive_orders(game, defending_side, press_point, focus_player, controlled);
    for order in &orders {
        game.players[order.player].mark = order.mark;
    }

    for i in 0..10 {
        let p = &game.players[i];
        if p.keeper || Some(i) == controlled || p.slide_timer > 0.0 {
            continue;
        }
        if p.stun_timer > 0.0 {
            game.players[i].vel = Vec2::ZERO;
            continue;
        }
        let (side, pos, role) = (p.side, p.pos, p.role);
        let carrying = carrier == Some(i);
        let attacking = side == attacking_side;
        let mut urgent = carrying;
        let mut target = if carrying {
            match carry_ball(game, i) {
                Some(target) => target,
                None => continue,
            }
        } else if receiver == Some(i) {
            urgent = true;
            meet_ball(game, pos)
        } else if carrier.is_none()
            && receiver.is_none()
            && closest_ball_chaser(game, i, loose_target)
        {
            urgent = true;
            loose_target
        } else if attacking {
            if game.players[i].run_timer <= 0.0 {
                game.players[i].run_target = support_spot(game, i, play);
                game.players[i].run_timer = gen_range(0.24, 0.40);
            }
            let spot = game.players[i].run_target;
            if nearest_opponent_to(game, side, pos) > 145.0 {
                let words = ["I'M OPEN!", "OVER HERE!", "GIMME THAT!", "IN BEHIND!"];
                chatter(game, i, &words, 0.16, WHITE, dt);
            }
            spot
        } else if let Some(order) = orders.iter().find(|o| o.player == i) {
            urgent = order.pressing;
            order.target
        } else {
            shape_target(i, play, formation_of(game, side), false)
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
                0.12,
                Color::from_rgba(220, 242, 255, 255),
                dt,
            );
        }
        let forward_run = attacking
            && !carrying
            && role != PlayerRole::Anchor
            && (target.x - pos.x) * side.sign() > 35.0;
        let worth_sprinting = distance > 82.0 && (recovering || urgent || forward_run)
            // A carrier with someone right on them cannot open up their stride.
            && (!carrying || strain > 60.0);
        let p = &mut game.players[i];
        if p.sprint_burst_timer <= 0.0
            && p.sprint_cooldown <= 0.0
            && p.stamina_now > 22.0
            && worth_sprinting
        {
            p.sprint_burst_timer = gen_range(0.42, 0.70) + p.stats.iq * 0.012;
            p.sprint_cooldown = gen_range(1.10, 1.72) - p.stats.iq * 0.025;
        }
        p.is_sprinting = p.sprint_burst_timer > 0.0 && p.stamina_now > 2.0;
        if p.is_sprinting {
            p.stamina_now = (p.stamina_now - 24.0 * p.fatigue() * dt).max(0.0);
        } else {
            p.stamina_now = (p.stamina_now + 12.0 * (1.0 + p.recovery) * dt).min(100.0);
        }
        if carrying && p.dribble_timer > 0.0 {
            let burst_target = clamp_pitch(p.pos + p.dribble_dir * 200.0, PLAYER_R);
            let speed = burst_speed(p);
            move_toward(p, burst_target, speed, dt);
            continue;
        }
        let pace = match (carrying, p.is_sprinting) {
            (true, true) => 1.20,
            (true, false) => 0.93,
            (false, true) => 1.38,
            (false, false) => 1.0,
        };
        let waiting_to_cross = carrying && is_wide_attack(side, pos) && strain > 110.0;
        let speed = player_speed(p) * if waiting_to_cross { 0.6 } else { pace };
        move_toward(p, target, speed, dt);
    }

    for keeper in [4, 9] {
        update_keeper(game, keeper, dt);
        if game.ball.carrier == Some(keeper) && game.players[keeper].decision_timer <= 0.0 {
            game.players[keeper].decision_timer = 0.52;
            let must_release = game.hold_time > 2.0;
            if let Some((receiver, score)) = best_ai_pass(game, keeper, must_release) {
                if score > 25.0 || must_release {
                    ai_pass(game, keeper, receiver);
                    game.phrase(
                        "PLAYING OUT!",
                        Some(keeper),
                        game.players[keeper].pos,
                        WHITE,
                    );
                }
            }
        }
    }

    ai_slides(game, controlled, dt);
    resolve_slides(game, dt);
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
        let mut game = Game::new(W, H);
        game.reset_kickoff(W, H, Side::Home);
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
            gameplay::update_game(game, Vec2::ZERO, false, 0.011, W, H);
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
        assert!(is_cross_option(&game, 2, 0));
        let (receiver, _) = best_ai_pass(&game, 2, false).unwrap();
        assert_eq!(receiver, 0);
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
