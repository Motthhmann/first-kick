//! How the grounds look: the pitch, what is around it, and whatever makes the place
//! dangerous. What those things do is in `grounds.rs`.
use crate::grounds::{self, Ground, TRACK, TRAIN_LENGTH, TRAIN_WARNING, VENT_SMOKE, VENT_WARNING};
use crate::pen::mix;
use crate::render::{draw_goals, draw_markings};
use crate::stage::{chance, disc, hoop, oval, plate, quad, ring};
use crate::ui::fade;
use crate::worlds::Kind;
use crate::*;
use std::f32::consts::{PI, TAU};

const LEFT: f32 = 32.0;
const RIGHT: f32 = W - 32.0;
const TOP: f32 = 34.0;
const BOTTOM: f32 = H - 34.0;
// How far the scenery goes on beside the pitch, for windows of another shape.
const BEYOND: f32 = 300.0;

const fn hex(color: u32) -> Color {
    Color::from_hex(color)
}

// Somewhere on the pitch, always the same for `n`.
fn somewhere(n: usize, k: f32) -> Vec2 {
    vec2(
        LEFT + 20.0 + chance(n, k) * (RIGHT - LEFT - 40.0),
        TOP + 20.0 + chance(n, k + 0.37) * (BOTTOM - TOP - 40.0),
    )
}

// Points in the frame round the pitch, `across` pixels from the lines.
fn round_the_pitch(step: f32, across: f32, mut draw: impl FnMut(usize, Vec2)) {
    let mut n = 0;
    let mut x = LEFT - across;
    while x < RIGHT + across {
        draw(n, vec2(x, TOP - across));
        draw(n + 1, vec2(x + step * 0.5, BOTTOM + across));
        n += 2;
        x += step;
    }
    let mut y = TOP;
    while y < BOTTOM {
        draw(n, vec2(LEFT - across, y));
        draw(n + 1, vec2(RIGHT + across, y + step * 0.5));
        n += 2;
        y += step;
    }
}

/// Everything under the players. `wide` goes on past the edges of the picture.
pub(crate) fn draw_under(ground: &Ground, wide: bool) {
    let world = ground.world();
    let out = if wide { BEYOND } else { 0.0 };
    let around = hex(world.around);
    draw_rectangle(-out, -out, W + out * 2.0, H + out * 2.0, around);
    outside(ground, world.kind, wide);
    let (width, height) = (RIGHT - LEFT, BOTTOM - TOP);
    let [a, b] = world.pitch.map(hex);
    draw_rectangle(LEFT, TOP, width, height, a);
    for n in (0..10).step_by(2) {
        let x = LEFT + width * n as f32 / 10.0;
        draw_rectangle(x, TOP, width / 10.0, height, b);
    }
    floor(ground, world.kind, a);
    draw_markings(fade(hex(world.line), 0.62));
    dangers(ground, world.kind);
    draw_goals();
}

// ---- Around the pitch

