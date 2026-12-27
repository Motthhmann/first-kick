//! How kicks and tackles look, so that everybody can see how good they were without a
//! number. A shot goes from a faint streak over solid white to fire, a pass from a bobble
//! to a blue ribbon, and a tackle from a puff of dust to a red shock. How good is mostly
//! the player's stats and cards, and a little the charge.
use crate::balls::{UP, band};
use crate::pen::mix;
use crate::stage::{disc, ring};
use crate::ui::fade;
use crate::*;
use std::f32::consts::TAU;

/// From here on a shot burns, a pass leaves a ribbon, and a tackle shakes the ground.
pub(crate) const SUPERB: f32 = 0.7;
/// Below this the ball bobbles over the grass.
const SCUFFED: f32 = 0.3;

const HOT: Color = Color::from_hex(0xff6a1a);
const FLAME: Color = Color::from_hex(0xffc13d);
const MINT: Color = Color::from_hex(0x7dffb8);
const BLUE: Color = Color::from_hex(0x35b4ff);
const RED: Color = Color::from_hex(0xff3b4e);
const EARTH: Color = Color::from_hex(0x4a3018);
const GRASS: Color = Color::from_hex(0xc3d494);

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Shot,
    Pass,
    /// A pass that found somebody.
    Caught,
    Tackle,
    /// The track of whoever slides, by their number.
    Slide(usize),
}

/// Something that just happened and still shows for a moment.
pub(crate) struct Strike {
    kind: Kind,
    pos: Vec2,
    way: Vec2,
    force: f32,
    age: f32,
}

impl Strike {
    fn life(&self) -> f32 {
        match self.kind {
            Kind::Shot => 0.36,
            Kind::Pass => 0.30,
            Kind::Caught => 0.42,
            Kind::Tackle => 0.44,
            Kind::Slide(_) => 0.95,
        }
    }
}

/// How the trail looks. It outlives the kick, so it is kept apart from the ball.
#[derive(Clone, Copy)]
pub(crate) struct Wake {
    pub(crate) near: Color,
    pub(crate) far: Color,
    pub(crate) wide: f32,
    // Seconds it stays.
    life: f32,
    force: f32,
    shot: bool,
    own_look: bool,
}

impl Default for Wake {
    fn default() -> Self {
        Self {
            near: WHITE,
            far: WHITE,
            wide: 0.0,
            life: 0.0,
            force: 0.0,
            shot: false,
            own_look: true,
        }
    }
}

/// 0 to 1: how impressive this player's shot is with this much charge. Cards that make
/// it faster come in as `boost`. A striker reaches fire from the first match, but only
/// with most of a full charge.
pub(crate) fn shot_force(p: &Player, charge: f32, boost: f32) -> f32 {
    let full = passing::shot_speed(p, 1.0) * boost;
    ((full - 690.0) / 310.0).clamp(0.0, 1.0) * (0.62 + 0.38 * charge.clamp(0.0, 1.0))
}

/// The same for a pass. What counts is how well they can pass, not how far this one goes.
/// The ribbon begins at 7 in Pass, which is a playmaker.
pub(crate) fn pass_force(p: &Player, boost: f32) -> f32 {
    ((passing::max_pass_speed(p) * boost - 380.0) / 200.0).clamp(0.0, 1.0)
}

/// And for a tackle. An anchor is there from the start.
pub(crate) fn tackle_force(p: &Player, charge: f32) -> f32 {
    let good = (p.stats.tackle + p.tackle_reach * 0.1 - 2.0) / 6.0;
    good.clamp(0.0, 1.0) * (0.75 + 0.25 * charge.clamp(0.0, 1.0))
}

fn add(game: &mut Game, kind: Kind, pos: Vec2, way: Vec2, force: f32) {
    if game.strikes.len() >= 12 {
        game.strikes.remove(0);
    }
    game.strikes.push(Strike {
        kind,
        pos,
        way,
        force,
        age: 0.0,
    });
}

fn jolt(game: &mut Game, force: f32, most: f32) {
    if force > SUPERB {
        let more = (force - SUPERB) / (1.0 - SUPERB);
        game.shake = game.shake.max(most * (0.5 + 0.5 * more));
    }
}

