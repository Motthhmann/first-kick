//! Goalkeepers: positioning, reactions, dives and what happens when they touch
//! the ball. The keeper is solid, so a save is always the ball meeting the body.
use crate::ai::{answer_call, carry_ball, clamp_pitch, move_toward, nrm, own_goal, player_speed};
use crate::passing::{intercept, plan_pass};
use crate::*;
use macroquad::rand::gen_range;

const GOAL_HALF: f32 = H * 0.15;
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
    let arms = if p.has(Ability::Octopus) { 1.4 } else { 1.0 };
    (p.stats.height * 0.7 + p.stats.dive * 0.3) * arms
}

fn lunge_speed(p: &Player) -> f32 {
    190.0 + p.stats.dive * 13.0
}

fn reaction_delay(p: &Player) -> f32 {
    0.255 - p.stats.reaction * 0.015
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
        if in_own_box(side, point) && mine < theirs + 0.05 {
            let speed = player_speed(&game.players[idx]) * 1.25;
            move_toward(&mut game.players[idx], point, speed, dt);
            return;
        }
    }
    let attacking = ball.last_side == side && (ball.pos.x - W * 0.5) * out > -60.0;
    let k = &game.players[idx];
    if k.has(Ability::RushKeeper) && (attacking || !in_own_box(side, pos)) {
        // Join the attack as a spare player, and race home when the ball is lost.
        let target = if attacking {
            let x = game.ball.pos.x - out * 200.0;
            let furthest = W * 0.5 + out * W * 0.24;
            let x = if out > 0.0 {
                x.min(furthest)
            } else {
                x.max(furthest)
            };
            vec2(x, H * 0.5 - (game.ball.pos.y - H * 0.5) * 0.4)
        } else {
            goal + vec2(out * 60.0, 0.0)
        };
        let speed = player_speed(k) * if attacking { 1.0 } else { 1.35 };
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
    let target = goal + vec2(out * (18.0 + 50.0 * to_ball.x.abs()), 88.0 * to_ball.y);
    shuffle(&mut game.players[idx], target, dt);
    game.players[idx].facing = vec2(out, 0.0);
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
    if !ball.keeper_reacted && ball.age >= reaction_delay(k) {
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
        let gap = y - k.pos.y;
        let keeper = &mut game.players[idx];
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

fn carry(game: &mut Game, idx: usize, dt: f32) {
    if !game.players[idx].protected() {
        if let Some(target) = carry_ball(game, idx) {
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
        game.kick(idx, Kick::pass(&plan));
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
    let mut hold = 1.05 - speed / 700.0 + k.stats.hands * 0.05;
    if diving {
        hold -= 0.20;
    }
    if fingertips
        || game.ball.wobble
        || game.ball.burning
        || game.ball.piercing
        || (punches && speed > 250.0)
    {
        hold = 0.0;
    }
    if game.ball.last_side == side {
        hold = 1.0;
    }
    if was_shot {
        let line = own_goal(side).x;
        let y = point.y + game.ball.vel.y * (line - point.x) / game.ball.vel.x;
        if (y - H * 0.5).abs() < GOAL_HALF {
            let team = &mut game.stats.teams[side.idx()];
            team.saves += 1;
            game.stats.teams[side.other().idx()].on_target += 1;
            game.players[idx].record.saves += 1;
            game.cue(Cue::Save);
            abilities::on_save(game, idx);
            if let Some(shooter) = game.ball.kicker {
                game.players[shooter].record.on_target += 1;
            }
        }
        game.players[idx].flash_timer = 0.30;
        game.players[idx].hit_scale = if diving { 0.46 } else { 0.32 };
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
    game.ball.pos = point + direction * 4.0;
    game.ball.vel = direction
        * if punches {
            620.0
        } else {
            (speed * 0.5).max(170.0)
        };
    game.ball.is_shot = false;
    game.ball.bend_to = None;
    game.ball.wobble = false;
    game.ball.flight = 0.0;
    game.ball.aim_target = None;
    game.ball.last_side = side;
    game.ball.kicker = None;
    // A parried ball must get away before the keeper can claim it.
    game.players[idx].kick_timer = 0.28;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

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
                macroquad::rand::srand(seed);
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

    #[test]
    fn keepers_hold_soft_shots() {
        let held = (0..100)
            .filter(|seed| {
                macroquad::rand::srand(*seed);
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
