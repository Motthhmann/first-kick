//! Ball flight and pass planning. A pass is aimed at a place, not a player: the
//! planner compares when the ball, the receiver and every opponent can get there.
use crate::ai::{
    clamp_pitch, in_corner, is_cross_option, nearest_opponent_to, player_speed, threat,
};
use crate::keeper::in_own_box;
use crate::*;
use macroquad::rand::gen_range;

/// Share of its speed the ball loses per second, so speed falls evenly with distance.
pub(crate) const DRAG: f32 = 0.65;
/// Share of its speed a high pass keeps when it lands.
pub(crate) const LANDING_SPEED: f32 = 0.22;

pub(crate) fn ball_time(speed: f32, distance: f32) -> f32 {
    let left = 1.0 - DRAG * distance / speed.max(1.0);
    if left <= 0.02 { 9.0 } else { -left.ln() / DRAG }
}

/// A point on a curled path. `bow` is the angle between the first touch and the
/// straight line; `s` runs from 0 at the start to 1 at the target.
pub(crate) fn arc_point(from: Vec2, to: Vec2, bow: f32, s: f32) -> Vec2 {
    let chord = to - from;
    from + chord * s + chord.perp() * (2.0 * (bow * 0.5).tan() * s * (1.0 - s))
}

/// Seconds until this player can touch a ball at `point`.
pub(crate) fn travel_time(p: &Player, point: Vec2) -> f32 {
    let distance = (p.pos.distance(point) - PLAYER_R - BALL_R).max(0.0);
    p.stun_timer + distance / (player_speed(p) * 1.25)
}

fn ball_after(ball: &Ball, seconds: f32) -> Vec2 {
    if let Some((left, lands)) = ball.landing() {
        let direction = ball.vel.normalize_or_zero();
        let speed = ball.vel.length() * LANDING_SPEED;
        let rolled = speed / DRAG * (1.0 - (-DRAG * (seconds - lands).max(0.0)).exp());
        return clamp_pitch(ball.pos + direction * (left + rolled), BALL_R);
    }
    let speed = ball.vel.length();
    let distance = speed / DRAG * (1.0 - (-DRAG * seconds).exp());
    let point = match ball.bend_to {
        Some(target) => {
            let to_target = target - ball.pos;
            let s = distance / to_target.length().max(1.0);
            let bow = to_target.angle_between(ball.vel);
            arc_point(ball.pos, target, bow, s.min(1.0))
        }
        None => ball.pos + ball.vel.normalize_or_zero() * distance,
    };
    clamp_pitch(point, BALL_R)
}

/// The first place this player can meet the moving ball, and how long it takes.
pub(crate) fn intercept(game: &Game, i: usize) -> (Vec2, f32) {
    let p = &game.players[i];
    // Nobody reaches a high pass before it comes down.
    let lands = game.ball.landing().map_or(0.0, |(_, lands)| lands);
    for step in 0..24 {
        let seconds = step as f32 * 0.07;
        let point = ball_after(&game.ball, seconds);
        if seconds >= lands && travel_time(p, point) <= seconds {
            return (point, seconds);
        }
    }
    let point = ball_after(&game.ball, 1.6);
    (point, travel_time(p, point).max(1.6))
}

pub(crate) fn max_pass_speed(p: &Player) -> f32 {
    let quarterback = if p.has(Ability::Quarterback) {
        1.4
    } else {
        1.0
    };
    (330.0 + p.stats.pass * 28.0 + p.pass_speed * 120.0) * quarterback
}

/// Fast enough to arrive with `arrival` speed left, within what the player can do.
pub(crate) fn pass_speed(p: &Player, distance: f32, arrival: f32) -> f32 {
    (arrival + DRAG * distance).clamp(280.0, max_pass_speed(p))
}

/// Speed of a ball into space: as firm as the runner can still catch up with.
pub(crate) fn through_speed(p: &Player, runner: &Player, point: Vec2) -> f32 {
    let distance = p.pos.distance(point);
    let run = travel_time(runner, point);
    let speeds = [240.0, 190.0, 140.0].map(|arrival| pass_speed(p, distance, arrival));
    let catchable = |speed: &f32| run <= ball_time(*speed, distance) + 0.10;
    speeds.into_iter().find(catchable).unwrap_or(speeds[2])
}