/// Works out how the ball that was just kicked looks. `planned` is the speed it was
/// struck with, before cards changed it.
pub(crate) fn begin(game: &mut Game, i: usize, planned: f32) {
    let p = &game.players[i];
    let (shot, speed) = (game.ball.is_shot, game.ball.vel.length());
    let boost = speed / planned.max(1.0);
    let force = if shot {
        let charge = (planned / passing::shot_speed(p, 1.0) - 0.62) / 0.38;
        shot_force(p, charge, boost)
    } else {
        pass_force(p, boost)
    };
    game.ball.force = force;
    // What is left of the kick before belongs to that one.
    game.trail.clear();
    let kind = if shot { Kind::Shot } else { Kind::Pass };
    let way = game.ball.vel.normalize_or_zero();
    add(game, kind, game.ball.pos, way, force);
    if shot {
        jolt(game, force, 0.24);
    }
}

/// The ball reached a teammate, or somebody stopped a shot.
pub(crate) fn arrive(game: &mut Game, passed: bool) {
    let (ball, force) = (&game.ball, game.ball.force);
    let pos = ball.pos;
    // In the net it lies still already.
    let out = vec2((pos.x - W * 0.5).signum(), 0.0);
    let way = ball.vel.try_normalize().unwrap_or(out);
    if ball.is_shot && force > 0.45 {
        add(game, Kind::Shot, pos, way, force * 0.9);
        jolt(game, force, 0.18);
    } else if passed && force >= SCUFFED {
        add(game, Kind::Caught, pos, way, force);
    }
}

pub(crate) fn slide(game: &mut Game, i: usize) {
    let p = &game.players[i];
    let (pos, way) = (p.pos, p.slide_dir);
    let force = tackle_force(p, p.slide_power);
    add(game, Kind::Slide(i), pos, way, force);
}

/// Somebody lost the ball to this player, or at least felt them. `share` is how much of
/// it to show.
pub(crate) fn tackle(game: &mut Game, i: usize, victim: usize, share: f32) {
    let (p, hit) = (&game.players[i], game.players[victim].pos);
    let way = (hit - p.pos).normalize_or_zero();
    // Winning the ball always deserves a small star.
    let least = if share > 0.6 { SCUFFED } else { 0.0 };
    let force = (tackle_force(p, p.slide_power) * share).max(least);
    add(game, Kind::Tackle, p.pos.lerp(hit, 0.6), way, force);
    jolt(game, force, 0.22);
}

pub(crate) fn update(game: &mut Game, dt: f32) {
    for strike in &mut game.strikes {
        strike.age += dt;
        if let Kind::Slide(i) = strike.kind {
            let p = &game.players[i];
            if p.slide_timer > 0.0 {
                // The track grows for as long as they slide.
                strike.way = p.pos - strike.pos;
                strike.age = 0.0;
            }
        }
    }
    game.strikes.retain(|s| s.age < s.life());
    for dot in &mut game.trail {
        dot.2 += dt;
    }
    let life = game.wake.life;
    game.trail.retain(|dot| dot.2 < life);
}

/// Something else already says what is special about this ball.
fn spoken_for(ball: &Ball) -> bool {
    ball.glow != Glow::None || ball.comet || ball.meteor || ball.burning || ball.frozen > 0.0
}

/// What is left of the force while the ball slows down.
fn now(ball: &Ball) -> f32 {
    if ball.carrier.is_some() {
        return 0.0;
    }
    let (slow, span) = if ball.is_shot {
        (220.0, 200.0)
    } else {
        (60.0, 60.0)
    };
    ball.force * ((ball.vel.length() - slow) / span).clamp(0.0, 1.0)
}

