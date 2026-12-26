//! The kit behind the scenes after goals and matches: who is in one, how they move,
//! what they say, and the paper, rain and light around them.
use crate::pen::{mix, placed};
use crate::render::draw_full_figure;
use crate::ui::{ACCENT, BASE, INK, cover, draw_text, fade, round_rect, text_width, wrapped};
use crate::*;
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

/// Everything a scene needs to know.
pub(crate) struct Show<'a> {
    pub(crate) game: &'a Game,
    /// Real seconds since the scene began.
    pub(crate) t: f32,
    /// How far it has gone again, from 0 to 1.
    pub(crate) out: f32,
    /// Of the side that scored or won, and a dark version of it.
    pub(crate) color: Color,
    pub(crate) deep: Color,
    /// Who the scene is about. After an own goal, whoever put it in.
    pub(crate) star: usize,
    /// Your other four, or all five when the star is not one of them.
    pub(crate) mates: Vec<usize>,
    pub(crate) small: String,
    pub(crate) name: String,
    pub(crate) below: String,
    pub(crate) score: String,
    /// What is being said: which line, over whose head, how large. Drawn last, so
    /// nothing covers it.
    pub(crate) said: RefCell<Vec<(usize, Vec2, f32)>>,
}

impl Show<'_> {
    pub(crate) fn player(&self, i: usize) -> &Player {
        &self.game.players[i]
    }

    /// The nth thing somebody says, if players say things at all.
    pub(crate) fn line(&self, n: usize) -> &str {
        self.game.party.lines.get(n).map_or("", |line| line)
    }

    /// Fills the window behind a scene. It comes up quickly and leaves with the scene.
    pub(crate) fn backdrop(&self, color: Color) {
        cover(fade(color, self.seen()));
    }

    pub(crate) fn seen(&self) -> f32 {
        (self.t * 6.0).min(1.0) * (1.0 - self.out)
    }

    /// Someone celebrating, `r` being the radius of their body.
    pub(crate) fn dancer(&self, i: usize, at: Vec2, r: f32) {
        let party = &self.game.party;
        // Half of the time they have practised it together.
        let (kind, beat) = if party.dance.is_multiple_of(2) {
            (party.dance, 0)
        } else {
            (party.dance + i * 5, i)
        };
        figure(self.player(i), at, r, happy(kind, self.t, beat));
    }

    /// Someone who would rather be elsewhere.
    pub(crate) fn mourner(&self, i: usize, at: Vec2, r: f32) {
        let pose = sad(self.game.party.dance + i, self.t, i);
        figure(self.player(i), at, r, pose);
        let eyes = at + pose.shift * r;
        tears(eyes, r, pose.lean, self.t + i as f32 * 0.37);
    }

    /// The nth line in a bubble over somebody whose head is at `head`.
    pub(crate) fn says(&self, n: usize, head: Vec2, size: f32) {
        self.said.borrow_mut().push((n, head, size));
    }

    pub(crate) fn draw_bubbles(&self) {
        for (n, head, size) in self.said.borrow().iter() {
            let since = self.t - 0.45 - *n as f32 * 0.75;
            if since > 0.0 && self.out <= 0.0 {
                bubble(self.line(*n), *head - vec2(0.0, size * 0.4), *size, since);
            }
        }
    }
}

// ---- How players move

/// Where a player is compared with standing still, in body radii.
#[derive(Clone, Copy)]
pub(crate) struct Pose {
    pub(crate) shift: Vec2,
    pub(crate) lean: f32,
    pub(crate) stretch: Vec2,
}

pub(crate) const DANCES: usize = 12;