fn outside(ground: &Ground, kind: Kind, wide: bool) {
    let out = if wide { BEYOND } else { 0.0 };
    let time = ground.time + get_time() as f32 * 0.3;
    match kind {
        Kind::Park => {}
        Kind::Alley => bricks(out),
        Kind::Allotments => {
            let greens = [hex(0x24401f), hex(0x2f5328), hex(0x3a6530)];
            for (across, step) in [(30.0, 30.0), (12.0, 22.0)] {
                round_the_pitch(step, across, |n, at| {
                    let r = 15.0 + 7.0 * chance(n, across);
                    disc(at.x, at.y, r, greens[n % 3]);
                    disc(at.x - 3.0, at.y - 4.0, r * 0.55, greens[(n + 1) % 3]);
                });
            }
            round_the_pitch(118.0, 14.0, |n, at| {
                let petal = [hex(0xf2c14e), hex(0xe8747c), hex(0xf5efe0)][n % 3];
                for turn in 0..5 {
                    let p = at + Vec2::from_angle(turn as f32 * TAU / 5.0) * 4.5;
                    disc(p.x, p.y, 3.2, petal);
                }
                disc(at.x, at.y, 2.6, hex(0x7a4a22));
            });
        }
        Kind::Sands => {
            // Boards of the pier behind both goals.
            let wood = [hex(0x8a6a48), hex(0x94744f), hex(0x7f603f)];
            for side in [-1.0_f32, 1.0] {
                let edge = if side < 0.0 { LEFT } else { RIGHT };
                for n in 0..(3 + out as usize / 14) {
                    let x = edge + side * (n as f32 * 14.0 + 7.0);
                    draw_rectangle(x - 7.0, -out, 13.0, H + out * 2.0, wood[n % 3]);
                }
            }
            // The sea, on both sides.
            for (y, way) in [(TOP, -1.0_f32), (BOTTOM, 1.0)] {
                let sea = hex(0x2f7f9a);
                let high = 34.0 + out;
                let from = if way < 0.0 { -out } else { BOTTOM };
                draw_rectangle(LEFT, from, RIGHT - LEFT, high, sea);
                for row in 0..2 {
                    let away = 9.0 + row as f32 * 13.0;
                    foam(y + way * away, time * (0.8 + row as f32 * 0.3), 3.0, 0.5);
                }
            }
        }
        Kind::RailYard => {
            for n in 0..150 {
                let along = chance(n, 0.2);
                let near = chance(n, 0.6) * 30.0;
                let at = match n % 4 {
                    0 => vec2(along * W, near),
                    1 => vec2(along * W, H - near),
                    2 => vec2(near, along * H),
                    _ => vec2(W - near, along * H),
                };
                let stone = mix(hex(0x4a423b), hex(0x6d655b), chance(n, 0.9));
                disc(at.x, at.y, 2.0 + 2.5 * chance(n, 0.4), stone);
            }
            // Crates that somebody forgot.
            for (n, x) in [120.0, 176.0, 1010.0, 1130.0].into_iter().enumerate() {
                let y = if n % 2 == 0 { 3.0 } else { H - 29.0 };
                crate_at(vec2(x, y), 27.0);
            }
        }
        Kind::Frost => {
            let snow = [hex(0xffffff), hex(0xdfeaf1), hex(0xf1f7fa)];
            round_the_pitch(46.0, 20.0, |n, at| {
                let r = 19.0 + 12.0 * chance(n, 0.3);
                disc(at.x, at.y + 3.0, r, hex(0xc4d6e2));
                disc(at.x, at.y, r, snow[n % 3]);
            });
            round_the_pitch(205.0, 24.0, |n, at| pine(at, 21.0 + 6.0 * chance(n, 0.7)));
        }
        Kind::Fairground => {
            let flags = [hex(0xf2c14e), hex(0xe8574c), hex(0x4fb3bf), hex(0xf5efe0)];
            for (y, way) in [(3.0, 1.0_f32), (H - 3.0, -1.0)] {
                draw_rectangle(-out, y - 1.0, W + out * 2.0, 2.0, hex(0xe9dcc0));
                let count = ((W + out * 2.0) / 32.0) as usize;
                for n in 0..count {
                    let x = -out + n as f32 * 32.0;
                    let tip = vec2(x + 14.0, y + way * 22.0);
                    draw_triangle(vec2(x, y), vec2(x + 28.0, y), tip, flags[n % 4]);
                }
            }
            round_the_pitch(56.0, 6.0, |n, at| {
                let on = (time * 3.0 + n as f32 * 0.5).sin() > 0.0;
                let light = if on { hex(0xffe48a) } else { hex(0x6d5a3a) };
                disc(at.x, at.y, 5.5, fade(light, if on { 0.35 } else { 0.0 }));
                disc(at.x, at.y, 3.2, light);
            });
        }
        Kind::Rooftops => {
            // Streets and windows, a long way down.
            for n in 0..130 {
                let along = chance(n, 0.31);
                let near = chance(n, 0.77) * (30.0 + out);
                let at = match n % 4 {
                    0 => vec2(along * W, 14.0 - near),
                    1 => vec2(along * W, H - 22.0 + near),
                    2 => vec2(10.0 - near, along * H),
                    _ => vec2(W - 18.0 + near, along * H),
                };
                let lit = chance(n, 0.13) > 0.35;
                let glow = if lit { hex(0xe8c66a) } else { hex(0x29304a) };
                draw_rectangle(at.x, at.y, 7.0, 9.0, fade(glow, 0.85));
            }
            let wall = hex(0x5b6480);
            draw_rectangle_lines(LEFT - 12.0, TOP - 12.0, W - 40.0, H - 44.0, 24.0, wall);
            let top = hex(0x707a99);
            draw_rectangle_lines(LEFT - 12.0, TOP - 12.0, W - 40.0, H - 44.0, 6.0, top);
        }
        Kind::Crater => {
            for n in 0..46 {
                let along = chance(n, 0.23);
                let away = 16.0 + chance(n, 0.5) * out * 0.7;
                let at = match n % 4 {
                    0 => vec2(along * W, 34.0 - away),
                    1 => vec2(along * W, H - 34.0 + away),
                    2 => vec2(32.0 - away, along * H),
                    _ => vec2(W - 32.0 + away, along * H),
                };
                let beat = 0.5 + 0.5 * (time * 1.3 + n as f32).sin();
                let r = 12.0 + 16.0 * chance(n, 0.8);
                let hot = mix(hex(0xd8441c), hex(0xffa53c), beat);
                disc(at.x, at.y, r, fade(hot, 0.75));
                disc(at.x, at.y, r * 0.5, fade(hex(0xffe08a), 0.35 + 0.3 * beat));
            }
            round_the_pitch(44.0, 9.0, |n, at| {
                let r = 12.0 + 7.0 * chance(n, 0.6);
                let sides = 5 + (n % 3) as u8;
                draw_poly(at.x, at.y, sides, r, 360.0 * chance(n, 0.4), hex(0x2a1f20));
                let rock = hex(0x4a3937);
                draw_poly(
                    at.x - 2.0,
                    at.y - 2.0,
                    sides,
                    r * 0.7,
                    360.0 * chance(n, 0.4),
                    rock,
                );
            });
        }
        Kind::Moon => {
            for n in 0..150 {
                let along = chance(n, 0.27);
                let near = chance(n, 0.71) * (32.0 + out);
                let at = match n % 4 {
                    0 => vec2(along * W, 30.0 - near),
                    1 => vec2(along * W, H - 30.0 + near),
                    2 => vec2(28.0 - near, along * H),
                    _ => vec2(W - 28.0 + near, along * H),
                };
                let beat = 0.6 + 0.4 * (time * 2.0 + n as f32 * 1.7).sin();
                disc(
                    at.x,
                    at.y,
                    1.0 + 1.3 * chance(n, 0.5),
                    fade(WHITE, 0.8 * beat),
                );
            }
        }
    }
}

