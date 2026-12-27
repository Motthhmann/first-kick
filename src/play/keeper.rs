//! Goalkeepers: positioning, reactions, dives and what happens when they touch
//! the ball. The keeper is solid, so a save is always the ball meeting the body.
use crate::ai::{
    GOAL_HALF, answer_call, carry_ball, clamp_pitch, lane_clearance, move_toward,
    nearest_opponent_to, nrm, own_goal, player_speed, steer,
};
use crate::luck::gen_range;
use crate::passing::{aerial_speed, intercept, plan_pass};
use crate::*;

const DIVE_SECONDS: f32 = 0.34;

pub(crate) fn in_own_box(side: Side, pos: Vec2) -> bool {
    (pos.x - own_goal(side).x).abs() < (W - 64.0) * 0.14
        && (pos.y - H * 0.5).abs() < (H - 68.0) * 0.215
}

/// The keeper holding the ball in their box, waiting to restart play.
pub(crate) fn goal_kick(game: &Game) -> Option<usize> {
    game.ball.carrier.filter(|c| game.players[*c].protected())
}

/// Opponents have to leave the box while the keeper has the ball.
pub(crate) fn clear_the_box(game: &mut Game, dt: f32) {
    let Some(side) = goal_kick(game).map(|k| game.players[k].side) else {
        return;
    };
    for p in game.players.iter_mut() {
        if p.side != side && in_own_box(side, p.pos) {
            p.pos.x += side.sign() * 330.0 * dt;
        }
    }
}

/// How far the gloves reach beyond the body.
pub(crate) fn arm_reach(p: &Player) -> f32 {
    let long = if p.using(powers::Power::FullStretch) {
        1.5
    } else {
        1.0
    };
    (p.stats.height * 0.7 + p.stats.dive * 0.3) * long
}

/// Comes out of the box for the ball instead of waiting on the line.
fn roams(p: &Player) -> bool {
    p.role == PlayerRole::Rover || p.has(Ability::RushKeeper)
}

fn lunge_speed(p: &Player) -> f32 {
    250.0 + p.stats.dive * 16.0
}

fn reaction_delay(p: &Player) -> f32 {
    (0.215 - p.stats.reaction * 0.013).max(0.03)
}

/// The highest shot they get a hand to, in crossbars.
pub(crate) fn leap(p: &Player) -> f32 {
    0.56 + p.stats.height * 0.028 + p.stats.agility * 0.014
}

/// Share of its flight after which they can pick a high pass out of the air.
pub(crate) fn claims_from(p: &Player) -> f32 {
    0.78 - p.stats.height * 0.008 - p.stats.agility * 0.004
}

/// 0 to 1: how likely a shot is to get past a full dive. Pace and a well chosen corner
/// make it hard, and distance gives them time.
fn beats(p: &Player, gap: f32, speed: f32, time: f32) -> f32 {
    if p.using(powers::Power::FullStretch) {
        return 0.0;
    }
    let skill = (p.stats.dive + p.stats.reaction) * 0.5;
    let hard = 0.42 + (speed - 700.0) / 700.0 + (gap - 70.0) / 220.0;
    (hard - (skill - 5.5) * 0.07 - time * 0.55).clamp(0.0, 0.92)
}

