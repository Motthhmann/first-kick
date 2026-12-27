//! What abilities look like on the pitch: walls, doubles made of light, claws, prisms,
//! glowing balls, and the timer of the one on the F key.
use crate::dragons::Sight;
use crate::pen::{Pen, mix, placed};
use crate::powers::{Power, WALL_HALF};
use crate::stage::{disc, ring};
use crate::ui::{ACCENT, BASE, INK, TEXT, draw_centered, fade};
use crate::*;
use std::f32::consts::{PI, TAU};

const CLOTH: Color = Color::from_hex(0xcdb380);
const STEEL: Color = Color::from_hex(0x9fb0ba);
pub(crate) const PURPLE: Color = Color::from_hex(0x9a4dff);
const SUN: Color = Color::from_hex(0xfff2b0);
pub(crate) const RAINBOW: [u32; 6] = [0xff5a5a, 0xffb84a, 0xfff07a, 0x7dffa0, 0x6ad5ff, 0xb48cff];

/// Below the players.
pub(crate) fn draw_under(game: &Game) {
    for seen in &game.seen {
        let share = (seen.age / seen.life).clamp(0.0, 1.0);
        if let Sight::Shock(range) = seen.sight {
            let grown = range * (1.0 - (1.0 - share).powi(3));
            let left = 1.0 - share;
            ring(
                seen.pos.x,
                seen.pos.y,
                grown,
                10.0 * left + 1.0,
                fade(WHITE, left * 0.8),
            );
            // The grass cracks.
            for n in 0..9 {
                let way = Vec2::from_angle(n as f32 * TAU / 9.0 + seen.pos.x);
                let (a, b) = (seen.pos + way * 26.0, seen.pos + way * grown * 0.72);
                let bent = a.lerp(b, 0.5) + way.perp() * 7.0;
                let color = fade(Color::from_hex(0x2a2019), left * 0.7);
                draw_line(a.x, a.y, bent.x, bent.y, 4.0 * left + 0.5, color);
                draw_line(bent.x, bent.y, b.x, b.y, 2.5 * left + 0.5, color);
            }
        }
    }
    for wall in &game.walls {
        draw_wall(wall);
    }
    for p in &game.players {
        if p.using(Power::Shutter) {
            draw_shutter(p);
        }
        if p.on_fire() {
            draw_scorch(p);
        }
    }
    draw_lights(game);
}

fn draw_wall(wall: &powers::Wall) {
    // Comes up out of the ground, and sinks back into it.
    let up = (wall.life * 4.0).min(1.0);
    let bags = 5;
    for row in 0..2 {
        for n in 0..bags - row {
            let share = (n as f32 + 0.5 + row as f32 * 0.5) / bags as f32 * 2.0 - 1.0;
            let at = wall.pos + wall.along * share * WALL_HALF - vec2(0.0, 9.0 * row as f32 * up);
            let turn = wall.along.to_angle();
            placed(at, turn, vec2(up, up), || {
                draw_ellipse(1.0, 4.0, 15.0, 10.0, 0.0, fade(BLACK, 0.25));
                draw_ellipse(0.0, 0.0, 14.5, 9.5, 0.0, Color::from_hex(0x5f4f30));
                let cloth = mix(CLOTH, WHITE, 0.12 * row as f32);
                draw_ellipse(0.0, -0.8, 13.0, 8.0, 0.0, cloth);
                draw_line(-7.0, -2.0, 7.0, -2.0, 1.4, fade(WHITE, 0.35));
                draw_line(10.0, -4.0, 10.0, 3.0, 1.6, Color::from_hex(0x7d693f));
            });
        }
    }
}

// Slats that roll down in front of the goal.
fn draw_shutter(p: &Player) {
    let goal = ai::own_goal(p.side);
    let total = Power::Shutter.lasts();
    let down = ((total - p.power_left) * 6.0)
        .min(p.power_left * 6.0)
        .clamp(0.0, 1.0);
    let half = ai::GOAL_HALF + 8.0;
    let x = goal.x + p.side.sign() * 5.0;
    let count = 11;
    for n in 0..count {
        let share = n as f32 / count as f32;
        if share > down {
            break;
        }
        let y = goal.y - half + share * half * 2.0;
        let tall = half * 2.0 / count as f32;
        draw_rectangle(x - 7.0, y, 14.0, tall - 1.5, STEEL);
        draw_rectangle(x - 7.0, y, 14.0, tall * 0.32, mix(STEEL, WHITE, 0.45));
        draw_rectangle(x - 7.0, y + tall - 3.0, 14.0, 1.5, mix(STEEL, BLACK, 0.45));
    }
}