/// The trail this ball leaves. `warning` is a color that says something else, which is
/// more important.
pub(crate) fn wake(ball: &Ball, warning: Option<Color>) -> Wake {
    let force = now(ball);
    let own_look = spoken_for(ball);
    let life = if own_look {
        gameplay::TRAIL
    } else {
        gameplay::TRAIL * (0.7 + 1.7 * force)
    };
    let faint = Color::new(1.0, 1.0, 1.0, 0.24);
    let (near, far, wide) = if let Some(color) = warning {
        (color, color, 0.78)
    } else if ball.is_shot {
        let solid = fade(WHITE, 0.24 + 0.76 * (force / 0.55).min(1.0));
        let heat = ((force - 0.52) / 0.18).clamp(0.0, 1.0);
        (solid, mix(solid, fade(HOT, 0.95), heat), 0.66 + 0.6 * force)
    } else {
        let good = ((force - 0.18) / 0.15).clamp(0.0, 1.0);
        let great = ((force - 0.52) / 0.18).clamp(0.0, 1.0);
        let color = mix(faint, mix(MINT, BLUE, great), good);
        (color, color, 0.55 + 0.35 * force)
    };
    Wake {
        near,
        far,
        wide,
        life,
        force,
        shot: ball.is_shot,
        own_look,
    }
}

/// How much of a trail dot of this age is left, from 1 to 0.
pub(crate) fn left(wake: &Wake, age: f32) -> f32 {
    1.0 - (age / wake.life.max(0.01)).min(1.0)
}

/// How far a badly hit ball hops off the grass at the moment.
pub(crate) fn hop(ball: &Ball) -> f32 {
    let bad = (1.0 - ball.force / SCUFFED).clamp(0.0, 1.0);
    let rolls = ball.carrier.is_none() && ball.vel.length() > 120.0 && ball.height() <= 0.0;
    if !rolls || ball.kicker.is_none() || spoken_for(ball) {
        return 0.0;
    }
    (ball.age * 24.0).sin().abs() * (3.0 + 8.0 * bad) * bad.min(0.2) * 5.0
}

// Always the same number for the same n, from 0 to 1.
fn chance(n: usize, salt: f32) -> f32 {
    ((n as f32 * 12.989 + salt * 78.233).sin() * 43758.547)
        .fract()
        .abs()
}

// ---- Drawing

/// What lies on the grass: the tracks of slides, and the stars of tackles. Those would
/// hide the ball if they were on top.
pub(crate) fn draw_under(game: &Game) {
    for strike in &game.strikes {
        match strike.kind {
            Kind::Slide(_) => draw_track(strike),
            Kind::Tackle if strike.force >= SCUFFED => draw_star(strike),
            _ => {}
        }
    }
}

// A jagged one, as in a comic.
fn draw_star(strike: &Strike) {
    const POINTS: usize = 9;
    let (force, share) = (strike.force, strike.age / strike.life());
    let color = if force > SUPERB { RED } else { WHITE };
    let size = (36.0 + 56.0 * force) * (1.0 - share * share);
    for (color, size) in [(color, size), (WHITE, size * 0.72)] {
        let corner = |n: usize| {
            let r = if n.is_multiple_of(2) {
                size
            } else {
                size * 0.55
            };
            let r = r * (0.85 + 0.3 * chance(n % (POINTS * 2), 7.0));
            strike.pos + Vec2::from_angle(n as f32 * TAU / (POINTS * 2) as f32) * r
        };
        for n in 0..POINTS * 2 {
            let tone = fade(color, 1.0 - share);
            draw_triangle(strike.pos, corner(n), corner(n + 1), tone);
        }
    }
}

fn draw_track(strike: &Strike) {
    let left = 1.0 - strike.age / strike.life();
    let force = strike.force;
    let (from, to) = (strike.pos, strike.pos + strike.way);
    let way = strike.way.normalize_or_zero();
    let side = way.perp();
    let long = strike.way.length();
    if long < 4.0 {
        return;
    }
    let wide = 6.0 + 17.0 * force;
    if force > SUPERB {
        // The edges still glow.
        let color = fade(RED, 0.65 * left);
        draw_triangle(
            from,
            to + side * (wide + 5.0),
            to - side * (wide + 5.0),
            color,
        );
    }
    let soil = fade(EARTH, (0.35 + 0.5 * force) * left);
    draw_triangle(from, to + side * wide, to - side * wide, soil);
    // Turf that was in the way.
    let clods = (long / 26.0 * (0.6 + 2.0 * force)) as usize;
    let flown = (strike.age * 3.0 + 0.35).min(1.0);
    for n in 0..clods {
        let along = (n as f32 + 0.5) / clods as f32;
        let away = if n % 2 == 0 { 1.0 } else { -1.0 };
        let far = wide * along + (8.0 + 34.0 * force * chance(n, 1.0)) * flown;
        let up = (flown * std::f32::consts::PI).sin() * 12.0 * force;
        let at = from + strike.way * along + side * away * far - vec2(0.0, up);
        let color = if n % 3 == 0 { GRASS } else { EARTH };
        disc(
            at.x,
            at.y,
            2.0 + 3.4 * chance(n, 2.0) * (0.5 + force),
            fade(color, left),
        );
    }
}