fn bricks(out: f32) {
    let tones = [hex(0x7b4a3a), hex(0x844f3e), hex(0x724434), hex(0x8c5743)];
    let (wide, high) = (33.0, 10.0);
    let brick = |n: usize, x: f32, y: f32, w: f32, h: f32| {
        let tone = tones[(chance(n, 0.21) * 4.0) as usize % 4];
        draw_rectangle(x, y, w - 1.5, h - 1.5, tone);
    };
    let across = ((W + out * 2.0) / wide) as usize + 2;
    let rows = 3 + (out / 40.0) as usize;
    for row in 0..rows {
        let shift = if row % 2 == 0 { 0.0 } else { -wide * 0.5 };
        for n in 0..across {
            let x = -out + shift + n as f32 * wide;
            let id = row * 100 + n;
            brick(id, x, TOP - 3.0 - (row + 1) as f32 * high, wide, high);
            brick(id + 7, x, BOTTOM + 3.0 + row as f32 * high, wide, high);
        }
    }
    let down = ((BOTTOM - TOP) / wide) as usize + 1;
    for row in 0..rows {
        let shift = if row % 2 == 0 { 0.0 } else { -wide * 0.5 };
        for n in 0..down {
            let y = TOP + shift + n as f32 * wide;
            let id = row * 60 + n + 31;
            brick(id, LEFT - 2.0 - (row + 1) as f32 * high, y, high, wide);
            brick(id + 9, RIGHT + 2.0 + row as f32 * high, y, high, wide);
        }
    }
}

fn crate_at(corner: Vec2, size: f32) {
    draw_rectangle(corner.x, corner.y, size, size, hex(0x6d4b2c));
    draw_rectangle(
        corner.x + 2.0,
        corner.y + 2.0,
        size - 4.0,
        size - 4.0,
        hex(0x9a6f42),
    );
    let (a, b) = (corner + 4.0, corner + size - 4.0);
    draw_line(a.x, a.y, b.x, b.y, 3.0, hex(0x6d4b2c));
    draw_line(a.x, b.y, b.x, a.y, 3.0, hex(0x6d4b2c));
}

// A fir tree from above, with snow on it.
fn pine(at: Vec2, r: f32) {
    for (n, (size, color)) in [(1.0, 0x1f4a3c_u32), (0.74, 0x2a6450), (0.48, 0x3a7d63)]
        .into_iter()
        .enumerate()
    {
        let turn = n as f32 * 0.35;
        for tip in 0..9 {
            let a = turn + tip as f32 * TAU / 9.0;
            let [p, q, s] = [a - 0.42, a + 0.42, a].map(Vec2::from_angle);
            let base = r * size * 0.62;
            draw_triangle(at + p * base, at + q * base, at + s * r * size, hex(color));
        }
        disc(at.x, at.y, r * size * 0.62, hex(color));
    }
    disc(at.x - r * 0.1, at.y - r * 0.1, r * 0.2, WHITE);
}