pub(crate) fn update_keeper(game: &mut Game, idx: usize, dt: f32) {
    let k = &game.players[idx];
    if k.stun_timer > 0.0 {
        return;
    }
    let (side, pos) = (k.side, k.pos);
    let out = side.sign();
    let goal = own_goal(side);
    if game.ball.carrier == Some(idx) {
        carry(game, idx, dt);
        return;
    }
    let ball = &game.ball;
    let run_to = |game: &mut Game, point: Vec2| {
        let speed = player_speed(&game.players[idx]) * 1.25;
        move_toward(&mut game.players[idx], point, speed, dt);
    };
    // A pass is for them, so they go and get it like anybody else.
    if ball.carrier.is_none() && ball.aim_target == Some(idx) {
        let point = intercept(game, idx).0;
        run_to(game, point);
        return;
    }
    if ball.carrier.is_none() && ball.is_shot && ball.vel.x * out < -35.0 {
        face_shot(game, idx, dt);
        return;
    }
    if ball.carrier.is_none() && !ball.is_shot {
        let (point, mine) = intercept(game, idx);
        let theirs = game
            .players
            .iter()
            .enumerate()
            .filter(|(_, p)| p.side != side && !p.keeper)
            .map(|(i, _)| intercept(game, i).1)
            .fold(f32::MAX, f32::min);
        // Those who like to roam also sweep up in front of it, if they are sure.
        let sweeps = roams(&game.players[idx])
            && ball.aim_target.is_none()
            && (point.x - goal.x).abs() < W * 0.34
            && mine < theirs - 0.25;
        if (in_own_box(side, point) && mine < theirs + 0.05) || sweeps {
            run_to(game, point);
            return;
        }
    }
    // A pass that nobody has yet can still go wrong.
    let ours = ball.carrier.or(ball.aim_target);
    let safe = ours.is_some_and(|i| game.players[i].side == side);
    let attacking = safe && ball.last_side == side && (ball.pos.x - W * 0.5) * out > -140.0;
    let k = &game.players[idx];
    if k.has(Ability::RushKeeper) && (attacking || !in_own_box(side, pos)) {
        // Join the attack as a spare player, and race home when the ball is lost.
        let target = if attacking {
            if game.players[idx].run_timer <= 0.0 {
                game.players[idx].run_target = upfield_spot(game, idx);
                game.players[idx].run_timer = 0.35;
            }
            game.players[idx].run_target
        } else {
            goal + vec2(out * 60.0, 0.0)
        };
        let k = &game.players[idx];
        let speed = player_speed(k) * if attacking { 1.1 } else { RACE_HOME };
        move_toward(
            &mut game.players[idx],
            clamp_pitch(target, PLAYER_R),
            speed,
            dt,
        );
        return;
    }
    // Stand on the line from the goal centre to the ball, on a flat arc in front of goal.
    let to_ball = nrm(game.ball.pos - goal);
    let far = ((game.ball.pos.x - goal.x).abs() / W - 0.45).max(0.0);
    // Close the angle, but do not run into somebody who is about to shoot.
    let out_by = 50.0 * ((game.ball.pos.distance(goal) - 20.0) / 160.0).clamp(0.0, 1.0);
    let step = if roams(&game.players[idx]) {
        260.0 * far
    } else {
        0.0
    };
    let target = goal
        + vec2(
            out * (18.0 + out_by * to_ball.x.abs() + step),
            88.0 * to_ball.y,
        );
    shuffle(&mut game.players[idx], target, dt);
    game.players[idx].facing = vec2(out, 0.0);
}

// How much faster than usual a keeper runs back to an empty goal.
const RACE_HOME: f32 = 2.0;

/// As far forward as a playmaking keeper goes: the end of the middle third.
pub(crate) fn playmaker_reach(side: Side) -> f32 {
    W * 0.5 + side.sign() * W * 0.13
}

// Where a rush keeper offers themselves while their team attacks. The playmaker finds a
// gap in the middle of the pitch behind the ball. Once they play total football they
// arrive in the box as soon as the ball is near it.
fn upfield_spot(game: &Game, idx: usize) -> Vec2 {
    let k = &game.players[idx];
    let (side, out, ball) = (k.side, k.side.sign(), game.ball.pos);
    let goal = own_goal(side.other());
    let crashes = k.has(Ability::TotalFootball) && (goal.x - ball.x).abs() < W * 0.42;
    let mut spots = Vec::new();
    if crashes {
        for (depth, across) in [(90.0, 70.0), (90.0, -70.0), (170.0, 0.0), (230.0, 90.0)] {
            spots.push(goal + vec2(-out * depth, across));
            spots.push(goal + vec2(-out * depth, -across));
        }
    } else {
        let furthest = playmaker_reach(side);
        for back in [90.0, 160.0, 230.0] {
            let x = ball.x - out * back;
            let x = if out > 0.0 {
                x.min(furthest)
            } else {
                x.max(furthest)
            };
            for y in [0.26, 0.38, 0.50, 0.62, 0.74] {
                spots.push(vec2(x, H * y));
            }
        }
    }
    let mates = |spot: Vec2| {
        let others = game.players.iter().enumerate();
        let near = others.filter(|(j, p)| *j != idx && p.side == side && !p.keeper);
        near.map(|(_, p)| (1.0 - p.pos.distance(spot) / 130.0).max(0.0))
            .sum::<f32>()
    };
    let rate = |spot: Vec2| {
        nearest_opponent_to(game, side, spot).min(150.0) / 150.0
            + lane_clearance(&game.players, side, ball, spot).min(70.0) / 70.0
            - mates(spot)
            - k.pos.distance(spot) / 700.0
    };
    let best = spots
        .into_iter()
        .max_by(|a, b| rate(*a).total_cmp(&rate(*b)));
    best.unwrap_or(k.pos)
}