/// Everything that belongs to the trail besides the trail itself.
pub(crate) fn draw_wake(game: &Game, dots: &[(Vec2, f32, f32)]) {
    let wake = &game.wake;
    if wake.own_look {
        return;
    }
    let (force, time) = (wake.force, get_time() as f32);
    let at = |dot: &(Vec2, f32, f32)| dot.0 - vec2(0.0, dot.1 * UP);
    match (wake.shot, force > SUPERB) {
        (true, true) => {
            band(
                dots,
                wake,
                1.9 + 0.7 * force,
                fade(HOT, 0.75),
                fade(RED, 0.5),
            );
            band(dots, wake, 1.2, FLAME, fade(HOT, 0.8));
            // Embers that stay behind and drift up.
            for (n, dot) in dots.iter().enumerate().step_by(2) {
                let left = left(wake, dot.2);
                let key = (dot.0.x + dot.0.y) as usize;
                let off = vec2(chance(key, 3.0) - 0.5, chance(key, 4.0) - 0.5) * 44.0;
                let spot = at(dot) + off * (1.0 - left) - vec2(0.0, (1.0 - left) * 16.0);
                let color = if n % 4 == 0 { FLAME } else { HOT };
                disc(spot.x, spot.y, 1.0 + 5.5 * left, fade(color, 0.9 * left));
            }
        }
        (true, false) if force > 0.4 => {
            band(dots, wake, 1.7, fade(WHITE, 0.35), fade(WHITE, 0.1));
        }
        (false, true) => {
            band(dots, wake, 2.1, fade(BLUE, 0.45), fade(BLUE, 0.2));
            // Two threads that wind round each other.
            let way = match (dots.first(), dots.last()) {
                (Some(a), Some(b)) => (at(b) - at(a)).normalize_or_zero(),
                _ => return,
            };
            for (turn, color) in [(0.0, WHITE), (0.5, Color::from_hex(0xa8f0ff))] {
                let thread = |dot: &(Vec2, f32, f32)| {
                    let spot = at(dot);
                    let wave = (spot.dot(way) * 0.085 + turn * TAU).sin();
                    spot + way.perp() * wave * (8.0 + 6.0 * force) * left(wake, dot.2).sqrt()
                };
                for pair in dots.windows(2) {
                    let (a, b) = (thread(&pair[0]), thread(&pair[1]));
                    let left = left(wake, pair[1].2);
                    draw_line(a.x, a.y, b.x, b.y, 1.0 + 2.6 * left, fade(color, left));
                }
            }
            for (n, dot) in dots.iter().enumerate().step_by(5) {
                let left = left(wake, dot.2);
                let twinkle = (time * 16.0 + n as f32).sin().abs();
                let r = (2.0 + 5.0 * twinkle) * left;
                let spot = at(dot) + way.perp() * (chance(dot.0.x as usize, 5.0) - 0.5) * 40.0;
                for ray in [vec2(r, 0.0), vec2(0.0, r)] {
                    let (a, b) = (spot - ray, spot + ray);
                    draw_line(a.x, a.y, b.x, b.y, 1.6, fade(WHITE, left));
                }
            }
        }
        (false, false) if force > SCUFFED => {
            band(
                dots,
                wake,
                1.5,
                fade(wake.near, 0.35),
                fade(wake.near, 0.15),
            );
        }
        _ => {
            // Bits of grass where the ball touched down.
            for dot in dots.iter().step_by(4) {
                let left = left(wake, dot.2);
                disc(dot.0.x, dot.0.y + 5.0, 3.6 * left, fade(GRASS, 0.6 * left));
            }
        }
    }
}