/// One of the dances at `t` seconds. `n` puts players a little out of step.
pub(crate) fn happy(kind: usize, t: f32, n: usize) -> Pose {
    let beat = t * 7.4 + n as f32 * 0.35;
    let (s, c) = beat.sin_cos();
    let hop = s.abs();
    let still = Vec2::ONE;
    let (shift, lean, stretch) = match kind % DANCES {
        // Jumping on the spot.
        0 => (
            vec2(0.0, -1.3 * hop),
            0.0,
            vec2(1.0 - 0.08 * c.abs(), 1.0 + 0.10 * hop),
        ),
        // Rocking from foot to foot.
        1 => (vec2(0.0, -0.4 * hop), c * 0.42, still),
        // Down low and up again.
        2 => (
            vec2(0.0, 0.25 * c.max(0.0)),
            s * 0.12,
            vec2(1.0 + 0.16 * c.max(0.0), 1.0 - 0.22 * c.max(0.0)),
        ),
        // Cartwheels.
        3 => (
            vec2((t * 1.6 + n as f32).sin() * 0.8, -0.8 * hop),
            t * 5.2,
            still,
        ),
        // Pirouettes.
        4 => (vec2(0.0, -0.25 * hop), 0.0, vec2((beat * 0.8).cos(), 1.0)),
        // The worm.
        5 => (
            vec2((t * 1.3).sin() * 0.9, 0.7 - 0.5 * hop),
            PI * 0.5 + s * 0.28,
            vec2(0.92 + 0.12 * c, 1.0),
        ),
        // Backflips, with a rest between them.
        6 => {
            let air = (t * 1.15 + n as f32 * 0.11).fract();
            let up = (air / 0.55).min(1.0);
            (vec2(0.0, -2.3 * (up * PI).sin()), -TAU * up, still)
        }
        // The robot: from one stop to the next.
        7 => {
            let step = (beat * 0.55).floor();
            let snap = ((beat * 0.55).fract() * 6.0).min(1.0);
            let at = |k: f32| (k * 2.4).sin();
            let now = at(step) + (at(step + 1.0) - at(step)) * snap;
            (vec2(now * 0.45, 0.0), now * 0.34, still)
        }
        // A knee slide that never quite ends.
        8 => (
            vec2((t * 1.1 + n as f32 * 0.3).sin() * 1.3, 0.38),
            -0.38 + s * 0.05,
            vec2(1.06, 0.86),
        ),
        // Heels and toes, twice as fast as everybody else.
        9 => {
            let (quick, _) = (beat * 2.0).sin_cos();
            (
                vec2(s * 0.55, -0.3 * quick.abs()),
                -s * 0.24 + quick * 0.10,
                still,
            )
        }
        // Hop, hop, hop, lean.
        10 => {
            let bar = (beat / PI).rem_euclid(4.0);
            let way = if (beat / PI / 4.0).floor() as i32 % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let last = if bar > 3.0 { way * 0.6 } else { way * 0.1 };
            (vec2(way * (bar - 1.5) * 0.25, -0.6 * hop), last, still)
        }
        // Rocking the baby.
        _ => (vec2(c * 0.55, -0.12 * hop), c * 0.24, still),
    };
    Pose {
        shift,
        lean,
        stretch,
    }
}

/// How those who conceded take it.
pub(crate) fn sad(kind: usize, t: f32, n: usize) -> Pose {
    let slow = (t * 1.7 + n as f32).sin();
    let (shift, lean, stretch) = match kind % 4 {
        // Heads down, breathing out.
        0 => (vec2(0.0, 0.08), 0.0, vec2(1.06, 0.89 + 0.02 * slow)),
        // Flat on the ground.
        1 => (vec2(0.0, 0.42), PI * 0.5 + slow * 0.03, Vec2::ONE),
        // Swaying a little.
        2 => (vec2(slow * 0.10, 0.0), slow * 0.13, vec2(1.02, 0.95)),
        // A lip that will not stop trembling.
        _ => (
            vec2((t * 31.0).sin() * 0.025, 0.05),
            0.08,
            vec2(1.03, 0.93 + 0.012 * (t * 23.0).sin()),
        ),
    };
    Pose {
        shift,
        lean,
        stretch,
    }
}

pub(crate) fn figure(p: &Player, at: Vec2, r: f32, pose: Pose) {
    placed(at + pose.shift * r, pose.lean, pose.stretch, || {
        draw_full_figure(p, Vec2::ZERO, r);
    });
}