impl Player {
    /// Keepers only pass, until they learn total football.
    pub(crate) fn may_shoot(&self) -> bool {
        !self.keeper || self.has(Ability::TotalFootball)
    }
}

fn shuffle(k: &mut Player, target: Vec2, dt: f32) {
    // Still getting up from a dive.
    let recovering = if k.dive_cooldown > 0.0 { 0.4 } else { 1.0 };
    let step = (75.0 + k.stats.agility * 10.0) * recovering * dt;
    k.pos.x += (target.x - k.pos.x).clamp(-step, step);
    k.pos.y += (target.y - k.pos.y).clamp(-step, step);
}

fn face_shot(game: &mut Game, idx: usize, dt: f32) {
    let k = &game.players[idx];
    let ball = &game.ball;
    let late = if ball.shimmer { 0.075 } else { 0.0 };
    if !ball.keeper_reacted && ball.age >= reaction_delay(k) + late {
        // Judge where the shot is going from how it moves now: curl and swerve
        // that come later fool the keeper, and hard shots are harder to read.
        let (from, vel) = match &game.fake_ball {
            Some(fake) if ball.fools_keeper => (fake.pos, fake.vel),
            _ => (ball.pos, ball.vel),
        };
        let time = ((k.pos.x - from.x) / vel.x).clamp(0.0, 1.2);
        let blur = (vel.length() * 0.05 - k.stats.reaction * 1.5).max(4.0)
            // Nobody can tell where a knuckleball will end up.
            + if ball.wobble { 50.0 } else { 0.0 };
        let reach = GOAL_HALF + 6.0;
        let y = (from.y + vel.y * time + gen_range(-blur, blur))
            .clamp(H * 0.5 - reach, H * 0.5 + reach);
        // Not everybody gets there in time: then the ball flies past their gloves.
        let gap = y - k.pos.y;
        let short = PLAYER_R + BALL_R + arm_reach(k) + 9.0;
        let fooled = if ball.wobble { 0.10 } else { 0.0 };
        let beaten = gen_range(0.0, 1.0) < beats(k, gap.abs(), vel.length(), time) + fooled;
        let gap = if beaten {
            gap.signum() * (gap.abs() - short).max(0.0)
        } else {
            gap
        };
        let y = k.pos.y + gap;
        let high = ball.rise > OVER_HEADS;
        let keeper = &mut game.players[idx];
        if high {
            keeper.jump_timer = JUMP_SECONDS;
        }
        keeper.run_target = vec2(keeper.pos.x, y);
        if gap.abs() > 16.0 && keeper.dive_cooldown <= 0.0 {
            keeper.dive_dir = vec2(0.0, gap.signum());
            keeper.dive_timer = (gap.abs() / lunge_speed(keeper)).min(DIVE_SECONDS);
            keeper.dive_cooldown =
                keeper.dive_timer + 0.45 * keeper.fatigue() / (1.0 + keeper.recovery);
        }
        game.ball.keeper_reacted = true;
    }
    let reacted = game.ball.keeper_reacted;
    let keeper = &mut game.players[idx];
    if keeper.dive_timer > 0.0 {
        keeper.pos.y += keeper.dive_dir.y * lunge_speed(keeper) * dt;
    } else if reacted {
        let target = keeper.run_target;
        shuffle(keeper, target, dt);
    }
}

/// The ball at their feet, after a pass from a teammate or outside the box. Hands are
/// not allowed and anybody may tackle them, so it goes away quickly.
fn clear_it(game: &mut Game, idx: usize, dt: f32) {
    steer(&mut game.players[idx], Vec2::ZERO, 1500.0, dt);
    if answer_call(game, idx) {
        return;
    }
    let k = &game.players[idx];
    let (side, pos) = (k.side, k.pos);
    // Clever keepers see trouble coming. With nobody near there is time to look up.
    let calm = ((nearest_opponent_to(game, side, pos) - 130.0) / 260.0).clamp(0.0, 1.0);
    if game.hold_time < 1.02 - k.stats.iq * 0.04 + 0.5 * calm {
        return;
    }
    let plan = plan_pass(game, idx, true).filter(|p| p.score > 0.20);
    let kick = plan.map_or_else(|| hoof(game, idx), |p| Kick::pass(&p));
    let words = ["AWAY!", "GET RID!", "NOT IN MY HOUSE!"];
    game.phrase(words[gen_range(0, words.len())], Some(idx), pos, WHITE);
    game.strike(idx, kick);
}