/// Everything round the ball and the players that shows the force of it.
pub(crate) fn draw(game: &Game) {
    let time = get_time() as f32;
    if game.phase == Phase::Playing {
        for p in game.players.iter().filter(|p| p.slide_timer > 0.0) {
            draw_shock(p, time);
        }
        draw_ball(&game.ball, time);
    }
    for strike in &game.strikes {
        draw_strike(strike);
    }
}

fn draw_ball(ball: &Ball, time: f32) {
    let force = now(ball);
    if force <= 0.0 || spoken_for(ball) {
        return;
    }
    let at = ball.pos - vec2(0.0, ball.height() * UP);
    let way = ball.vel.normalize_or_zero();
    let side = way.perp();
    if !ball.is_shot {
        if force > SUPERB {
            let beat = 1.0 + 0.12 * (time * 20.0).sin();
            disc(at.x, at.y, BALL_R * 1.75 * beat, fade(BLUE, 0.55));
            ring(at.x, at.y, BALL_R * 1.6 * beat, 2.5, WHITE);
        }
        return;
    }
    // Air rushing past, further out and longer the harder it was hit.
    let lines = (force * 14.0) as usize;
    for n in 0..lines {
        let seat = (n as f32 + 0.5) / lines as f32 * 2.0 - 1.0;
        let run = (time * 5.0 + n as f32 * 0.37).fract();
        let long = 40.0 + 110.0 * force;
        let from = at + side * seat * (18.0 + 26.0 * force) - way * (4.0 + run * 60.0);
        let to = from - way * long * (1.0 - 0.5 * run);
        let color = fade(WHITE, 0.75 * (1.0 - run));
        draw_line(from.x, from.y, to.x, to.y, 1.5 + 1.5 * force, color);
    }
    if force > SUPERB {
        draw_flames(at, way, force, time);
    } else if force > 0.4 {
        disc(at.x, at.y, BALL_R * 1.5, fade(WHITE, 0.35 + force * 0.6));
    }
}

// White in front, with fire that licks back from it.
fn draw_flames(at: Vec2, way: Vec2, force: f32, time: f32) {
    let more = (force - SUPERB) / (1.0 - SUPERB);
    let size = 1.35 + 0.6 * more;
    let side = way.perp();
    for (color, wide, long) in [
        (RED, 1.5, 78.0),
        (HOT, 1.3, 64.0),
        (FLAME, 1.0, 46.0),
        (WHITE, 0.72, 28.0),
    ] {
        for n in 0..5 {
            let seat = (n as f32 - 2.0) / 2.0;
            let lick = 0.82 + 0.28 * (time * 34.0 + n as f32 * 2.1 + long).sin();
            let root = at + side * seat * BALL_R * wide * size * 0.72;
            let half = side * BALL_R * 0.42 * wide * size;
            let tip = root
                - way * long * size * lick * (1.0 - 0.45 * seat.abs())
                - side * seat * BALL_R * 0.4;
            draw_triangle(root + half, root - half, tip, fade(color, 0.85));
        }
        disc(at.x, at.y, BALL_R * wide * size, fade(color, 0.85));
    }
}