fn draw_scorch(p: &Player) {
    let time = get_time() as f32;
    for n in 0..5 {
        let phase = (time * 1.9 + n as f32 * 0.2).fract();
        let back = -p.vel.normalize_or_zero() * phase * 26.0;
        let sway = (n as f32 * 2.4 + time * 7.0).sin() * 6.0;
        let at = p.pos + vec2(sway, PLAYER_R * 1.1) + back;
        let color = mix(Color::from_hex(0xffd23f), Color::from_hex(0xf2541b), phase);
        disc(
            at.x,
            at.y - phase * 8.0,
            5.0 * (1.0 - phase),
            fade(color, 0.85),
        );
    }
}

// Clear shapes with a bright edge, so nobody takes them for a player.
fn draw_lights(game: &Game) {
    let time = get_time() as f32;
    for light in &game.lights {
        let born = (light.age * 5.0).min(1.0);
        let seen = (light.life * 2.5).min(1.0) * born;
        let hover = (time * 3.0 + light.age).sin() * 2.0;
        let at = light.pos - vec2(0.0, 3.0 + hover);
        let r = PLAYER_R * (1.35 - 0.35 * born);
        draw_ellipse(
            light.pos.x,
            light.pos.y + 15.0,
            15.0,
            5.0,
            0.0,
            fade(SUN, 0.28 * seen),
        );
        for n in 0..4 {
            let share = n as f32 / 4.0;
            let from = at - light.vel * 0.07 * share;
            disc(
                from.x,
                from.y,
                r * (1.0 - share * 0.35),
                fade(SUN, 0.16 * seen),
            );
        }
        disc(at.x, at.y, r, fade(WHITE, 0.55 * seen));
        ring(at.x, at.y, r, 2.6, fade(SUN, seen));
        // Small wings and a pair of eyes.
        for s in [-1.0, 1.0] {
            let flap = (time * 9.0 + s).sin() * 4.0;
            draw_triangle(
                at + vec2(s * r * 0.85, -2.0),
                at + vec2(s * r * 1.75, -11.0 + flap),
                at + vec2(s * r * 1.15, 8.0),
                fade(SUN, 0.75 * seen),
            );
            disc(
                at.x + s * 5.5,
                at.y - 3.0,
                2.3,
                fade(Color::from_hex(0x7a5b12), seen),
            );
        }
    }
}

/// Above the players.
pub(crate) fn draw_over(game: &Game) {
    for seen in &game.seen {
        let share = (seen.age / seen.life).clamp(0.0, 1.0);
        match seen.sight {
            Sight::Prism => draw_prism(seen.pos, seen.turn, share),
            Sight::Rope(owner) => {
                let from = game.players[owner].pos;
                draw_rope(from, seen.pos, share);
            }
            Sight::Claw(target, hand) => {
                let at = game.players[target].pos;
                draw_claw(at, hand, seen.age, seen.life);
            }
            Sight::Shock(_) => {}
        }
    }
    for p in &game.players {
        if p.power_left > 0.0 {
            draw_aura(p);
        }
    }
}

// A lit piece of glass where the shot changes its mind.
fn draw_prism(at: Vec2, turn: f32, share: f32) {
    let left = 1.0 - share;
    let size = 24.0 * (1.0 + 0.5 * (1.0 - (share * 6.0).min(1.0)));
    for (n, color) in RAINBOW.into_iter().enumerate() {
        let way = Vec2::from_angle(turn + (n as f32 - 2.5) * 0.13);
        let far = at + way * (40.0 + 130.0 * (share * 3.0).min(1.0));
        draw_line(
            at.x,
            at.y,
            far.x,
            far.y,
            4.0 * left,
            fade(Color::from_hex(color), left),
        );
    }
    let corner = |k: usize| at + Vec2::from_angle(k as f32 * TAU / 3.0 - PI * 0.5) * size;
    let points = [corner(0), corner(1), corner(2)];
    draw_triangle(
        points[0],
        points[1],
        points[2],
        fade(Color::from_hex(0xcdf0ff), 0.55 * left),
    );
    for k in 0..3 {
        let (a, b) = (points[k], points[(k + 1) % 3]);
        draw_line(a.x, a.y, b.x, b.y, 3.0, fade(WHITE, left));
    }
}