// A wavy white line across the beach.
fn foam(y: f32, time: f32, thick: f32, alpha: f32) {
    let points: Vec<Vec2> = (0..=48)
        .map(|n| {
            let x = LEFT + (RIGHT - LEFT) * n as f32 / 48.0;
            let wave = (x * 0.021 + time * 1.3).sin() * 3.2 + (x * 0.053 - time).sin() * 2.0;
            vec2(x, y + wave)
        })
        .collect();
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        draw_line(a.x, a.y, b.x, b.y, thick, fade(WHITE, alpha));
    }
}

// ---- On the pitch, only to look at. Never so loud that the ball gets lost.

fn floor(ground: &Ground, kind: Kind, base: Color) {
    let dark = mix(base, BLACK, 0.16);
    let light = mix(base, WHITE, 0.10);
    match kind {
        Kind::Park => {}
        Kind::Alley => {
            for n in 0..90 {
                let at = somewhere(n, 0.1);
                let tone = if n % 2 == 0 { dark } else { light };
                disc(at.x, at.y, 1.2 + 1.6 * chance(n, 0.5), tone);
            }
            for n in 0..6 {
                crack(somewhere(n, 0.45), n, 5, 34.0, 2.0, dark);
            }
            // A patch where they dug something up, and the cover of a drain.
            let patch = mix(base, BLACK, 0.10);
            plate(846.0, 470.0, 128.0, 74.0, 6.0, patch);
            let (x, y) = (392.0, 640.0);
            disc(x, y, 25.0, mix(base, BLACK, 0.34));
            ring(x, y, 21.0, 2.5, light);
            for n in -2..=2 {
                let half = (20.0_f32.powi(2) - (n as f32 * 8.0).powi(2)).sqrt() * 0.8;
                let y = y + n as f32 * 8.0;
                draw_line(x - half, y, x + half, y, 2.0, light);
            }
        }
        Kind::Allotments => {
            for n in 0..70 {
                let at = somewhere(n, 0.15);
                let tone = if n % 3 == 0 { light } else { dark };
                for blade in -1..=1 {
                    let tip = at + vec2(blade as f32 * 3.5, -8.0);
                    draw_line(at.x, at.y, tip.x, tip.y, 1.6, tone);
                }
            }
        }
        Kind::Sands => {
            for n in 0..46 {
                let at = somewhere(n, 0.12);
                let half = 26.0 + 26.0 * chance(n, 0.6);
                let mut before = at - vec2(half, 0.0);
                for step in 1..=8 {
                    let s = step as f32 / 8.0;
                    let next = at + vec2(half * (2.0 * s - 1.0), -(s * PI).sin() * 7.0);
                    draw_line(before.x, before.y, next.x, next.y, 2.0, fade(dark, 0.6));
                    before = next;
                }
            }
            for n in 0..9 {
                let at = somewhere(n, 0.83);
                let shell = [hex(0xf7e8d6), hex(0xe9a69a), hex(0xf0d3b0)][n % 3];
                disc(at.x, at.y + 1.0, 5.0, fade(dark, 0.8));
                disc(at.x, at.y, 4.4, shell);
                draw_line(at.x, at.y - 4.0, at.x, at.y + 3.0, 1.0, dark);
            }
        }
        Kind::RailYard => {
            for n in 0..150 {
                let at = somewhere(n, 0.18);
                let tone = if n % 2 == 0 { dark } else { light };
                disc(at.x, at.y, 1.4 + 2.0 * chance(n, 0.5), tone);
            }
            for n in 0..5 {
                let at = somewhere(n, 0.66);
                oval(
                    at.x,
                    at.y,
                    38.0 + 20.0 * chance(n, 0.2),
                    20.0,
                    20.0,
                    fade(dark, 0.45),
                );
            }
        }
        Kind::Frost => {
            for n in 0..9 {
                let x = LEFT + (RIGHT - LEFT) * (n as f32 + 0.3) / 9.0;
                let w = 26.0 + 26.0 * chance(n, 0.4);
                let shine = fade(WHITE, 0.13);
                let slant = 130.0;
                quad(
                    [
                        vec2(x, TOP + 190.0 * chance(n, 0.9)),
                        vec2(x + w, TOP + 190.0 * chance(n, 0.9)),
                        vec2((x + w - slant).max(LEFT), BOTTOM - 210.0 * chance(n, 0.2)),
                        vec2((x - slant).max(LEFT), BOTTOM - 210.0 * chance(n, 0.2)),
                    ],
                    shine,
                );
            }
            for n in 0..20 {
                let at = somewhere(n, 0.28);
                let turn = TAU * chance(n, 0.7);
                let r = 70.0 + 80.0 * chance(n, 0.33);
                let mut before = at;
                for step in 1..=10 {
                    let a = turn + step as f32 * 0.09;
                    let from = Vec2::from_angle(turn);
                    let next = at + (Vec2::from_angle(a) - from) * r;
                    let inside = next.x > LEFT && next.x < RIGHT && next.y > TOP;
                    if inside && next.y < BOTTOM {
                        draw_line(before.x, before.y, next.x, next.y, 1.6, fade(WHITE, 0.45));
                    }
                    before = next;
                }
            }
        }
        Kind::Fairground => {
            let middle = vec2(W, H) * 0.5;
            disc(middle.x, middle.y, 206.0, mix(base, BLACK, 0.13));
            // The panels of the roundabout turn with it.
            for n in 0..8 {
                let a = ground.time * 0.35 + n as f32 * TAU / 8.0;
                let [p, q] = [a, a + TAU / 16.0].map(Vec2::from_angle);
                draw_triangle(middle, middle + p * 200.0, middle + q * 200.0, light);
            }
            ring(middle.x, middle.y, 203.0, 5.0, hex(0xd9a441));
            for n in 0..16 {
                let at = middle + Vec2::from_angle(n as f32 * TAU / 16.0) * 203.0;
                disc(at.x, at.y, 4.0, hex(0xffe9b0));
            }
        }
        Kind::Rooftops => {
            let seam = fade(dark, 0.9);
            for n in 1..8 {
                let x = LEFT + (RIGHT - LEFT) * n as f32 / 8.0;
                draw_line(x, TOP, x, BOTTOM, 1.5, seam);
            }
            for n in 1..5 {
                let y = TOP + (BOTTOM - TOP) * n as f32 / 5.0;
                draw_line(LEFT, y, RIGHT, y, 1.5, seam);
            }
            for n in 0..34 {
                let at = somewhere(n, 0.36);
                disc(at.x, at.y, 1.6, light);
            }
        }
        Kind::Crater => {
            for n in 0..12 {
                let beat = 0.5 + 0.5 * (get_time() as f32 * 0.9 + n as f32 * 1.3).sin();
                let at = somewhere(n, 0.52);
                crack(at, n + 20, 5, 40.0, 5.0, mix(base, BLACK, 0.35));
                let hot = mix(hex(0x8a2f16), hex(0xc4501c), beat);
                crack(at, n + 20, 5, 40.0, 1.8, hot);
            }
            for n in 0..50 {
                let at = somewhere(n, 0.91);
                disc(at.x, at.y, 1.5 + 2.0 * chance(n, 0.2), fade(dark, 0.9));
            }
        }
        Kind::Moon => {
            for n in 0..13 {
                let at = somewhere(n, 0.61);
                let r = 16.0 + 34.0 * chance(n, 0.4);
                oval(at.x, at.y, r, r * 0.86, 0.0, fade(light, 0.9));
                oval(
                    at.x + r * 0.07,
                    at.y + r * 0.08,
                    r * 0.86,
                    r * 0.72,
                    0.0,
                    dark,
                );
                oval(
                    at.x + r * 0.1,
                    at.y + r * 0.14,
                    r * 0.72,
                    r * 0.58,
                    0.0,
                    mix(base, dark, 0.5),
                );
            }
            // Somebody was here before.
            for n in 0..11 {
                let along = n as f32 / 10.0;
                let side = if n % 2 == 0 { 7.0 } else { -7.0 };
                let at = vec2(700.0 + 260.0 * along, 640.0 - 90.0 * along + side);
                oval(at.x, at.y, 7.0, 4.0, -19.0, dark);
            }
        }
    }
}