// What a sliding player pushes ahead of them.
fn draw_shock(p: &Player, time: f32) {
    let force = tackle_force(p, p.slide_power);
    let way = p.slide_dir;
    let side = way.perp();
    let color = mix(WHITE, RED, ((force - 0.35) / 0.35).clamp(0.0, 1.0));
    let waves = 1 + (force * 3.0) as usize;
    for n in 0..waves {
        let out = n as f32 * 9.0 + 3.0 * (time * 30.0 + n as f32).sin();
        let tip = p.pos + way * (PLAYER_R + 24.0 + 26.0 * force - out);
        let wing = PLAYER_R + 12.0 + 26.0 * force - out * 0.3;
        for s in [-1.0, 1.0] {
            let end = p.pos + side * s * wing - way * (4.0 + 20.0 * force + out);
            let mid = tip.lerp(end, 0.5) + (way + side * s).normalize_or_zero() * 7.0;
            let tone = fade(color, 0.95 - 0.22 * n as f32);
            let thick = 2.5 + 6.5 * force - 1.4 * n as f32;
            draw_line(tip.x, tip.y, mid.x, mid.y, thick, tone);
            draw_line(mid.x, mid.y, end.x, end.y, thick * 0.7, tone);
        }
    }
    for n in 0..(force * 9.0) as usize {
        let seat = chance(n, 6.0) * 2.0 - 1.0;
        let run = (time * 5.0 + n as f32 * 0.37).fract();
        let from = p.pos + side * seat * (PLAYER_R + 8.0) - way * (PLAYER_R + run * 40.0);
        let to = from - way * (24.0 + 50.0 * force);
        draw_line(
            from.x,
            from.y,
            to.x,
            to.y,
            2.0,
            fade(WHITE, 0.7 * (1.0 - run)),
        );
    }
}

fn draw_strike(strike: &Strike) {
    let share = strike.age / strike.life();
    let left = 1.0 - share;
    let (pos, way, force) = (strike.pos, strike.way, strike.force);
    let great = force > SUPERB;
    let (color, reach) = match strike.kind {
        Kind::Slide(_) => return,
        Kind::Shot => (if great { FLAME } else { WHITE }, 96.0),
        Kind::Pass => (if great { BLUE } else { MINT }, 44.0),
        Kind::Caught => (if great { BLUE } else { MINT }, 58.0),
        Kind::Tackle => (if great { RED } else { WHITE }, 88.0),
    };
    if force < SCUFFED {
        // A tuft of grass, and that was it.
        for n in 0..6 {
            let turn = (n as f32 - 2.5) * 0.6;
            let at = pos + Vec2::from_angle(turn).rotate(-way) * (8.0 + 22.0 * share);
            disc(at.x, at.y, 4.2 * left + 0.6, fade(GRASS, 0.85 * left));
        }
        return;
    }
    // One wave, and a second one behind it when it was really good.
    for late in 0..1 + great as usize {
        let share = (share * 1.25 - late as f32 * 0.25).clamp(0.0, 1.0);
        ring(
            pos.x,
            pos.y,
            13.0 + reach * force * share.sqrt(),
            1.0 + 8.0 * force * (1.0 - share),
            fade(color, 0.95 * (1.0 - share)),
        );
    }
    if !matches!(strike.kind, Kind::Shot | Kind::Tackle) {
        return;
    }
    if great && strike.kind == Kind::Shot {
        // For a moment there is nothing but white.
        let flash = (1.0 - share * 2.4).max(0.0);
        disc(pos.x, pos.y, 26.0 + 44.0 * force, fade(WHITE, 0.95 * flash));
    }
    let rays = 6 + (force * 12.0) as usize;
    // Backwards from a kick, all round from a tackle.
    let spread = if strike.kind == Kind::Shot { 2.8 } else { TAU };
    for n in 0..rays {
        let turn = (n as f32 / (rays - 1) as f32 - 0.5) * spread;
        let ray = Vec2::from_angle(turn).rotate(-way);
        let long = 0.6 + 0.8 * chance(n, 8.0);
        let from = pos + ray * (16.0 + 70.0 * force * share * long);
        let to = from + ray * 44.0 * force * left * long;
        let thick = 4.5 * left + 0.5;
        draw_line(from.x, from.y, to.x, to.y, thick, fade(color, left));
    }
}

/// The ball at the feet of somebody who is winding up a shot. It says the same as the
/// shot will, only quieter.
pub(crate) fn draw_charge(at: Vec2, p: &Player, charge: f32) {
    let force = shot_force(p, charge, 1.0) * charge;
    let heat = ((force - 0.4) / 0.3).clamp(0.0, 1.0);
    let color = mix(mix(WHITE, FLAME, heat), HOT, ((force - 0.7) / 0.3).max(0.0));
    if force > 0.5 {
        disc(
            at.x,
            at.y,
            BALL_R * (1.2 + force),
            fade(color, 0.25 * force),
        );
    }
    gather(at, BALL_R + 5.0, force, color);
}

