//! Skill moves on the ball. The defenders ahead decide the move: none gives a
//! burst, one a roulette around them, two or more a zigzag between them. The
//! path is steered around where each defender is now, not where they were.
use crate::abilities::on_burst;
use crate::ai::{clamp_pitch, nrm, player_speed, steer};
use crate::duel::max_pressure;
use crate::luck::gen_range;
use crate::*;
use std::f32::consts::TAU;

const COST: f32 = 18.0;
const RECHARGE: f32 = 0.48;
// How far to the side of a defender the ball carrier passes.
const GATE: f32 = 64.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Move {
    Burst,
    Roulette,
    Zigzag,
}

// Defenders to go past, nearest first, each with the side to pass them on.
fn gates(game: &Game, i: usize, direction: Vec2) -> Vec<(usize, f32)> {
    let me = &game.players[i];
    let across = |j: usize| direction.perp_dot(game.players[j].pos - me.pos);
    let along = |j: usize| direction.dot(game.players[j].pos - me.pos);
    let mut ahead: Vec<usize> = (0..10)
        .filter(|j| {
            let p = &game.players[*j];
            p.side != me.side
                && !p.keeper
                && p.stun_timer <= 0.0
                && (4.0..215.0).contains(&along(*j))
                && across(*j).abs() < 72.0
        })
        .collect();
    ahead.sort_by(|a, b| along(*a).total_cmp(&along(*b)));
    ahead.truncate(3);
    let Some(&first) = ahead.first() else {
        return Vec::new();
    };
    // There is only room to weave between two defenders who stand well apart.
    let room = |a: usize, b: usize| {
        along(b) - along(a) > 100.0 || (across(b) - across(a)).abs() > 2.0 * GATE
    };
    // Go between the first two, or past them on the side they left open.
    let mut side = match ahead.get(1) {
        Some(second) if room(first, *second) => (across(*second) - across(first)).signum(),
        Some(second) => -(across(first) + across(*second)).signum(),
        None => -across(first).signum(),
    };
    let beside = game.players[first].pos + direction.perp() * side * GATE;
    if beside != clamp_pitch(beside, PLAYER_R) {
        side = -side;
    }
    let mut out = Vec::new();
    for (n, j) in ahead.iter().enumerate() {
        if n > 0 && room(ahead[n - 1], *j) {
            side = -side;
        }
        out.push((*j, side));
    }
    out
}

/// Start a skill move toward `direction`. Costs stamina and shakes off pressure.
pub(crate) fn start(game: &mut Game, i: usize, direction: Vec2) -> bool {
    let relief = max_pressure(&game.players[i]) * 0.35;
    let gates = gates(game, i, direction);
    let p = &mut game.players[i];
    let phantom = if p.has(Ability::Phantom) { 2.0 } else { 1.0 };
    let cost = COST * phantom * (1.0 - p.trickery);
    if p.dribble_cooldown > 0.0 || p.stamina_now < cost {
        return false;
    }
    p.stamina_now -= cost;
    (p.dribble_move, p.dribble_timer) = match gates.len() {
        0 => (Move::Burst, 0.34),
        1 => (Move::Roulette, 0.50),
        n => (Move::Zigzag, 0.28 + 0.22 * n as f32),
    };
    p.dribble_total = p.dribble_timer;
    p.dribble_cooldown = p.dribble_timer + RECHARGE;
    p.dribble_dir = direction;
    p.gates = gates;
    game.pressure = (game.pressure - relief).max(0.0);
    game.stats.teams[game.players[i].side.idx()].skill_moves += 1;
    game.spark_burst(game.players[i].pos, Color::from_rgba(175, 242, 255, 230), 7);
    on_burst(game, i, direction);
    if game.players[i].has(Ability::DragonOfDarkness) {
        dragons::claw_past(game, i, direction);
    }
    game.cue(Cue::Whoosh);
    true
}

/// Move a player who is in the middle of a skill move.
pub(crate) fn advance(game: &mut Game, i: usize, dt: f32) {
    let direction = game.players[i].dribble_dir;
    let mut heading = direction;
    if let Some(&(defender, side)) = game.players[i].gates.first() {
        let to_defender = game.players[defender].pos - game.players[i].pos;
        if direction.dot(to_defender) < -6.0 {
            // Past them: they are wrong-footed for a moment.
            game.players[i].gates.remove(0);
            game.players[i].record.dribbles += 1;
            game.stats.teams[game.players[i].side.idx()].beaten += 1;
            rules::happened(game, i, rules::Event::Beat);
            let d = &mut game.players[defender];
            d.run_target = d.pos;
            d.run_timer = 0.38;
            let relief = max_pressure(&game.players[i]) * 0.15;
            game.pressure = (game.pressure - relief).max(0.0);
        } else {
            let gate = to_defender + direction.perp() * side * GATE + direction * 14.0;
            heading = nrm(gate);
        }
    }
    let p = &mut game.players[i];
    let pace = match p.dribble_move {
        Move::Burst => 1.75,
        Move::Roulette => 1.60,
        Move::Zigzag => 1.65,
    };
    let speed = player_speed(p) * pace;
    steer(p, heading * speed, 6000.0, dt);
    let color = Color::from_rgba(214, 246, 255, 70);
    // Just behind the runner, so it never covers them.
    let pos = p.pos - nrm(p.vel) * PLAYER_R * 1.7;
    if gen_range(0.0, 1.0) < dt * 60.0 {
        game.particles.push(Particle {
            pos,
            vel: Vec2::ZERO,
            life: 0.24,
            duration: 0.24,
            color,
            radius: PLAYER_R * 0.6,
        });
    }
}