// A line that keeps changing its mind.
fn crack(from: Vec2, n: usize, joints: usize, step: f32, thick: f32, color: Color) {
    let mut at = from;
    let mut way = TAU * chance(n, 0.9);
    for joint in 0..joints {
        way += (chance(n * 7 + joint, 0.3) - 0.5) * 1.7;
        let next = at + Vec2::from_angle(way) * step * (0.6 + 0.6 * chance(n + joint, 0.8));
        let next = next.clamp(vec2(LEFT + 4.0, TOP + 4.0), vec2(RIGHT - 4.0, BOTTOM - 4.0));
        draw_line(at.x, at.y, next.x, next.y, thick, color);
        disc(next.x, next.y, thick * 0.5, color);
        at = next;
    }
}

// ---- What to look out for

fn dangers(ground: &Ground, kind: Kind) {
    let time = get_time() as f32;
    match kind {
        Kind::Alley => {
            for (n, spot) in ground.spots.iter().enumerate() {
                let (x, y, r) = (spot.pos.x, spot.pos.y, spot.r);
                oval(x, y, r * 1.08, r * 0.96, 0.0, hex(0x2c3034));
                oval(x, y, r, r * 0.88, 0.0, hex(0x5d7f95));
                oval(
                    x - r * 0.1,
                    y - r * 0.08,
                    r * 0.8,
                    r * 0.66,
                    0.0,
                    hex(0x6f94ab),
                );
                oval(
                    x - r * 0.3,
                    y - r * 0.34,
                    r * 0.34,
                    r * 0.1,
                    -14.0,
                    fade(WHITE, 0.55),
                );
                let t = (time * 0.5 + n as f32 * 0.4).fract();
                let drop = vec2(x + r * 0.2, y + r * 0.2);
                let wide = r * 0.45 * t;
                hoop(
                    drop.x,
                    drop.y,
                    wide,
                    wide * 0.8,
                    0.0,
                    2.0,
                    fade(WHITE, 0.4 * (1.0 - t)),
                );
            }
        }
        Kind::Allotments => {
            for (n, spot) in ground.spots.iter().enumerate() {
                bed(spot.pos, spot.r, n);
            }
        }
        Kind::Sands => water(ground),
        Kind::RailYard => track(ground),
        Kind::Fairground => {
            for (n, spot) in ground.spots.iter().enumerate() {
                let (x, y, r) = (spot.pos.x, spot.pos.y, spot.r);
                let color = [hex(0xf2c14e), hex(0x4fb3bf), hex(0xe8574c), hex(0xa874d6)][n % 4];
                oval(x + 2.0, y + 6.0, r * 1.05, r * 0.95, 0.0, fade(BLACK, 0.35));
                disc(x, y, r, hex(0x231a30));
                disc(x, y, r * 0.86, color);
                disc(x, y, r * 0.60, hex(0xf7efdc));
                disc(x, y, r * 0.42, color);
                let on = ((time * 4.0 + n as f32).sin() * 0.5 + 0.5) * 0.8;
                disc(x, y, r * 0.24, mix(color, WHITE, on));
            }
        }
        Kind::Crater => {
            for spot in &ground.spots {
                vent(spot, true);
            }
        }
        Kind::Park | Kind::Frost | Kind::Rooftops | Kind::Moon => {}
    }
}