// Nothing on: as far as it goes, toward whoever has the most room up there.
fn hoof(game: &Game, idx: usize) -> Kick {
    let k = &game.players[idx];
    let out = k.side.sign();
    let room = |i: &usize| {
        let at = game.players[*i].pos;
        nearest_opponent_to(game, k.side, at).min(200.0) + (at.x - k.pos.x) * out * 0.6
    };
    let mates = (0..10).filter(|i| game.players[*i].side == k.side && *i != idx);
    let mate = mates.max_by(|a, b| room(a).total_cmp(&room(b)));
    let to = mate.map_or(k.pos, |i| game.players[i].pos) + vec2(out * 70.0, 0.0);
    let to = clamp_pitch(to, 60.0);
    Kick {
        receiver: mate,
        through: true,
        aerial: true,
        ..Kick::along(to, aerial_speed(k, k.pos.distance(to)))
    }
}

fn carry(game: &mut Game, idx: usize, dt: f32) {
    let k = &game.players[idx];
    if !k.protected() && (in_own_box(k.side, k.pos) || !k.has(Ability::RushKeeper)) {
        clear_it(game, idx, dt);
        return;
    }
    if !k.protected() {
        if let Some(target) = carry_ball(game, idx, dt) {
            let speed = player_speed(&game.players[idx]);
            move_toward(
                &mut game.players[idx],
                clamp_pitch(target, PLAYER_R),
                speed,
                dt,
            );
        }
        return;
    }
    if answer_call(game, idx) {
        return;
    }
    if game.players[idx].decision_timer > 0.0 {
        return;
    }
    game.players[idx].decision_timer = 0.15;
    // Give the opponents time to back off and teammates time to start their runs.
    let side = game.players[idx].side;
    let crowded = game
        .players
        .iter()
        .any(|p| p.side != side && p.pos.distance(game.players[idx].pos) < 260.0);
    let must_release = game.hold_time > 2.0;
    if game.hold_time < 0.9 || (crowded && !must_release) {
        return;
    }
    if let Some(plan) = plan_pass(game, idx, must_release)
        && (plan.score > 0.30 || must_release)
    {
        game.strike(idx, Kick::pass(&plan));
        game.phrase("PLAYING OUT!", Some(idx), game.players[idx].pos, WHITE);
    }
}

/// The ball has met the keeper at `point`. Returns false when a shot slips past
/// the fingertips.
pub(crate) fn touch_ball(game: &mut Game, idx: usize, point: Vec2) -> bool {
    let k = &game.players[idx];
    let (side, pos) = (k.side, k.pos);
    let speed = game.ball.vel.length();
    let was_shot = game.ball.is_shot && game.ball.last_side != side;
    if was_shot && dragons::blast_through(game, idx) {
        return false;
    }
    let k = &game.players[idx];
    // How far from the keeper the ball would pass if nobody touched it.
    let miss = (pos - point)
        .perp_dot(game.ball.vel.normalize_or_zero())
        .abs();
    let fingertips = !game.ball.keeper_checked && miss > PLAYER_R + BALL_R;
    if was_shot && fingertips {
        let burning = if game.ball.burning { 0.35 } else { 0.0 };
        let grip = 0.45 + k.stats.hands * 0.04 - speed / 3_000.0 - burning;
        if gen_range(0.0, 1.0) > grip {
            game.ball.keeper_checked = true;
            return false;
        }
    }
    let diving = k.dive_timer > 0.0;
    let punches = k.has(Ability::BigPunch);
    let mut hold = 1.05 - speed / 700.0 + k.stats.hands * 0.05 + k.grip;
    if diving {
        hold -= 0.20;
    }
    if fingertips
        || game.ball.wobble
        || game.ball.burning
        || game.ball.piercing
        || game.ball.comet
        || (punches && speed > 250.0)
    {
        hold = 0.0;
    }
    if game.ball.last_side == side {
        hold = 1.0;
    }
    if was_shot {
        count_save(game, idx, point);
        game.players[idx].flash_timer = 0.30;
        game.players[idx].hit_scale = if diving { 0.46 } else { 0.32 };
        if game.ball.meteor {
            // Stopped it, and is sorry they did.
            let k = &mut game.players[idx];
            k.stun_timer = 1.1;
            k.knock = vec2(-side.sign() * 150.0, 0.0);
        }
        game.spark_burst(pos, Color::from_rgba(255, 255, 238, 255), 10);
        game.phrase("DENIED!", Some(idx), pos, WHITE);
    }
    game.fake_ball = None;
    if gen_range(0.0, 1.0) < hold.clamp(0.0, 1.0) {
        game.stats.teams[side.idx()].held += was_shot as u32;
        game.players[idx].record.held += was_shot as u32;
        game.set_possession(idx);
        if was_shot {
            game.toast("The keeper holds it");
        }
        return true;
    }
    // Push it out and to the side, never back across goal.
    let away = (point.y - pos.y).signum();
    let direction = nrm(vec2(side.sign(), away * gen_range(0.6, 1.4)));
    let speed = if punches {
        620.0
    } else {
        (speed * 0.5).max(170.0)
    };
    deflect(game, idx, point, direction, speed);
    true
}