fn tears(face: Vec2, r: f32, lean: f32, t: f32) {
    let blue = Color::from_hex(0x7fd0ff);
    for (n, eye) in [vec2(-0.31, -0.10), vec2(0.31, -0.10)]
        .into_iter()
        .enumerate()
    {
        let from = face + Vec2::from_angle(lean).rotate(eye) * r;
        for drop in 0..2 {
            let fall = (t * 0.9 + drop as f32 * 0.5 + n as f32 * 0.23).fract();
            let at = from + vec2(eye.x * r * 0.3 * fall, r * 1.15 * fall * fall + r * 0.05);
            let size = r * 0.10 * (1.0 - fall * 0.4);
            disc(at.x, at.y, size + r * 0.02, fade(INK, 0.5));
            disc(at.x, at.y, size, blue);
            draw_triangle(
                at - vec2(size * 0.8, size * 0.3),
                at + vec2(size * 0.8, -size * 0.3),
                at - vec2(0.0, size * 2.2),
                blue,
            );
        }
    }
}

// ---- Movement over time

/// Slows down into its place, going a little too far first.
pub(crate) fn arrive(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.3 * t * t * t + 1.3 * t * t
}

/// Slows down into its place.
pub(crate) fn ease(t: f32) -> f32 {
    let t = 1.0 - t.clamp(0.0, 1.0);
    1.0 - t * t * t
}

/// A number from 0 to 1 that is always the same for `n` and `k`.
pub(crate) fn chance(n: usize, k: f32) -> f32 {
    (((n as f32 + 1.0) * 12.9898 + k * 78.233).sin().abs() * 43758.547).fract()
}

/// A shake that starts at `t` = 0 and dies down.
pub(crate) fn shake(t: f32, size: f32) -> Vec2 {
    if !(0.0..0.4).contains(&t) {
        return Vec2::ZERO;
    }
    let left = size * (1.0 - t / 0.4);
    vec2((t * 71.0).sin() * left * 0.6, (t * 90.0).sin() * left)
}

/// A white frame around `t` = 0, like a camera going off.
pub(crate) fn flash(t: f32, strength: f32) {
    let light = 1.0 - t.abs() / 0.10;
    if light > 0.0 {
        cover(fade(WHITE, strength * light));
    }
}

// ---- Shapes and words

/// A circle that is round at any size.
pub(crate) fn disc(x: f32, y: f32, r: f32, color: Color) {
    if r > 0.0 {
        let sides = (r.sqrt() * 5.0).clamp(8.0, 90.0) as u8;
        draw_poly(x, y, sides, r, 0.0, color);
    }
}

// Points round an oval that is turned by `turn` degrees.
fn round(at: Vec2, size: Vec2, turn: f32) -> impl Fn(usize) -> Vec2 {
    let turn = Vec2::from_angle(turn.to_radians());
    move |n| at + turn.rotate(Vec2::from_angle(n as f32 * TAU / 48.0) * size)
}

pub(crate) fn oval(x: f32, y: f32, w: f32, h: f32, turn: f32, color: Color) {
    let at = vec2(x, y);
    let edge = round(at, vec2(w, h), turn);
    for n in 0..48 {
        draw_triangle(at, edge(n), edge(n + 1), color);
    }
}

/// The outline of an oval, `thick` wide.
pub(crate) fn hoop(x: f32, y: f32, w: f32, h: f32, turn: f32, thick: f32, color: Color) {
    let at = vec2(x, y);
    let half = Vec2::splat(thick * 0.5);
    let inner = round(at, (vec2(w, h) - half).max(Vec2::ZERO), turn);
    let outer = round(at, vec2(w, h) + half, turn);
    for n in 0..48 {
        quad([inner(n), outer(n), outer(n + 1), inner(n + 1)], color);
    }
}

pub(crate) fn ring(x: f32, y: f32, r: f32, thick: f32, color: Color) {
    hoop(x, y, r, r, 0.0, thick, color);
}