// Seconds by which the ball beats the best-placed opponent along the whole path.
fn safety_margin(
    game: &Game,
    side: Side,
    from: Vec2,
    to: Vec2,
    bow: f32,
    speed: f32,
    met: f32,
) -> f32 {
    let length = from.distance(to);
    let mut margin = f32::MAX;
    for k in 1..=7 {
        let s = k as f32 / 7.0;
        let point = arc_point(from, to, bow, s);
        let mut arrives = ball_time(speed, length * s);
        if k == 7 {
            arrives = arrives.max(met);
        }
        let in_the_way = |p: &&Player| p.side != side && (!p.keeper || in_own_box(p.side, point));
        for p in game.players.iter().filter(in_the_way) {
            margin = margin.min(travel_time(p, point) + 0.15 - arrives);
        }
    }
    margin
}

/// 0 to 1: how likely a pass is to get through.
pub(crate) fn pass_safety(
    game: &Game,
    i: usize,
    receiver: usize,
    to: Vec2,
    bow: f32,
    speed: f32,
) -> f32 {
    let p = &game.players[i];
    let met = travel_time(&game.players[receiver], to);
    let margin = safety_margin(game, p.side, p.pos, to, bow, speed, met);
    ((margin + 0.05) / 0.30).clamp(0.0, 1.0)
}

/// Speed of a high pass. It keeps this until it lands, so it beats any ground pass.
pub(crate) fn aerial_speed(p: &Player, distance: f32) -> f32 {
    let airmail = if p.has(Ability::Airmail) { 1.35 } else { 1.0 };
    // Short ones still need a moment in the air.
    ((560.0 + p.stats.pass * 45.0) * airmail).min(distance / 0.35 * airmail)
}

/// 0 to 1: how likely the receiver is to be first where a high pass lands.
pub(crate) fn aerial_safety(game: &Game, i: usize, receiver: usize, to: Vec2) -> f32 {
    let p = &game.players[i];
    let distance = p.pos.distance(to);
    let lands = distance / aerial_speed(p, distance);
    let met = lands.max(travel_time(&game.players[receiver], to));
    let margin = game
        .players
        .iter()
        .filter(|o| o.side != p.side && (!o.keeper || in_own_box(o.side, to)))
        .map(|o| travel_time(o, to) + 0.15 - met)
        .fold(f32::MAX, f32::min);
    ((margin + 0.05) / 0.30).clamp(0.0, 1.0)
}

/// Turn a kicked ball toward its target: passes toward the receiver, shots back
/// inside the posts. Better passers and shooters get more of it.
pub(crate) fn home_in(game: &mut Game, dt: f32) {
    let ball = &game.ball;
    // A curling or swerving ball already has a path of its own.
    let Some(kicker) = ball
        .kicker
        .filter(|_| ball.bend_to.is_none() && !ball.wobble && ball.flight == 0.0)
    else {
        return;
    };
    let skill = &game.players[kicker].stats;
    let pull = if game.players[kicker].has(Ability::OnAString) {
        2.0
    } else {
        1.0
    };
    let (to_target, rate) = if ball.is_shot {
        let side = ball.last_side.sign();
        let ahead = W * 0.5 + side * (W * 0.5 - 32.0) - ball.pos.x;
        if ahead * side <= 0.0 || ball.vel.x * side <= 0.0 {
            return;
        }
        let y = ball.pos.y + ball.vel.y / ball.vel.x * ahead;
        let inside = H * 0.15 - BALL_R * 2.0;
        let y = y.clamp(H * 0.5 - inside, H * 0.5 + inside);
        let close = (ball.kick_pos.x - ball.pos.x - ahead).abs() < 240.0;
        let fox = close && game.players[kicker].has(Ability::FoxInTheBox);
        let rate = 0.07 * skill.shot * if fox { 2.2 } else { 1.0 };
        (vec2(ahead, y - ball.pos.y), rate)
    } else if let Some(receiver) = ball.aim_target {
        let r = &game.players[receiver];
        let target_man = if r.has(Ability::TargetMan) { 2.0 } else { 1.0 };
        let pull = pull * target_man;
        let gap = r.pos.distance(ball.pos);
        // Into space the pull starts late, or it would drag the ball back to where
        // the runner set off from.
        let range = if ball.through {
            30.0 + 7.0 * skill.pass
        } else {
            60.0 + 16.0 * skill.pass * pull
        };
        if gap > range {
            return;
        }
        (r.pos - ball.pos, 0.30 * skill.pass * pull)
    } else {
        return;
    };
    let off = ball.vel.angle_between(to_target);
    // Never turn a ball around that has already gone past.
    if off.abs() < 1.4 {
        let turn = off.clamp(-rate * dt, rate * dt);
        game.ball.vel = Vec2::from_angle(turn).rotate(game.ball.vel);
    }
}

