//! A small drawing kit for things made in code. One unit is a player's body radius,
//! with the middle of the body at 0, 0 and y going down. Shapes get a dark edge and a
//! lighter side, so they sit well next to the modelled kits.
use crate::*;
use std::f32::consts::{PI, TAU};

const EDGE: f32 = 0.055;

pub(crate) type At = (f32, f32);

pub(crate) struct Pen {
    /// Things are drawn twice: first what is behind the body, then what is in front.
    pub(crate) behind: bool,
    /// Seconds, for whatever moves.
    pub(crate) time: f32,
    // Window pixels per unit, for how finely round things are drawn.
    pixels: f32,
}

pub(crate) fn mix(a: Color, b: Color, share: f32) -> Color {
    let at = |a: f32, b: f32| a + (b - a) * share;
    Color::new(at(a.r, b.r), at(a.g, b.g), at(a.b, b.b), at(a.a, b.a))
}

fn dark(color: Color, share: f32) -> Color {
    let black = Color::new(0.02, 0.03, 0.05, color.a);
    mix(color, black, share)
}

fn light(color: Color, share: f32) -> Color {
    mix(color, Color::new(1.0, 1.0, 1.0, color.a), share)
}

pub(crate) fn turned(p: At, angle: f32) -> At {
    let (s, c) = angle.sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

/// Runs `draw` with everything moved to `center`, turned and scaled.
pub(crate) fn placed(center: Vec2, turn: f32, scale: Vec2, draw: impl FnOnce()) {
    let matrix = Mat4::from_scale_rotation_translation(
        scale.extend(1.0),
        Quat::from_rotation_z(turn),
        center.extend(0.0),
    );
    unsafe { get_internal_gl().quad_gl.push_model_matrix(matrix) };
    draw();
    unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
}

impl Pen {
    /// Draws in body units round `center`.
    pub(crate) fn on(center: Vec2, radius: f32, behind: bool, draw: impl FnOnce(&Pen)) {
        let pen = Pen {
            behind,
            time: get_time() as f32,
            pixels: radius * fit_pitch(screen_width(), screen_height()).0,
        };
        placed(center, 0.0, vec2(radius, radius), || draw(&pen));
    }

    pub(crate) fn pixels(&self) -> f32 {
        self.pixels
    }

    fn sides(&self, r: f32) -> usize {
        ((r * self.pixels).sqrt() * 4.5).clamp(10.0, 64.0) as usize
    }

    /// Without any edge or shading. Points go round a middle that sees them all.
    pub(crate) fn flat(&self, points: &[At], color: Color) {
        let n = points.len() as f32;
        let sum = points
            .iter()
            .fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
        let at = |p: At| Vertex::new(p.0, p.1, 0.0, 0.0, 0.0, color);
        let mut vertices = vec![at((sum.0 / n, sum.1 / n))];
        vertices.extend(points.iter().map(|p| at(*p)));
        let count = points.len() as u16;
        draw_mesh(&Mesh {
            vertices,
            indices: (0..count)
                .flat_map(|i| [0, i + 1, (i + 1) % count + 1])
                .collect(),
            texture: None,
        });
    }

    /// The same with a dark edge.
    pub(crate) fn shape(&self, points: &[At], color: Color) {
        let n = points.len() as f32;
        let sum = points
            .iter()
            .fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
        let middle = vec2(sum.0 / n, sum.1 / n);
        let grown: Vec<At> = points
            .iter()
            .map(|p| {
                let from = vec2(p.0, p.1) - middle;
                let out = middle + from + from.normalize_or_zero() * EDGE;
                (out.x, out.y)
            })
            .collect();
        self.flat(&grown, dark(color, 0.72));
        self.flat(points, color);
    }

    pub(crate) fn disc(&self, x: f32, y: f32, r: f32, color: Color) {
        self.oval_flat(x, y, r, r, 0.0, color);
    }

    pub(crate) fn oval_flat(&self, x: f32, y: f32, rx: f32, ry: f32, turn: f32, color: Color) {
        let sides = self.sides(rx.max(ry));
        let points: Vec<At> = (0..sides)
            .map(|i| {
                let a = TAU * i as f32 / sides as f32;
                let p = turned((a.cos() * rx, a.sin() * ry), turn);
                (x + p.0, y + p.1)
            })
            .collect();
        self.flat(&points, color);
    }

    /// A lit oval with a dark edge.
    pub(crate) fn oval(&self, x: f32, y: f32, rx: f32, ry: f32, turn: f32, color: Color) {
        self.oval_flat(x, y, rx + EDGE, ry + EDGE, turn, dark(color, 0.72));
        self.oval_flat(x, y, rx, ry, turn, dark(color, 0.22));
        let up = rx.min(ry) * 0.12;
        self.oval_flat(x - up * 0.6, y - up, rx * 0.86, ry * 0.86, turn, color);
    }

    /// An oval with a glint on it.
    pub(crate) fn ball(&self, x: f32, y: f32, r: f32, color: Color) {
        self.oval(x, y, r, r, 0.0, color);
        self.disc(x - r * 0.32, y - r * 0.38, r * 0.20, light(color, 0.6));
    }

    /// A ribbon through the points, from one width to another.
    pub(crate) fn line(&self, points: &[At], from: f32, to: f32, color: Color) {
        self.ribbon(
            points,
            from + EDGE * 2.0,
            to + EDGE * 2.0,
            dark(color, 0.72),
        );
        self.ribbon(points, from, to, color);
    }

    pub(crate) fn ribbon(&self, points: &[At], from: f32, to: f32, color: Color) {
        let last = points.len() - 1;
        for (n, pair) in points.windows(2).enumerate() {
            let width = |k: usize| (from + (to - from) * k as f32 / last as f32) * 0.5;
            let (a, b) = (vec2(pair[0].0, pair[0].1), vec2(pair[1].0, pair[1].1));
            let across = (b - a).normalize_or_zero().perp();
            let (wa, wb) = (across * width(n), across * width(n + 1));
            let corner = |v: Vec2| (v.x, v.y);
            self.flat(
                &[
                    corner(a + wa),
                    corner(b + wb),
                    corner(b - wb),
                    corner(a - wa),
                ],
                color,
            );
            // Round joints and ends.
            for (at, r) in [(a, width(n)), (b, width(n + 1))] {
                if r > 0.01 {
                    self.oval_flat(at.x, at.y, r, r, 0.0, color);
                }
            }
        }
    }

    pub(crate) fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        self.shape(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color);
    }

    pub(crate) fn ring(&self, x: f32, y: f32, r: f32, width: f32, color: Color) {
        let sides = self.sides(r).max(20);
        let points: Vec<At> = (0..=sides)
            .map(|i| {
                let a = TAU * i as f32 / sides as f32;
                (x + a.cos() * r, y + a.sin() * r)
            })
            .collect();
        self.line(&points, width, width, color);
    }

    /// The top of a head: a dome from one side of `y` to the other.
    pub(crate) fn dome(&self, x: f32, y: f32, rx: f32, ry: f32, color: Color) {
        let arc = |rx: f32, ry: f32| -> Vec<At> {
            (0..=18)
                .map(|i| {
                    let a = PI + PI * i as f32 / 18.0;
                    (x + a.cos() * rx, y + a.sin() * ry)
                })
                .collect()
        };
        self.shape(&arc(rx, ry), dark(color, 0.18));
        let inner: Vec<At> = arc(rx * 0.9, ry * 0.9)
            .into_iter()
            .map(|(px, py)| (px - rx * 0.03, py - ry * 0.03))
            .collect();
        self.flat(&inner, color);
    }

    /// A strip round the body at height `y`, following its curve.
    pub(crate) fn band(&self, y: f32, height: f32, color: Color) {
        let edge = |y: f32, bend: f32| -> Vec<At> {
            let half = (1.02 - y * y).max(0.01).sqrt();
            (0..=12)
                .map(|i| {
                    let s = i as f32 / 6.0 - 1.0;
                    (s * half, y + bend * (1.0 - s * s))
                })
                .collect()
        };
        let mut points = edge(y, 0.10);
        let mut under = edge(y + height, 0.10);
        under.reverse();
        points.append(&mut under);
        self.shape(&points, color);
    }

    /// A star or any other shape with points, `sharp` being how deep it is cut in.
    pub(crate) fn star(&self, x: f32, y: f32, r: f32, tips: usize, sharp: f32, color: Color) {
        let points: Vec<At> = (0..tips * 2)
            .map(|i| {
                let a = PI * i as f32 / tips as f32 - PI * 0.5;
                let r = if i % 2 == 0 { r } else { r * sharp };
                (x + a.cos() * r, y + a.sin() * r)
            })
            .collect();
        self.shape(&points, color);
    }

    /// A flame standing on `x`, `y`, licking upward.
    pub(crate) fn flame(&self, x: f32, y: f32, w: f32, h: f32, phase: f32, color: Color) {
        let sway = (self.time * 9.0 + phase * 2.3).sin() * w * 0.35;
        let tall = h * (1.0 + 0.16 * (self.time * 13.0 + phase * 4.1).sin());
        self.flat(
            &[
                (x - w * 0.5, y),
                (x - w * 0.62, y - tall * 0.38),
                (x - w * 0.24 + sway * 0.4, y - tall * 0.66),
                (x + sway, y - tall),
                (x + w * 0.30 + sway * 0.4, y - tall * 0.60),
                (x + w * 0.60, y - tall * 0.34),
                (x + w * 0.5, y),
                (x, y + w * 0.28),
            ],
            color,
        );
    }
}