pub(crate) fn quad(points: [Vec2; 4], color: Color) {
    draw_triangle(points[0], points[1], points[2], color);
    draw_triangle(points[0], points[2], points[3], color);
}

pub(crate) fn plate(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    round_rect(Rect::new(x, y, w, h), radius, color);
}

/// The size at which `text` is no wider than `room`.
pub(crate) fn fit(text: &str, room: f32, most: f32) -> f32 {
    (room / text_width(text, 100.0).max(1.0) * 100.0).min(most)
}

/// A line of text leaning forward, as if it could not wait.
pub(crate) fn slanted(text: &str, at: Vec2, size: f32, color: Color) {
    let lean = Mat4::from_cols(
        vec4(1.0, 0.0, 0.0, 0.0),
        vec4(-0.20, 1.0, 0.0, 0.0),
        vec4(0.0, 0.0, 1.0, 0.0),
        vec4(at.x, at.y, 0.0, 1.0),
    );
    unsafe { get_internal_gl().quad_gl.push_model_matrix(lean) };
    draw_text(text, 0.0, 0.0, size, color);
    unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
}

/// Text round `at` with a thick edge, readable over any picture.
pub(crate) fn poster(text: &str, at: Vec2, size: f32, color: Color, edge: Color) {
    let x = at.x - text_width(text, size) * 0.5;
    let thick = (size * 0.045).max(2.0);
    for n in 0..8 {
        let off = Vec2::from_angle(n as f32 * TAU / 8.0) * thick;
        draw_text(text, x + off.x, at.y + off.y + thick * 0.4, size, edge);
    }
    draw_text(text, x, at.y, size, color);
}

/// What somebody says, typed out over their head.
fn bubble(text: &str, head: Vec2, size: f32, since: f32) {
    if text.is_empty() {
        return;
    }
    let lines = wrapped(text, size * 12.5, size);
    let wide = lines
        .iter()
        .map(|l| text_width(l, size))
        .fold(0.0, f32::max);
    let (w, h) = (
        wide + size * 1.3,
        lines.len() as f32 * size * 1.12 + size * 0.7,
    );
    let x = (head.x - w * 0.5).clamp(10.0, W - w - 10.0);
    let y = (head.y - h - size * 0.9).max(10.0);
    let grown = arrive(since / 0.22).max(0.05);
    placed(head, 0.0, Vec2::splat(grown), || {
        let (x, y) = (x - head.x, y - head.y);
        let foot = y + h;
        let tail = (0.0_f32).clamp(x + size, x + w - size);
        let point = |grow: f32, color: Color| {
            draw_triangle(
                vec2(tail - size * 0.45 - grow, foot - 1.0),
                vec2(tail + size * 0.45 + grow, foot - 1.0),
                vec2(tail - tail * 0.5, foot + size * 0.62 + grow * 1.6),
                color,
            );
        };
        plate(x - 3.0, y - 3.0, w + 6.0, h + 6.0, size * 0.55 + 3.0, INK);
        point(3.0, INK);
        plate(x, y, w, h, size * 0.55, WHITE);
        point(0.0, WHITE);
        let mut left = (since * 34.0) as usize;
        for (n, line) in lines.iter().enumerate() {
            let shown: String = line.chars().take(left).collect();
            left = left.saturating_sub(line.len());
            let from = x + (w - text_width(line, size)) * 0.5;
            draw_text(&shown, from, y + size * (1.18 + n as f32 * 1.12), size, INK);
        }
    });
}

/// Light turning round a point.
pub(crate) fn rays(at: Vec2, turn: f32, count: usize, color: Color) {
    let step = TAU / count as f32;
    for n in 0..count {
        let a = turn + n as f32 * step;
        draw_triangle(
            at,
            at + Vec2::from_angle(a) * 1900.0,
            at + Vec2::from_angle(a + step * 0.5) * 1900.0,
            color,
        );
    }
}