fn bed(at: Vec2, r: f32, n: usize) {
    let size = vec2(1.35, 0.8) * r;
    oval(
        at.x,
        at.y + 3.0,
        size.x + 5.0,
        size.y + 5.0,
        0.0,
        hex(0x3a2817),
    );
    oval(at.x, at.y, size.x + 2.0, size.y + 2.0, 0.0, hex(0x7a5634));
    oval(at.x, at.y, size.x - 4.0, size.y - 4.0, 0.0, hex(0x5a3e25));
    let step = 25.0;
    for row in -2..=2 {
        let y = row as f32 * step * 0.8;
        let share = 1.0 - (y / size.y).powi(2);
        if share <= 0.15 {
            continue;
        }
        let half = size.x * share.sqrt() - 14.0;
        draw_line(
            at.x - half,
            at.y + y + 6.0,
            at.x + half,
            at.y + y + 6.0,
            2.5,
            hex(0x49311c),
        );
        let count = (half * 2.0 / step) as i32;
        for k in 0..=count {
            let x = at.x - half + (half * 2.0) * k as f32 / count.max(1) as f32;
            let y = at.y + y;
            if n.is_multiple_of(2) {
                // Cabbages.
                disc(x, y, 8.5, hex(0x4f8a3c));
                disc(x - 1.0, y - 1.0, 5.8, hex(0x7ab857));
                disc(x - 1.5, y - 1.5, 2.8, hex(0xb5dc8a));
            } else {
                // Carrots, of which one only sees the top.
                disc(x, y + 1.0, 4.2, hex(0xe8823a));
                for leaf in -1..=1 {
                    let tip = vec2(x + leaf as f32 * 5.0, y - 10.0);
                    draw_line(x, y, tip.x, tip.y, 2.4, hex(0x74b04a));
                }
            }
        }
    }
}