/// A shot is stopped at `point`. It is a save if it was going in.
pub(crate) fn count_save(game: &mut Game, idx: usize, point: Vec2) {
    let side = game.players[idx].side;
    let line = own_goal(side).x;
    let y = point.y + game.ball.vel.y * (line - point.x) / game.ball.vel.x;
    if (y - H * 0.5).abs() >= GOAL_HALF || game.ball.rise > 1.0 {
        return;
    }
    game.stats.teams[side.idx()].saves += 1;
    game.stats.teams[side.other().idx()].on_target += 1;
    game.players[idx].record.saves += 1;
    game.cue(Cue::Save);
    abilities::on_save(game, idx);
    if let Some(shooter) = game.ball.kicker {
        game.players[shooter].record.on_target += 1;
    }
}

/// The ball leaves `point` as a loose one that nobody kicked.
pub(crate) fn deflect(game: &mut Game, idx: usize, point: Vec2, direction: Vec2, speed: f32) {
    game.fake_ball = None;
    game.ball = Ball {
        pos: point + direction * 4.0,
        vel: direction * speed,
        last_side: game.players[idx].side,
        kick_pos: point,
        ..Default::default()
    };
    // It must get away before the keeper can claim it.
    game.players[idx].kick_timer = 0.28;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rush_keeper_runs_the_middle_and_never_shoots() {
        let (mut middle, mut upfield, mut passes) = (0, 0, 0);
        for seed in 0..6 {
            crate::luck::srand(seed);
            let mut game = Game::new();
            game.reset_kickoff(Side::Home);
            game.autoplay = true;
            game.players[4].abilities.push(Ability::RushKeeper);
            for _ in 0..4000 {
                gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
                if game.phase != Phase::Playing {
                    game.reset_kickoff(Side::Home);
                    game.phase = Phase::Playing;
                    continue;
                }
                let k = &game.players[4];
                if !in_own_box(k.side, k.pos) {
                    upfield += 1;
                    middle += (k.pos.x < W * 0.70) as u32;
                }
            }
            assert_eq!(game.players[4].record.shots, 0);
            passes += game.players[4].record.passes;
        }
        assert!(upfield > 3000, "upfield for {upfield} steps");
        assert!(middle * 100 > upfield * 97, "{middle} of {upfield}");
        assert!(passes > 3, "{passes} passes");
    }

    #[test]
    fn you_can_play_a_rush_keeper_only_when_they_are_out() {
        let mut game = at_the_back(1, true);
        assert!(!game.playable(4));
        game.players[4].pos = vec2(500.0, 400.0);
        assert!(game.playable(4));
        assert!(!game.players[4].may_shoot());
        game.players[4].abilities.push(Ability::TotalFootball);
        assert!(game.players[4].may_shoot());
    }

    fn shot_at(y: f32, distance: f32, speed: f32) -> (Game, usize) {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        game.autoplay = true;
        for i in (0..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(70.0 + i as f32 * 40.0, 740.0);
        }
        game.players[0].pos = vec2(W - 32.0 - distance, H * 0.5);
        game.ball.carrier = Some(0);
        game.kick(0, Kick::shot(vec2(W - 32.0, y), speed));
        // Nobody follows up, so only the shot itself can score.
        game.players[0].stun_timer = 9.0;
        (game, 9)
    }

    fn goals(y: f32, distance: f32, speed: f32) -> u32 {
        (0..100)
            .map(|seed| {
                crate::luck::srand(seed);
                let (mut game, _) = shot_at(y, distance, speed);
                for _ in 0..120 {
                    gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
                }
                game.score[0] as u32
            })
            .sum()
    }

    #[test]
    fn a_shot_never_goes_through_the_keepers_body() {
        for speed in [300.0, 600.0, 900.0] {
            assert_eq!(goals(H * 0.5, 300.0, speed), 0, "at speed {speed}");
        }
    }

    #[test]
    fn a_hard_close_shot_into_the_corner_usually_scores_and_a_soft_one_does_not() {
        let corner = H * 0.5 + 104.0;
        assert!(goals(corner, 200.0, 720.0) > 60);
        assert!(goals(corner, 420.0, 420.0) < 40);
    }

    // Your defender in front of the box, with everybody else further up.
    fn at_the_back(seed: u64, rushes: bool) -> Game {
        crate::luck::srand(seed);
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        for i in (0..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(620.0 + i as f32 * 40.0, 120.0 + i as f32 * 60.0);
        }
        if rushes {
            game.players[4].abilities.push(Ability::RushKeeper);
        }
        game.players[3].pos = vec2(420.0, 300.0);
        game.selected = 3;
        game.ball.carrier = Some(3);
        game
    }

    #[test]
    fn a_back_pass_reaches_the_keeper_who_clears_it() {
        let mut away = 0;
        for seed in 0..60 {
            let mut game = at_the_back(seed, seed % 2 == 0);
            // At their feet, or into the space next to them.
            let to = game.players[4].pos
                + if seed % 3 == 0 {
                    vec2(70.0, 60.0)
                } else {
                    Vec2::ZERO
                };
            let kick = controls::planned_kick(&game, to).unwrap();
            assert_eq!(kick.receiver, Some(4));
            controls::release_aim(&mut game, to);
            let mut got_it = false;
            for _ in 0..320 {
                gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
                if game.ball.carrier == Some(4) {
                    got_it = true;
                    assert!(!game.players[4].protected(), "hands on a back pass");
                } else if got_it {
                    break;
                }
            }
            assert!(got_it, "seed {seed}: the ball never reached them");
            assert_eq!(game.score, [0, 0]);
            away += (game.ball.carrier != Some(4) && game.ball.last_side == Side::Home) as u32;
        }
        assert!(away > 50, "cleared {away} of 60");
    }

    #[test]
    fn a_keeper_with_the_ball_at_their_feet_can_be_tackled() {
        let mut lost = 0;
        for seed in 0..60 {
            let mut game = at_the_back(seed, false);
            game.autoplay = true;
            let spot = game.players[4].pos;
            for (i, y) in [(5, -50.0), (6, 50.0)] {
                game.players[i].pos = spot + vec2(45.0, y);
            }
            game.ball.aim_target = Some(4);
            game.ball.carrier = None;
            game.ball.kicker = Some(3);
            game.set_possession(4);
            for _ in 0..90 {
                gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
            }
            lost += (game.players[4].record.lost > 0) as u32;
        }
        assert!(lost > 40, "lost {lost} of 60");
        // In their hands nobody touches it.
        let mut game = at_the_back(1, false);
        game.ball = Ball {
            last_side: Side::Away,
            ..Default::default()
        };
        game.set_possession(4);
        assert!(game.players[4].protected());
    }

    #[test]
    fn keepers_hold_soft_shots() {
        let held = (0..100)
            .filter(|seed| {
                crate::luck::srand(*seed);
                let (mut game, keeper) = shot_at(H * 0.5 + 10.0, 300.0, 380.0);
                while game.ball.carrier.is_none() && game.ball.is_shot {
                    gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
                }
                game.ball.carrier == Some(keeper)
            })
            .count();
        assert!(held > 70, "held {held}");
    }
}