/// A star, a splash or a spiky plate, depending on how deep it is cut in.
pub(crate) fn spikes(at: Vec2, size: Vec2, tips: usize, cut: f32, turn: f32, color: Color) {
    let point = |n: usize| {
        let a = PI * n as f32 / tips as f32 + turn - PI * 0.5;
        let r = if n.is_multiple_of(2) { 1.0 } else { cut };
        at + Vec2::from_angle(a) * size * r
    };
    for n in 0..tips * 2 {
        draw_triangle(at, point(n), point(n + 1), color);
    }
}

// ---- Paper, light and weather

/// The colours paper in the air has for a team.
pub(crate) fn paper(color: Color) -> [Color; 4] {
    [
        color,
        WHITE,
        mix(color, BLACK, 0.35),
        mix(color, WHITE, 0.5),
    ]
}

fn scrap(at: Vec2, n: usize, t: f32, size: f32, color: Color) {
    // Turning over as it falls.
    let flip = (t * 7.0 + n as f32).cos().abs().max(0.12);
    // Not through `placed`: every use of that is a batch of its own for the graphics card.
    let across = Vec2::from_angle(t * 2.0 + n as f32) * size;
    let down = across.perp() * 0.8 * flip;
    let corners = [-across - down, across - down, across + down, down - across];
    quad(corners.map(|c| at + c), color);
}

/// Paper coming down for as long as they celebrate.
pub(crate) fn confetti(colors: [Color; 4], t: f32, count: usize) {
    for n in 0..count {
        let fall = (t - chance(n, 0.3) * 1.6) * (190.0 + 130.0 * chance(n, 0.7));
        if fall < 0.0 {
            continue;
        }
        let y = (fall + chance(n, 0.5) * 200.0) % (H + 60.0) - 30.0;
        let x = chance(n, 0.6) * W + (t * 2.4 + n as f32).sin() * 26.0;
        scrap(vec2(x, y), n, t, 5.0 + 3.0 * chance(n, 0.9), colors[n % 4]);
    }
}

/// Paper and streamers shot from `from` toward `way`, which is how far they get.
pub(crate) fn cannon(from: Vec2, way: Vec2, t: f32, colors: [Color; 4]) {
    if !(0.0..5.0).contains(&t) {
        return;
    }
    for n in 0..70 {
        let spread = Vec2::from_angle((chance(n, 1.3) - 0.5) * 0.9);
        let push = spread.rotate(way) * (0.35 + 0.75 * chance(n, 2.1));
        // Air stops it, then it drifts down.
        let gone = 1.0 - (-3.2 * t).exp();
        let at = from + push * gone + vec2((t * 3.0 + n as f32).sin() * 14.0, 60.0 * t * t);
        if at.y > H + 20.0 {
            continue;
        }
        let color = colors[n % 4];
        if n % 9 == 0 {
            // A streamer, curling.
            let curl = |k: f32| {
                at + vec2(
                    k * 9.0,
                    (k * 0.9 + t * 6.0).sin() * 9.0 - k * 5.0 * way.y.signum(),
                )
            };
            for k in 0..9 {
                let (a, b) = (curl(k as f32), curl(k as f32 + 1.0));
                draw_line(a.x, a.y, b.x, b.y, 5.0, color);
            }
        } else {
            scrap(at, n, t, 6.0, color);
        }
    }
}

pub(crate) fn rain(t: f32, count: usize, color: Color) {
    for n in 0..count {
        let speed = 900.0 + 500.0 * chance(n, 0.4);
        let y = (chance(n, 0.8) * 900.0 + t * speed) % (H + 80.0) - 40.0;
        let x = chance(n, 0.2) * (W + 200.0) - y * 0.12;
        let long = 16.0 + 16.0 * chance(n, 0.6);
        draw_line(x, y, x - long * 0.12, y + long, 2.0, color);
    }
}