fn water(ground: &Ground) {
    if ground.wave <= 0.0 {
        return;
    }
    let time = get_time() as f32;
    let reach = grounds::WAVE_REACH * ground.wave;
    let below = ground.wave_side > 0.0;
    let (edge, line) = if below {
        (BOTTOM, BOTTOM - reach)
    } else {
        (TOP, TOP + reach)
    };
    let back = if below { 1.0 } else { -1.0 };
    let sea = fade(hex(0x3f9ab3), 0.62);
    // In strips, so the front of it can be wavy.
    let steps = 40;
    let front = |n: usize| {
        let x = LEFT + (RIGHT - LEFT) * n as f32 / steps as f32;
        let wave = (x * 0.018 + time * 1.7).sin() * 7.0 + (x * 0.047 - time).sin() * 4.0;
        let y = (line + wave).clamp(TOP, BOTTOM);
        vec2(x, y)
    };
    for n in 0..steps {
        let (a, b) = (front(n), front(n + 1));
        quad([a, b, vec2(b.x, edge), vec2(a.x, edge)], sea);
        draw_line(a.x, a.y, b.x, b.y, 7.0, fade(WHITE, 0.85));
        let deep = back * 22.0;
        if reach > 40.0 {
            draw_line(a.x, a.y + deep, b.x, b.y + deep, 3.0, fade(WHITE, 0.35));
        }
    }
}

fn track(ground: &Ground) {
    let middle = W * 0.5;
    let mut y = -10.0;
    while y < H + 10.0 {
        let wood = if (y as i32 / 29) % 2 == 0 {
            hex(0x4a3524)
        } else {
            hex(0x523b29)
        };
        draw_rectangle(middle - TRACK - 9.0, y, TRACK * 2.0 + 18.0, 13.0, wood);
        y += 29.0;
    }
    for side in [-1.0, 1.0] {
        let x = middle + side * TRACK * 0.64;
        draw_rectangle(x - 4.0, 0.0, 8.0, H, hex(0x33302e));
        draw_rectangle(x - 2.5, 0.0, 4.0, H, hex(0xb9b6ae));
    }
    // Lamps at both ends, taking turns.
    let warning =
        ground.train > 0.0 && ground.train < TRAIN_WARNING || ground.train_front().is_some();
    let beat = (get_time() * 3.4).fract() < 0.5;
    for y in [17.0, H - 17.0] {
        for (n, side) in [-1.0, 1.0].into_iter().enumerate() {
            let x = middle + side * (TRACK + 26.0);
            let on = warning && (beat == (n == 0));
            disc(x, y, 13.0, hex(0x15110f));
            if on {
                disc(x, y, 19.0, fade(hex(0xff4a3a), 0.35));
            }
            disc(x, y, 9.0, if on { hex(0xff5a48) } else { hex(0x5b2620) });
        }
    }
    if warning {
        let pulse = 0.10 + 0.08 * (get_time() as f32 * 10.0).sin();
        let area = Rect::new(middle - TRACK, TOP, TRACK * 2.0, BOTTOM - TOP);
        draw_rectangle(area.x, area.y, area.w, area.h, fade(hex(0xff5a48), pulse));
    }
}

// From below it glows, from above it smokes.
fn vent(spot: &grounds::Spot, below: bool) {
    let (x, y, r) = (spot.pos.x, spot.pos.y, spot.r);
    if below {
        if spot.fuse > 0.0 {
            let near = 1.0 - spot.fuse / VENT_WARNING;
            disc(x, y, r, fade(hex(0xff7a2c), 0.14 + 0.30 * near));
            disc(x, y, r * near, fade(hex(0xffc14e), 0.45));
            ring(x, y, r, 3.5, fade(hex(0xffb347), 0.6 + 0.4 * near));
        } else {
            let left = 1.0 + spot.fuse / VENT_SMOKE;
            disc(x, y, r, fade(hex(0x120c0c), 0.6 * left));
            disc(x, y, r * 0.5, fade(hex(0xff8a3c), 0.8 * left));
        }
        return;
    }
    if spot.fuse <= 0.0 {
        let t = (-spot.fuse / VENT_SMOKE).clamp(0.0, 1.0);
        for n in 0..9 {
            let a = n as f32 * TAU / 9.0 + chance(n, 0.4);
            let far = r * (0.3 + 1.0 * t) * (0.5 + 0.6 * chance(n, 0.8));
            let at = spot.pos + Vec2::from_angle(a) * far - vec2(0.0, 46.0 * t);
            let hot = mix(hex(0xffd37a), hex(0x4a4040), (t * 3.0).min(1.0));
            let size = r * (0.28 + 0.34 * t);
            disc(at.x, at.y, size, fade(hot, 0.72 * (1.0 - t)));
        }
    }
}