fn draw_rope(from: Vec2, to: Vec2, share: f32) {
    let left = 1.0 - share;
    let way = to - from;
    let across = way.normalize_or_zero().perp();
    let mut last = from;
    for n in 1..=16 {
        let s = n as f32 / 16.0;
        let wave = (s * 9.0 + share * 20.0).sin() * 9.0 * (1.0 - s) * left;
        let next = from + way * s + across * wave;
        draw_line(
            last.x,
            last.y,
            next.x,
            next.y,
            6.0,
            fade(Color::from_hex(0x5a3d1c), left),
        );
        draw_line(
            last.x,
            last.y,
            next.x,
            next.y,
            3.0,
            fade(Color::from_hex(0xd9a55c), left),
        );
        last = next;
    }
    ring(to.x, to.y, 17.0, 4.5, fade(Color::from_hex(0xd9a55c), left));
}

// Three talons that close round somebody and let go at the end.
fn draw_claw(at: Vec2, hand: f32, age: f32, life: f32) {
    let shut = (age * 9.0).min(1.0) * ((life - age) * 7.0).clamp(0.0, 1.0);
    let float = (age * 6.0).sin() * 2.0;
    placed(at + vec2(0.0, float), 0.0, Vec2::splat(PLAYER_R), || {
        let from = 2.5 - 1.05 * shut;
        let seen = (age * 10.0).min(1.0) * ((life - age) * 5.0).clamp(0.0, 1.0);
        let skin = fade(Color::from_hex(0x2b1640), seen);
        let edge = fade(PURPLE, seen);
        disc(hand * from, -0.1, 0.92, edge);
        disc(hand * from, -0.1, 0.80, skin);
        for n in 0..4 {
            let turn = (n as f32 - 1.5) * 0.62;
            let root = vec2(hand * (from - 0.35), turn * 0.62);
            let knee = vec2(hand * (from - 1.05), turn * (1.25 - 0.15 * shut));
            let tip = vec2(
                hand * (from - 1.55 - 0.35 * shut),
                turn * (1.05 - 0.55 * shut),
            );
            for (wide, color) in [(0.42, edge), (0.28, skin)] {
                draw_line(root.x, root.y, knee.x, knee.y, wide, color);
            }
            let side = (tip - knee).normalize_or_zero().perp() * 0.17;
            draw_triangle(
                knee + side,
                knee - side,
                tip,
                fade(Color::from_hex(0xf3e7c8), seen),
            );
        }
    });
}

// Who is using something right now, and how much of it is left.
fn draw_aura(p: &Player) {
    let Some(power) = p.power else {
        return;
    };
    let time = get_time() as f32;
    let color = power.color();
    let share = (p.power_left / power.lasts().max(0.1)).clamp(0.0, 1.0);
    let r = PLAYER_R * 1.75;
    for n in 0..8 {
        let turn = time * 2.4 + n as f32 * TAU / 8.0;
        let way = Vec2::from_angle(turn);
        let (a, b) = (p.pos + way * r, p.pos + way * (r + 7.0 + 4.0 * share));
        draw_line(a.x, a.y, b.x, b.y, 3.0, fade(color, 0.35 + 0.6 * share));
    }
    if power == Power::Overcharge || p.has(Ability::DragonOfDarkness) {
        for n in 0..6 {
            let phase = (time * 1.6 + n as f32 / 6.0).fract();
            let x = (n as f32 * 1.9).sin() * PLAYER_R;
            let at = p.pos + vec2(x, 10.0 - phase * 44.0);
            disc(at.x, at.y, 6.0 * (1.0 - phase), fade(PURPLE, 0.6));
        }
    }
}

/// What the ball leaves behind it, if something is up with it.
pub(crate) fn glow_colors(glow: Glow) -> Option<[Color; 2]> {
    let pair = |a: u32, b: u32| Some([Color::from_hex(a), Color::from_hex(b)]);
    match glow {
        Glow::None => None,
        Glow::Light => pair(0xfffbe0, 0xffd873),
        Glow::Dark => pair(0xc58bff, 0x35104f),
        Glow::Prism => pair(0xffffff, 0x8fd8ff),
        Glow::Charged => pair(0xe9c8ff, 0x7a3cff),
        Glow::Ember => pair(0xffe27a, 0xe8501c),
    }
}