/// Rows of supporters, moving, up to `top`.
pub(crate) fn crowd(top: f32, bottom: f32, t: f32, lively: f32, colors: [Color; 3]) {
    let rows = ((bottom - top) / 30.0) as usize + 1;
    for row in 0..rows {
        let y = top + row as f32 * 30.0;
        // From dark at the back to lighter in front.
        let near = row as f32 / rows as f32;
        for n in 0..74 {
            let id = row * 79 + n;
            let hop = (t * 6.0 + chance(id, 0.5) * 5.0).sin().max(0.0) * 9.0 * lively;
            let x = -460.0 + n as f32 * 30.0 + (row % 2) as f32 * 15.0;
            let color = mix(BASE, colors[id % 3], 0.25 + 0.35 * near);
            draw_rectangle(x - 9.0, y - hop + 5.0, 18.0, 24.0, color);
            let skin = [0xe0b48f, 0xa9744f, 0x6d4630][(id / 3) % 3];
            let skin = mix(BASE, Color::from_hex(skin), 0.3 + 0.4 * near);
            draw_poly(x, y - hop, 8, 7.5, 0.0, skin);
        }
    }
}

/// Bursts of light in the sky.
pub(crate) fn fireworks(t: f32, colors: [Color; 4]) {
    for n in 0..9 {
        let start = n as f32 * 0.42;
        let round = (t - start) / 3.4;
        if round < 0.0 {
            continue;
        }
        let (turn, age) = (round.floor(), round.fract() * 3.4);
        let id = n + turn as usize * 11;
        let at = vec2(
            120.0 + chance(id, 0.7) * 1040.0,
            90.0 + chance(id, 0.2) * 230.0,
        );
        let color = colors[id % 4];
        if age < 0.5 {
            // On its way up.
            let y = H + (at.y - H) * ease(age / 0.5);
            draw_line(at.x, y, at.x, y + 34.0, 4.0, fade(color, 0.8));
            continue;
        }
        let open = (age - 0.5) / 1.6;
        if open > 1.0 {
            continue;
        }
        for spark in 0..26 {
            let way = Vec2::from_angle(spark as f32 * TAU / 26.0);
            let far = (100.0 + 70.0 * chance(spark, 0.4)) * ease(open);
            let p = at + way * far + vec2(0.0, 70.0 * open * open);
            let tail = p - way * 16.0 * (1.0 - open);
            let color = fade(color, 1.0 - open);
            draw_line(tail.x, tail.y, p.x, p.y, 7.0, color);
            disc(p.x, p.y, 5.0, fade(WHITE, 1.0 - open));
            // A smaller ring inside, a little behind.
            let p = at + way * far * 0.52 + vec2(0.0, 70.0 * open * open);
            disc(p.x, p.y, 4.5, fade(colors[(id + 1) % 4], 1.0 - open));
        }
    }
}

/// The match ball, as large as a scene needs it.
pub(crate) fn football(at: Vec2, r: f32, turn: f32) {
    balls::draw_yours(at, r, turn);
}

/// How to get on, low in the corner.
pub(crate) fn hint(text: &str, seen: f32) {
    let size = 18.0;
    let w = text_width(text, size) + 24.0;
    plate(
        W - w - 14.0,
        H - 46.0,
        w,
        32.0,
        8.0,
        fade(BASE, 0.75 * seen),
    );
    draw_text(text, W - w - 2.0, H - 24.0, size, fade(ACCENT, seen));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dances_differ_and_nobody_leaves_their_place() {
        let at = |kind: usize, t: f32| happy(kind, t, 0);
        for kind in 0..DANCES {
            for step in 0..200 {
                let pose = at(kind, step as f32 * 0.03);
                assert!(pose.shift.length() < 2.5, "dance {kind}");
            }
            for other in 0..kind {
                let apart = (0..40).any(|step| {
                    let t = step as f32 * 0.07;
                    let (a, b) = (at(kind, t), at(other, t));
                    (a.shift - b.shift).length() + (a.lean - b.lean).abs() > 0.2
                });
                assert!(apart, "{kind} and {other} look the same");
            }
        }
    }
}