#[derive(Clone, Copy)]
pub(crate) struct PassPlan {
    pub(crate) receiver: usize,
    pub(crate) point: Vec2,
    pub(crate) speed: f32,
    pub(crate) bow: f32,
    pub(crate) through: bool,
    pub(crate) aerial: bool,
    pub(crate) score: f32,
}

/// The best pass on: to feet, to the side away from pressure, or into space.
/// `any_range` is for a player who has to get rid of the ball.
pub(crate) fn plan_pass(game: &Game, from: usize, any_range: bool) -> Option<PassPlan> {
    let passer = &game.players[from];
    let side = passer.side;
    let origin = passer.pos;
    let here = threat(side, origin);
    let sloppy = 0.08 * (1.0 - game.skill[side.idx()].attack);
    let curl = passer.max_curl(false);
    let weights = &game.weights[side.idx()];
    let range = if any_range {
        45.0..=900.0
    } else {
        60.0..=620.0
    };
    let mut best: Option<PassPlan> = None;
    for (i, r) in game.players.iter().enumerate() {
        if i == from || r.side != side || r.stun_timer > 0.0 || r.protected() {
            continue;
        }
        let moving_to = r.pos + r.vel * 0.25;
        let mut spots = vec![(moving_to, false)];
        for k in 0..8 {
            let direction = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
            spots.push((moving_to + direction * 65.0, false));
        }
        if !r.keeper {
            for angle in [-0.7_f32, -0.35, 0.0, 0.35, 0.7] {
                for reach in [130.0, 200.0, 280.0] {
                    let run = vec2(side.sign() * angle.cos(), angle.sin()) * reach;
                    spots.push((r.pos + run, true));
                }
            }
        }
        for (point, through) in spots {
            let distance = origin.distance(point);
            if point != clamp_pitch(point, 42.0)
                || !(45.0..=900.0).contains(&distance)
                || (in_corner(side, point) && !any_range)
            {
                continue;
            }
            let speed = if through {
                through_speed(passer, r, point)
            } else {
                pass_speed(passer, distance, 240.0)
            };
            let patience = if through { 0.40 } else { 0.15 };
            let run = travel_time(r, point);
            let on_ground = range.contains(&distance)
                && speed - DRAG * distance >= 60.0
                && run <= ball_time(speed, distance) + patience;
            let mut bow = 0.0;
            let mut safety = -1.0;
            if on_ground {
                safety = pass_safety(game, from, i, point, 0.0, speed);
            }
            if on_ground && safety < 0.9 {
                // Bend it around whoever is in the way.
                for option in [-curl, curl] {
                    let curled = pass_safety(game, from, i, point, option, speed);
                    if curled > safety + 0.1 {
                        (bow, safety) = (option, curled);
                    }
                }
            }
            // Go over the top when the way along the ground is shut or too long.
            let high = aerial_speed(passer, distance);
            let mut aerial = false;
            // Reserved for goal kicks, crosses and long balls, or duels never happen.
            let worth_it = distance > 230.0
                && (passer.protected()
                    || is_cross_option(game, from, point)
                    || distance > 430.0
                    || weights.long_ball > 0.0);
            if worth_it && safety < 0.2 + weights.long_ball && run <= distance / high + 0.20 {
                let over = aerial_safety(game, from, i, point);
                if over > safety + 0.15 {
                    (aerial, safety, bow) = (true, over, 0.0);
                }
            }
            if safety < 0.0 {
                continue;
            }
            let speed = if aerial { high } else { speed };
            let gain = threat(side, point) - here;
            let room = nearest_opponent_to(game, side, point).min(180.0) / 180.0;
            let mut value = 0.25 + 1.6 * gain + 0.35 * room;
            if aerial && !passer.protected() {
                value -= 0.40 - weights.long_ball;
            }
            // Give it to the one they are built around, or whoever asks for it most.
            if weights.feed == Some(i % 5) {
                value += 0.28;
            } else if r.has(Ability::TargetMan) {
                value += 0.12;
            }
            if passer.protected() {
                // A short ball near your own goal is asking for trouble.
                value += (point.x - origin.x) * side.sign() * 0.0006 - 0.15;
            }
            if through {
                value += 0.6 * gain.max(0.0) - 0.06;
            }
            if is_cross_option(game, from, point) {
                value += if aerial { -0.25 } else { 0.22 };
            }
            let score = safety * value
                - (1.0 - safety) * 0.60
                - distance * 0.0002
                // Players with little vision, and weaker teams, misjudge what is on.
                + gen_range(-1.0, 1.0) * ((10.0 - passer.stats.vision) * 0.012 + sloppy);
            if best.is_none_or(|b| score > b.score) {
                best = Some(PassPlan {
                    receiver: i,
                    point,
                    speed,
                    bow,
                    through,
                    aerial,
                    score,
                });
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(positions: &[(usize, f32, f32)]) -> Game {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        game.autoplay = true;
        // No misjudged passes, so the plan does not depend on luck.
        game.skill[0].attack = 1.0;
        game.players[1].stats.vision = 10.0;
        for i in (0..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(70.0 + i as f32 * 40.0, 740.0);
        }
        for (i, x, y) in positions {
            game.players[*i].pos = vec2(*x, *y);
        }
        game.ball.carrier = Some(positions[0].0);
        game
    }

    #[test]
    fn a_runner_with_space_ahead_gets_a_through_ball() {
        // The striker is level with their marker; the space is behind the defence.
        let game = scene(&[(1, 560.0, 400.0), (0, 760.0, 300.0), (8, 745.0, 240.0)]);
        let plan = plan_pass(&game, 1, false).unwrap();
        let to = plan.point;
        assert!(
            plan.receiver == 0 && plan.through,
            "{} to {to}",
            plan.receiver
        );
        assert!(to.x > 860.0, "played to {to}");
    }

    #[test]
    fn a_marked_receiver_gets_the_ball_on_the_far_side_from_the_marker() {
        let mut game = scene(&[(1, 500.0, 400.0), (2, 500.0, 620.0), (8, 545.0, 620.0)]);
        // Too slow to be sent running past the marker instead.
        game.players[2].stats.speed = 3.0;
        // Nobody else is available.
        game.players[0].stun_timer = 9.0;
        game.players[3].stun_timer = 9.0;
        let plan = plan_pass(&game, 1, false).unwrap();
        assert_eq!(plan.receiver, 2);
        let gap = plan.point.distance(game.players[8].pos);
        assert!(gap > 65.0, "played to {}", plan.point);
    }

    #[test]
    fn a_curled_kick_follows_its_arc_to_the_target() {
        for bow in [-0.4_f32, 0.4] {
            let mut game = scene(&[(0, 400.0, 400.0)]);
            game.players[0].shot_curve = 30.0;
            let to = vec2(800.0, 400.0);
            game.kick(
                0,
                Kick {
                    bow,
                    ..Kick::shot(to, 600.0)
                },
            );
            let (mut widest, mut closest) = (0.0_f32, f32::MAX);
            for _ in 0..90 {
                gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
                let offset = game.ball.pos.y - 400.0;
                widest = if offset.abs() > widest.abs() {
                    offset
                } else {
                    widest
                };
                closest = closest.min(game.ball.pos.distance(to));
            }
            assert!(widest * bow > 0.0 && widest.abs() > 25.0, "bent {widest}");
            assert!(closest < 15.0, "missed by {closest}");
        }
    }
}