/// The trail and the shine of such a ball, under the ball itself.
pub(crate) fn draw_glow(game: &Game) {
    let ball = &game.ball;
    let Some([near, far]) = glow_colors(ball.glow) else {
        return;
    };
    let time = get_time() as f32;
    let heavy = if ball.cannon { 1.55 } else { 1.0 };
    let count = game.trail.len();
    for (n, (at, _, age)) in game.trail.iter().enumerate() {
        let fresh = 1.0 - (age / gameplay::TRAIL).clamp(0.0, 1.0);
        let color = if ball.glow == Glow::Prism {
            Color::from_hex(RAINBOW[(count - n) / 2 % 6])
        } else {
            mix(far, near, fresh)
        };
        let lick = (time * 21.0 + n as f32 * 1.7).sin() * 3.5 * heavy;
        let r = BALL_R * heavy * (0.35 + 0.85 * fresh);
        disc(at.x + lick * 0.3, at.y + lick, r, fade(color, 0.55 * fresh));
    }
    let way = ball.vel.normalize_or_zero();
    let speed = ball.vel.length();
    if speed > 260.0 && matches!(ball.glow, Glow::Dark | Glow::Charged | Glow::Ember) {
        // Flames that lick backwards round the front of it.
        for n in 0..7 {
            let side = (n as f32 - 3.0) / 3.0;
            let root = ball.pos + way.perp() * side * BALL_R * heavy - way * side.abs() * 5.0;
            let long =
                (30.0 - 15.0 * side.abs()) * heavy * (0.8 + 0.3 * (time * 31.0 + n as f32).sin());
            let half = way.perp() * 5.0 * heavy;
            let color = mix(near, far, side.abs());
            draw_triangle(
                root + half,
                root - half,
                root - way * long,
                fade(color, 0.8),
            );
        }
    }
    let beat = 1.0 + 0.12 * (time * 18.0).sin();
    disc(
        ball.pos.x,
        ball.pos.y,
        BALL_R * 1.55 * heavy * beat,
        fade(far, 0.35),
    );
    ring(
        ball.pos.x,
        ball.pos.y,
        BALL_R * 1.45 * heavy,
        2.0,
        fade(near, 0.8),
    );
}

/// The key next to a player: how far their ability has recovered. Yours is larger and
/// counts the seconds.
pub(crate) fn draw_power(p: &Player, at: Vec2, radius: f32, yours: bool) {
    let Some(power) = p.power else {
        return;
    };
    let ready = p.power_wait <= 0.0;
    if !yours && ready && p.power_ready <= 0.0 {
        return;
    }
    let r = if yours { 11.0 } else { 7.0 };
    let pop = 1.0 + 0.9 * (p.power_ready - 1.2).max(0.0);
    let r = r * pop;
    let at = at + vec2(radius + 15.0, -radius - 13.0);
    disc(at.x, at.y, r + 3.0, fade(BASE, 0.85));
    if ready {
        disc(at.x, at.y, r, ACCENT);
        draw_centered("F", at.x, at.y + r * 0.58, r * 1.7, INK);
        return;
    }
    // Fills up like a clock.
    let share = p.recharged();
    let steps = 30;
    let edge = |n: usize| {
        let turn = (n as f32 / steps as f32 - 0.25) * TAU;
        at + Vec2::from_angle(turn) * r
    };
    disc(at.x, at.y, r, Color::from_hex(0x303935));
    let color = if p.power_left > 0.0 {
        power.color()
    } else {
        Color::from_hex(0xa8924a)
    };
    for n in 0..(steps as f32 * share) as usize {
        draw_triangle(at, edge(n), edge(n + 1), color);
    }
    if yours {
        let text = format!("{:.0}", p.power_wait.ceil());
        draw_centered(&text, at.x + 1.0, at.y + 6.5, 16.0, fade(BLACK, 0.7));
        draw_centered(&text, at.x, at.y + 5.5, 16.0, TEXT);
    }
}

/// Small sparks at the feet of whoever a rule makes better right now.
pub(crate) fn draw_lift(p: &Player, at: Vec2, radius: f32) {
    let lifted = p.ledger.lifts.min(4);
    if lifted == 0 {
        return;
    }
    let time = get_time() as f32;
    Pen::on(at, radius, true, |pen| {
        for n in 0..lifted {
            let phase = (time * 0.9 + n as f32 * 0.29).fract();
            let side = if n % 2 == 0 { -1.0 } else { 1.0 };
            let x = side * (1.12 + 0.12 * n as f32);
            let y = 0.9 - phase * 1.5;
            let color = fade(ACCENT, 0.9 * (1.0 - phase));
            pen.flat(
                &[(x, y - 0.2), (x + 0.15, y), (x, y + 0.02), (x - 0.15, y)],
                color,
            );
        }
    });
}