/// The same for somebody who is about to slide.
pub(crate) fn draw_brace(p: &Player, charge: f32) {
    let force = tackle_force(p, charge) * charge;
    let color = mix(WHITE, RED, ((force - 0.25) / 0.35).clamp(0.0, 1.0));
    gather(p.pos, PLAYER_R + 9.0, force, color);
}

// A ring with lines that are drawn in from all sides.
fn gather(at: Vec2, radius: f32, force: f32, color: Color) {
    if force < 0.08 {
        return;
    }
    let time = get_time() as f32;
    let beat = 1.0 + 0.10 * (time * 26.0).sin();
    let tone = fade(color, 0.4 + 0.6 * force);
    ring(at.x, at.y, radius * beat, 1.5 + 3.5 * force, tone);
    let count = 5 + (force * 13.0) as usize;
    for n in 0..count {
        let run = (time * (1.6 + 2.0 * force) + n as f32 * 0.618).fract();
        let ray = Vec2::from_angle(n as f32 * 2.4);
        let from = at + ray * (radius + 3.0 + 40.0 * (1.0 - run));
        let to = from + ray * (6.0 + 14.0 * force);
        draw_line(from.x, from.y, to.x, to.y, 2.0 + force, fade(color, run));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_looks_as_good_as_the_player_and_the_charge_only_adds_to_it() {
        let mut p = Game::new().players.swap_remove(0);
        (p.shot_power, p.pass_speed, p.tackle_reach) = (0.0, 0.0, 0.0);
        let mut with = |stat: f32| {
            (p.stats.shot, p.stats.physique) = (stat, stat);
            (p.stats.pass, p.stats.tackle) = (stat, stat);
            let full = [shot_force(&p, 1.0, 1.0), pass_force(&p, 1.0)];
            (shot_force(&p, 0.0, 1.0), full, tackle_force(&p, 1.0))
        };
        let (weak, fair, strong) = (with(2.0), with(5.0), with(10.0));
        for (weak, fair, strong) in [
            (weak.1[0], fair.1[0], strong.1[0]),
            (weak.1[1], fair.1[1], strong.1[1]),
            (weak.2, fair.2, strong.2),
        ] {
            assert!(weak < SCUFFED && strong > SUPERB);
            assert!((SCUFFED..SUPERB).contains(&fair), "{fair}");
        }
        // Somebody strong who barely charged it still beats somebody average who did.
        assert!(strong.0 > fair.1[0] && strong.0 < strong.1[0]);
    }

    #[test]
    fn every_specialist_has_their_look_from_the_first_match() {
        let as_a = |role: PlayerRole| squad::recruit("Test", role, 0, Side::Home);
        assert!(shot_force(&as_a(PlayerRole::Striker), 1.0, 1.0) > SUPERB);
        assert!(pass_force(&as_a(PlayerRole::Playmaker), 1.0) > SUPERB);
        assert!(tackle_force(&as_a(PlayerRole::Anchor), 0.5) > SUPERB);
        assert!(pass_force(&as_a(PlayerRole::Striker), 1.0) < SUPERB);
        assert!(tackle_force(&as_a(PlayerRole::Poacher), 1.0) < SCUFFED);
    }

    #[test]
    fn a_ribbon_outlives_the_pass_and_then_goes_away() {
        let mut game = Game::new();
        game.kick_off();
        game.players[0].stats.pass = 10.0;
        game.set_possession(0);
        let mut pass = Kick::shot(vec2(900.0, 400.0), 480.0);
        pass.shot = false;
        game.kick(0, pass);
        assert!(game.ball.force > SUPERB && !game.strikes.is_empty());
        for n in 0..10 {
            game.trail
                .push((vec2(600.0 + 10.0 * n as f32, 400.0), 0.0, 0.0));
        }
        game.wake = wake(&game.ball, None);
        game.set_possession(1);
        update(&mut game, 0.1);
        assert!(!game.trail.is_empty());
        update(&mut game, 1.0);
        assert!(game.trail.is_empty() && game.strikes.is_empty());
    }
}