// 0 at the start of the move, 1 at the end.
fn progress(p: &Player) -> f32 {
    1.0 - p.dribble_timer / p.dribble_total.max(0.01)
}

/// Where the ball sits relative to the direction the carrier runs in.
pub(crate) fn ball_turn(p: &Player) -> f32 {
    if p.dribble_timer <= 0.0 {
        return 0.0;
    }
    match p.dribble_move {
        Move::Burst => 0.0,
        // Dragged all the way round the body.
        Move::Roulette => progress(p) * TAU,
        // Tapped from foot to foot.
        Move::Zigzag => (progress(p) * TAU * 1.5).sin() * 1.0,
    }
}

/// How far the body has turned away from the viewer.
pub(crate) fn body_turn(p: &Player) -> f32 {
    if p.dribble_timer <= 0.0 {
        return 0.0;
    }
    match p.dribble_move {
        Move::Burst => 0.0,
        Move::Roulette => progress(p) * TAU,
        Move::Zigzag => ball_turn(p) * 0.8,
    }
}

/// Push the ball ahead and race for it. It suits fast players, and anyone who
/// gets there first can take the ball.
pub(crate) fn knock_on(game: &mut Game, i: usize, direction: Vec2) -> bool {
    let p = &mut game.players[i];
    if p.dribble_cooldown > 0.0 || p.stamina_now < COST {
        return false;
    }
    p.stamina_now -= COST;
    p.dribble_cooldown = 0.82;
    p.kick_timer = 0.25;
    p.facing = direction;
    game.ball = Ball {
        pos: p.pos + direction * (PLAYER_R + BALL_R + 2.0),
        vel: direction * player_speed(p) * 1.95,
        last_side: p.side,
        kicker: Some(i),
        kick_pos: p.pos,
        ..Default::default()
    };
    game.pressure = 0.0;
    game.cue(Cue::Pass);
    game.stats.teams[game.players[i].side.idx()].knock_ons += 1;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    // Striker at (500, 400) with away players at the given places, all standing still.
    fn against(defenders: &[(f32, f32)]) -> Game {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        for i in (1..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(60.0 + i as f32 * 40.0, 60.0);
        }
        game.players[0].pos = vec2(500.0, 400.0);
        for (slot, (x, y)) in [5, 6, 7].into_iter().zip(defenders) {
            game.players[slot].pos = vec2(*x, *y);
        }
        game
    }

    fn perform(game: &mut Game) -> (Move, f32) {
        assert!(start(game, 0, vec2(1.0, 0.0)));
        let kind = game.players[0].dribble_move;
        let mut closest = f32::MAX;
        while game.players[0].dribble_timer > 0.0 {
            advance(game, 0, 0.011);
            game.players[0].dribble_timer -= 0.011;
            for j in 5..8 {
                closest = closest.min(game.players[j].pos.distance(game.players[0].pos));
            }
        }
        (kind, closest)
    }

    #[test]
    fn the_defenders_ahead_decide_the_move() {
        let scenes: [(&[(f32, f32)], Move); 4] = [
            (&[], Move::Burst),
            (&[(570.0, 405.0)], Move::Roulette),
            (&[(560.0, 385.0), (640.0, 420.0)], Move::Zigzag),
            (&[(560.0, 385.0), (675.0, 420.0)], Move::Zigzag),
        ];
        for (defenders, expected) in scenes {
            let mut game = against(defenders);
            let (kind, closest) = perform(&mut game);
            assert_eq!(kind, expected);
            // Past everyone, without running through any of them.
            let beaten = defenders.iter().all(|d| game.players[0].pos.x > d.0);
            assert!(beaten, "{kind:?} ended at {}", game.players[0].pos);
            // Brushing shoulders is fine; the match pushes them apart.
            assert!(closest > PLAYER_R * 1.7, "{kind:?} came within {closest}");
        }
    }

    #[test]
    fn a_roulette_near_the_touchline_goes_round_the_inside() {
        let mut game = against(&[(570.0, 70.0)]);
        game.players[0].pos = vec2(500.0, 74.0);
        perform(&mut game);
        assert!(game.players[0].pos.y > 74.0 && game.players[0].pos.x > 570.0);
    }

    #[test]
    fn a_fast_player_reaches_their_own_knock_on() {
        let mut game = against(&[]);
        game.players[0].stats.speed = 8.0;
        assert!(knock_on(&mut game, 0, vec2(1.0, 0.0)));
        let mut run = |frames: usize| {
            for _ in 0..frames {
                gameplay::update_game(&mut game, vec2(1.0, 0.0), true, 0.011);
            }
            game.ball.carrier
        };
        assert_eq!(run(10), None);
        assert_eq!(run(140), Some(0));
    }
}