/// Everything in the air, above the players.
pub(crate) fn draw_over(ground: &Ground) {
    let time = get_time() as f32;
    match ground.world().kind {
        Kind::RailYard => train(ground),
        Kind::Crater => {
            for spot in &ground.spots {
                vent(spot, false);
            }
            for n in 0..26 {
                let up = (time * (0.05 + 0.05 * chance(n, 0.4)) + chance(n, 0.1)).fract();
                let sway = (time * 1.4 + n as f32).sin() * 14.0;
                let at = vec2(chance(n, 0.7) * W + sway, H - up * H);
                let glow = fade(hex(0xffa04a), 0.75 * (up * PI).sin());
                disc(at.x, at.y, 1.6 + 1.2 * chance(n, 0.3), glow);
            }
        }
        Kind::Frost => {
            for n in 0..46 {
                let down = (time * (0.05 + 0.04 * chance(n, 0.4)) + chance(n, 0.1)).fract();
                let sway = (time * 0.9 + n as f32 * 1.7).sin() * 22.0;
                let at = vec2(chance(n, 0.7) * W + sway, down * H);
                disc(at.x, at.y, 1.8 + 1.6 * chance(n, 0.3), fade(WHITE, 0.85));
            }
        }
        Kind::Rooftops => gusts(ground),
        _ => {}
    }
}

fn gusts(ground: &Ground) {
    let strength = ground.wind.length();
    if strength < 1.0 {
        return;
    }
    let way = ground.wind / strength;
    let time = get_time() as f32;
    let reach = vec2(W, H).length() * 0.6;
    for n in 0..18 {
        let t = (time * strength * 0.0030 + chance(n, 0.3)).fract();
        let side = (chance(n, 0.8) - 0.5) * 2.0 * reach;
        let at = vec2(W, H) * 0.5 + way * (t * 2.0 - 1.0) * reach + way.perp() * side;
        let tail = way * (34.0 + strength * 0.30);
        let seen = 0.34 * (t * PI).sin();
        draw_line(
            at.x,
            at.y,
            at.x - tail.x,
            at.y - tail.y,
            2.4,
            fade(WHITE, seen),
        );
    }
    // A windsock over the halfway line says which way and how much.
    let from = vec2(W * 0.5, 18.0);
    disc(from.x, from.y, 5.0, hex(0xe9e4d6));
    let long = 24.0 + strength * 0.13;
    for n in 0..4 {
        let (a, b) = (n as f32 / 4.0, (n + 1) as f32 / 4.0);
        let flap = (time * 9.0 - n as f32).sin() * 2.0;
        let (p, q) = (
            from + way * long * a,
            from + way * long * b + way.perp() * flap,
        );
        let color = if n % 2 == 0 {
            hex(0xff7a4a)
        } else {
            hex(0xf5efe0)
        };
        draw_line(p.x, p.y, q.x, q.y, 11.0 - 2.0 * n as f32, color);
    }
}

fn train(ground: &Ground) {
    let Some(front) = ground.train_front() else {
        return;
    };
    let middle = W * 0.5;
    let half = TRACK + 6.0;
    let wagon = TRAIN_LENGTH / 4.0;
    for n in 0..4 {
        let head = front - n as f32 * wagon;
        let top = head - wagon + 9.0;
        let body = if n == 0 {
            hex(0xb23a30)
        } else {
            [hex(0x3f6b58), hex(0x7a5a38)][n % 2]
        };
        plate(
            middle - half + 7.0,
            top + 9.0,
            half * 2.0,
            wagon - 9.0,
            9.0,
            fade(BLACK, 0.35),
        );
        plate(
            middle - half,
            top,
            half * 2.0,
            wagon - 9.0,
            9.0,
            mix(body, BLACK, 0.45),
        );
        plate(
            middle - half + 3.0,
            top + 3.0,
            half * 2.0 - 6.0,
            wagon - 15.0,
            7.0,
            body,
        );
        let trim = mix(body, WHITE, 0.25);
        if n == 0 {
            plate(
                middle - half + 11.0,
                top + 14.0,
                half * 2.0 - 22.0,
                52.0,
                6.0,
                trim,
            );
            disc(middle, head - 46.0, 15.0, hex(0x241815));
            disc(middle, head - 46.0, 9.5, hex(0x4a3a34));
            for side in [-1.0, 1.0] {
                disc(middle + side * 24.0, head - 9.0, 6.0, hex(0xffe9a0));
            }
            for puff in 0..5 {
                let t = (get_time() as f32 * 1.6 + puff as f32 * 0.2).fract();
                let at = vec2(
                    middle + 26.0 * (puff as f32 - 2.0) * t,
                    head - 46.0 - 150.0 * t,
                );
                disc(
                    at.x,
                    at.y,
                    10.0 + 24.0 * t,
                    fade(hex(0xe9e4dc), 0.5 * (1.0 - t)),
                );
            }
        } else {
            for row in 0..4 {
                let y = top + 22.0 + row as f32 * 30.0;
                draw_rectangle(middle - half + 9.0, y, half * 2.0 - 18.0, 5.0, trim);
            }
        }
    }
}
