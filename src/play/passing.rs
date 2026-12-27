//! Ball flight and pass planning. A pass is aimed at a place, not a player: the
//! planner compares when the ball, the receiver and every opponent can get there.
use crate::ai::{
    clamp_pitch, in_corner, is_cross_option, nearest_opponent_to, player_speed, threat,
};
use crate::keeper::in_own_box;
use crate::luck::gen_range;
use crate::*;

// Share of its speed the ball loses per second on grass, so speed falls evenly with
// distance.
const GRASS: f32 = 0.65;

/// The same on the ground they play on.
pub(crate) fn drag() -> f32 {
    GRASS * grounds::drag()
}
/// The same for shots, which are hit much cleaner.
const SHOT_DRAG: f32 = 0.30;
/// How high somebody aims who lifts a shot, in crossbars.
pub(crate) const HIGH: f32 = 0.80;
// How far up the pitch a crossbar is, for how much a cone matters upward.
const BAR: f32 = 95.0;
/// Share of its speed a high pass keeps when it lands.
pub(crate) const LANDING_SPEED: f32 = 0.22;

pub(crate) fn ball_time(speed: f32, distance: f32) -> f32 {
    let left = 1.0 - drag() * distance / speed.max(1.0);
    if left <= 0.02 {
        9.0
    } else {
        -left.ln() / drag()
    }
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

impl Ball {
    /// Share of its speed the ball is losing per second.
    pub(crate) fn drag(&self) -> f32 {
        match (self.comet, self.is_shot) {
            (true, true) => -1.30,
            (_, true) => SHOT_DRAG,
            _ => drag(),
        }
    }
}

/// How hard this player hits a shot. Physique is what makes defenders dangerous from far
/// away; whether it goes anywhere near the goal is another matter.
pub(crate) fn shot_speed(p: &Player, charge: f32) -> f32 {
    let full = 640.0 + p.stats.shot * 26.0 + p.stats.physique * 16.0 + p.shot_power * 150.0;
    full * (0.62 + 0.38 * charge)
}

/// Shooting from outside the box, by a distance.
pub(crate) fn far_out(p: &Player) -> bool {
    (ai::target_goal(p.side).x - p.pos.x).abs() > 300.0
}

fn ball_after(ball: &Ball, seconds: f32) -> Vec2 {
    if let Some((left, lands)) = ball.landing() {
        let direction = ball.vel.normalize_or_zero();
        if seconds < lands {
            return ball.pos + ball.vel * seconds;
        }
        let speed = ball.vel.length() * LANDING_SPEED;
        let rolled = speed / drag() * (1.0 - (-drag() * (seconds - lands).max(0.0)).exp());
        return clamp_pitch(ball.pos + direction * (left + rolled), BALL_R);
    }
    let drag = ball.drag();
    let distance = ball.vel.length() / drag * (1.0 - (-drag * seconds).exp());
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
    // Nobody reaches a high pass before it comes down. Those who go up for it meet it
    // a little earlier than those who wait for it to land.
    let from = if p.keeper {
        keeper::claims_from(p)
    } else if headers::goes_up(game, i) {
        headers::LOW_ENOUGH + 0.04
    } else {
        1.0
    };
    let lands = match (game.ball.landing(), game.ball.flying()) {
        (Some((_, lands)), Some(share)) if share < 1.0 => {
            lands * ((from - share) / (1.0 - share)).max(0.0)
        }
        _ => 0.0,
    };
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
    (arrival + drag() * distance).clamp(280.0, max_pass_speed(p))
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
    pass_safety_by(game, i, receiver, to, bow, speed, 0.0)
}

/// The same for a pass that surprises the defence by this many seconds.
pub(crate) fn pass_safety_by(
    game: &Game,
    i: usize,
    receiver: usize,
    to: Vec2,
    bow: f32,
    speed: f32,
    surprise: f32,
) -> f32 {
    let p = &game.players[i];
    let met = travel_time(&game.players[receiver], to);
    let margin = safety_margin(game, p.side, p.pos, to, bow, speed, met);
    ((margin + surprise + 0.05) / 0.30).clamp(0.0, 1.0)
}

/// Speed of a high pass. It keeps this until it lands, so it beats any ground pass.
pub(crate) fn aerial_speed(p: &Player, distance: f32) -> f32 {
    let airmail = if p.has(Ability::Airmail) { 1.35 } else { 1.0 };
    // Short ones still need a moment in the air.
    ((540.0 + p.stats.pass * 40.0) * airmail).min(distance / 0.50 * airmail) / grounds::hang()
}

/// 0 to 1: how likely the receiver is to be first where a high pass lands.
pub(crate) fn aerial_safety(game: &Game, i: usize, receiver: usize, to: Vec2) -> f32 {
    let p = &game.players[i];
    let distance = p.pos.distance(to);
    let lands = distance / aerial_speed(p, distance);
    let met = lands.max(travel_time(&game.players[receiver], to));
    // Opponents can also head it away just before it gets there.
    let margin = |o: &Player| {
        let early = [0.78, 0.90].map(|s| travel_time(o, p.pos.lerp(to, s)) - lands * s);
        let landed = travel_time(o, to) - met;
        // Getting there is one thing, winning it another.
        early.into_iter().map(|e| e + 0.12).fold(landed, f32::min) + 0.15
    };
    let margin = game
        .players
        .iter()
        .filter(|o| o.side != p.side && (!o.keeper || in_own_box(o.side, to)))
        .map(margin)
        .fold(f32::MAX, f32::min);
    ((margin + 0.05) / 0.30).clamp(0.0, 1.0)
}

// Degrees of cone for every point of Shot or Pass short of ten, and what nerves add.
const LOOSE_SHOT: f32 = 1.25;
const LOOSE_PASS: f32 = 0.40;

/// Half the angle of the cone a kick comes out of, in radians. Shot narrows it for shots
/// and Pass for passes, where it is much smaller. Being pressed widens it, unless they
/// have the composure to ignore that.
pub(crate) fn cone(game: &Game, i: usize, shot: bool) -> f32 {
    let p = &game.players[i];
    let pressed = if game.ball.carrier == Some(i) {
        game.strain().min(1.0)
    } else {
        0.0
    };
    let nerves = pressed * (1.0 - p.stats.composure / 10.0);
    let (stat, worst, horn) = if shot {
        (UpgradeStat::Shot, 9.0, gadgets::horn(game, i))
    } else {
        (UpgradeStat::Pass, 2.0, 0.0)
    };
    let calm = stray_degrees(p, stat).unwrap_or(0.0);
    (calm + worst * nerves + horn).to_radians()
}

/// The cone of one kick. How it is struck matters as well: bending it round the keeper is
/// the careful way, and a header is anything but.
pub(crate) fn kick_cone(game: &Game, i: usize, kick: &Kick) -> f32 {
    let p = &game.players[i];
    let exact = if kick.shot {
        p.using(powers::Power::Overcharge) || p.using(powers::Power::DeadEye)
    } else {
        p.has(Ability::DragonOfLight)
    };
    if exact {
        return 0.0;
    }
    let mut half = cone(game, i, kick.shot);
    if kick.header {
        half += if kick.shot { 3.0_f32 } else { 1.0 }.to_radians();
    }
    if !kick.shot {
        return half;
    }
    if kick.bow.abs() > 0.02 {
        half *= if p.has(Ability::Finesse) { 0.45 } else { 0.80 };
    }
    if p.has(Ability::LongShot) && far_out(p) {
        half *= 0.67;
    }
    half * p.steady.max(0.15)
}

/// Share of the lines of a cone that send a high shot over the bar.
pub(crate) fn over_the_bar(game: &Game, i: usize, kick: &Kick) -> f32 {
    let over = LINES
        .iter()
        .filter(|line| lift(game, i, kick, **line) > 1.0);
    over.count() as f32 / LINES.len() as f32
}

// How high a shot reaches the goal when it leaves along this line of the cone.
fn lift(game: &Game, i: usize, kick: &Kick, line: f32) -> f32 {
    let p = &game.players[i];
    let off = kick_cone(game, i, kick) * line / 3.0 * p.pos.distance(kick.to) / BAR;
    if p.has(Ability::TopBins) {
        return (kick.rise + off * 0.4).clamp(HIGH, 0.95);
    }
    (kick.rise + off).max(0.35)
}

/// How far a kick can be off without anybody near, for the stats that decide it.
pub(crate) fn stray_degrees(p: &Player, stat: UpgradeStat) -> Option<f32> {
    match stat {
        UpgradeStat::Shot => Some(LOOSE_SHOT * (10.0 - p.stats.shot).max(0.0)),
        UpgradeStat::Pass => Some(LOOSE_PASS * (10.0 - p.stats.pass).max(0.0)),
        _ => None,
    }
}

// A cone only has seven lines, from one edge to the other, and the middle ones come up
// most. In a narrow cone they are closer together than the ball is wide.
const LINES: [f32; 16] = [
    -3.0, -2.0, -2.0, -1.0, -1.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 3.0,
];

/// The same kick along one of the lines of the player's cone.
pub(crate) fn stray(game: &Game, i: usize, kick: Kick) -> Kick {
    let from = game.players[i].pos;
    let line = LINES[gen_range(0, LINES.len())] / 3.0;
    let turn = Vec2::from_angle(kick_cone(game, i, &kick) * line);
    let mut to = from + turn.rotate(kick.to - from);
    if !kick.shot {
        to = clamp_pitch(to, PLAYER_R);
    }
    let rise = if kick.rise > 0.0 {
        lift(game, i, &kick, LINES[gen_range(0, LINES.len())])
    } else {
        0.0
    };
    Kick { to, rise, ..kick }
}

/// Turn a kicked ball toward its target: passes toward the receiver, shots back
/// inside the posts. Better passers and shooters get more of it.
pub(crate) fn home_in(game: &mut Game, dt: f32) {
    let ball = &game.ball;
    // A curling or swerving ball already has a path of its own.
    let Some(kicker) = ball
        .kicker
        .filter(|_| ball.bend_to.is_none() && !ball.wobble && ball.flight == 0.0)
        .filter(|_| ball.prism == 0)
    else {
        return;
    };
    let skill = &game.players[kicker].stats;
    let pull = if game.players[kicker].has(Ability::DragonOfLight) {
        3.0
    } else if game.players[kicker].has(Ability::OnAString) {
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
        // A little at first, and more with every point.
        let rate = (0.05 + 0.004 * skill.shot) * skill.shot * if fox { 2.2 } else { 1.0 };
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
    /// 0 to 1: how likely it is to get there.
    pub(crate) safe: f32,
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
    let mind = mind::mind(game, from);
    let teamwork = game.skill[side.idx()].teamwork;
    // Some look for the best finisher before anybody else.
    let finisher = mind::best_finisher(game, side, from).filter(|_| mind.provide > 0.0);
    // A keeper who joined the midfield is there for the passes nobody else tries.
    let creative = passer.has(Ability::RushKeeper) && !passer.protected();
    let short = creative && passer.may_shoot();
    let range = if any_range {
        45.0..=900.0
    } else {
        60.0..=620.0
    };
    let mut best: Option<PassPlan> = None;
    for (i, r) in game.players.iter().enumerate() {
        if i == from || r.side != side || r.stun_timer > 0.0 {
            continue;
        }
        // Back to the keeper is the way out when there is no other.
        let back = r.keeper && in_own_box(side, r.pos);
        if back && !any_range && game.strain() < 0.35 {
            continue;
        }
        let mut moving_to = r.pos + r.vel * 0.25;
        if back {
            moving_to.x += side.sign() * 45.0;
        }
        let mut spots = vec![(moving_to, false)];
        for k in 0..8 {
            let direction = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
            spots.push((moving_to + direction * 65.0, false));
        }
        if !r.keeper || r.has(Ability::TotalFootball) {
            for angle in [-0.7_f32, -0.35, 0.0, 0.35, 0.7] {
                for reach in [130.0, 200.0, 280.0] {
                    let run = vec2(side.sign() * angle.cos(), angle.sin()) * reach;
                    spots.push((r.pos + run, true));
                }
            }
        }
        // Somebody was sent somewhere, so that is where they will be.
        let sent = game.runs[i].map(|r| r.to);
        if let Some(to) = sent {
            for share in [0.45, 0.75, 1.0] {
                spots.push((r.pos.lerp(to, share), true));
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
                && speed - drag() * distance >= 60.0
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
            let cross = is_cross_option(game, from, point);
            let worth_it = distance > if cross { 150.0 } else { 230.0 }
                && (passer.protected()
                    || cross
                    || distance > 430.0
                    || (creative && !short)
                    || weights.long_ball > 0.0);
            let shut = if cross { 0.55 } else { 0.20 } + weights.long_ball;
            if worth_it && safety < shut && run <= distance / high + 0.20 {
                let over = aerial_safety(game, from, i, point);
                if over > safety + 0.15 {
                    (aerial, safety, bow) = (true, over, 0.0);
                }
            }
            // Losing that one is as good as a goal.
            if safety < if back { 0.8 } else { 0.0 } {
                continue;
            }
            let speed = if aerial { high } else { speed };
            let gain = threat(side, point) - here;
            let room = nearest_opponent_to(game, side, point).min(180.0) / 180.0;
            let mut value = 0.25 + 1.6 * gain + 0.35 * room;
            if aerial && !passer.protected() {
                value -= if cross { 0.22 } else { 0.36 } - weights.long_ball;
            }
            // Give it to the one they are built around, or whoever asks for it most.
            if weights.feed == Some(i % 5) {
                value += 0.28;
            } else if r.has(Ability::TargetMan) {
                value += 0.12;
            }
            if finisher == Some(i) {
                value += 0.22 * mind.provide * threat(side, point).max(0.35);
            }
            if sent.is_some_and(|to| through && to.distance(point) < 130.0) {
                value += 0.08 + 0.20 * teamwork;
            }
            // Sideways and backward is fine for those who like to keep it.
            if weights.patience > 0.0 && !through && gain < 0.05 {
                value += 0.16 * weights.patience * safety;
            }
            if back {
                value -= 0.10;
            } else if r.keeper {
                // They came all this way to run the game, so let them, even from deeper.
                value += 0.20 - 0.8 * gain.min(0.0);
                // Nobody marks a keeper in the box.
                let tap_in = r.may_shoot() && point.distance(ai::target_goal(side)) < 260.0;
                value += if tap_in { 0.25 } else { 0.0 };
            }
            if passer.protected() {
                // A short ball near your own goal is asking for trouble.
                value += (point.x - origin.x) * side.sign() * 0.0006 - 0.15;
            }
            if through {
                value += 0.6 * gain.max(0.0) - 0.06;
            }
            if short {
                // Little ones round the corner, and the last one before the goal.
                value += if distance < 260.0 { 0.12 } else { -0.10 };
            } else if creative {
                value += 0.8 * gain.max(0.0);
                value += if aerial { 0.28 } else { 0.0 } + if through { 0.10 } else { 0.0 };
            }
            if cross {
                // In the air it is for those who are good in the air.
                let strong = 0.05 * (r.stats.physique - 5.0) + 0.15 * r.spring;
                value += if aerial { 0.15 + strong } else { 0.22 };
                value += 0.16 * (mind.cross - 0.3);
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
                    safe: safety,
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
    fn a_kick_leaves_along_one_of_seven_lines_in_a_cone_that_skill_narrows() {
        let lines = |shot: f32, pass: f32, is_shot: bool| {
            let mut game = scene(&[(0, 800.0, 400.0)]);
            game.players[0].stats.shot = shot;
            game.players[0].stats.pass = pass;
            let mut angles: Vec<i32> = (0..400)
                .map(|_| {
                    let kick = Kick {
                        shot: is_shot,
                        ..Kick::shot(vec2(1100.0, 400.0), 600.0)
                    };
                    let to = stray(&game, 0, kick).to - vec2(800.0, 400.0);
                    (to.to_angle().to_degrees() * 100.0).round() as i32
                })
                .collect();
            angles.sort();
            angles.dedup();
            angles
        };
        let widest = |angles: &[i32]| angles.iter().map(|a| a.abs()).max().unwrap();
        let (bad, good) = (lines(2.0, 5.0, true), lines(8.0, 5.0, true));
        assert!(bad.len() == 7 && good.len() == 7, "{bad:?}");
        assert!(widest(&bad) > widest(&good) * 3 && widest(&bad) < 1300);
        assert_eq!(lines(10.0, 5.0, true), [0]);
        // A pass strays far less than a shot by somebody just as good at it.
        assert!(widest(&lines(5.0, 5.0, false)) * 3 < widest(&lines(5.0, 5.0, true)));
        // Somebody in their face makes it worse, but not for the cool ones.
        let mut game = scene(&[(0, 800.0, 400.0)]);
        let calm = cone(&game, 0, true);
        game.pressure = 60.0;
        game.players[0].stats.composure = 1.0;
        let nervous = cone(&game, 0, true);
        game.players[0].stats.composure = 10.0;
        assert!(nervous > calm + 0.03 && cone(&game, 0, true) == calm);
    }

    #[test]
    fn nerves_spoil_the_aim_and_never_the_pace() {
        let mut game = scene(&[(0, 700.0, 400.0)]);
        game.ball.carrier = Some(0);
        let mut seen = Vec::new();
        for (composure, pressure) in [(9.0, 0.0), (1.0, 0.0), (9.0, 99.0), (1.0, 99.0)] {
            game.players[0].stats.composure = composure;
            game.pressure = pressure;
            seen.push((shot_speed(&game.players[0], 1.0), cone(&game, 0, true)));
        }
        assert!(seen.iter().all(|s| s.0 == seen[0].0));
        assert_eq!(seen[0].1, seen[1].1);
        assert!(seen[2].1 > seen[0].1 && seen[3].1 > seen[2].1 * 1.5);
    }

    #[test]
    fn an_enforcer_hits_it_harder_than_a_sniper_and_sprays_it() {
        let make = |role| crate::squad::recruit("x", role, 0, Side::Home);
        let (big, neat) = (make(PlayerRole::Enforcer), make(PlayerRole::Sniper));
        assert!(shot_speed(&big, 1.0) > shot_speed(&neat, 1.0));
        let off = |p: &Player| stray_degrees(p, UpgradeStat::Shot).unwrap();
        assert!(off(&big) > off(&neat) * 2.0);
    }

    #[test]
    fn a_curled_shot_strays_less_and_a_wild_high_one_can_miss_the_bar() {
        let mut game = scene(&[(0, 760.0, 400.0)]);
        game.ball.carrier = Some(0);
        let goal = vec2(W - 32.0, H * 0.5 + 80.0);
        let low = Kick::shot(goal, 800.0);
        let bent = Kick {
            bow: 0.3,
            ..Kick::shot(goal, 800.0)
        };
        assert!(kick_cone(&game, 0, &bent) < kick_cone(&game, 0, &low));
        let high = Kick {
            rise: HIGH,
            ..Kick::shot(goal, 800.0)
        };
        game.players[0].stats.shot = 2.0;
        assert!(over_the_bar(&game, 0, &high) > 0.1);
        game.players[0].stats.shot = 10.0;
        assert_eq!(over_the_bar(&game, 0, &high), 0.0);
        game.players[0].stats.shot = 2.0;
        game.players[0].abilities.push(Ability::TopBins);
        assert_eq!(over_the_bar(&game, 0, &high), 0.0);
    }

    #[test]
    fn a_high_shot_passes_over_a_defender_who_blocks_a_low_one() {
        let mut blocked = [0, 0];
        for seed in 0..30 {
            for (k, rise) in [0.0, HIGH].into_iter().enumerate() {
                crate::luck::srand(seed);
                let mut game = scene(&[(0, 800.0, 400.0), (5, 930.0, 400.0)]);
                game.ball.carrier = Some(0);
                game.kick(
                    0,
                    Kick {
                        rise,
                        ..Kick::shot(vec2(W - 32.0, 400.0), 850.0)
                    },
                );
                for _ in 0..25 {
                    crate::gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
                }
                blocked[k] += (game.ball.pos.x < 980.0 && game.score[0] == 0) as u32;
            }
        }
        assert!(blocked[0] > 24 && blocked[1] < 3, "blocked {blocked:?}");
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
