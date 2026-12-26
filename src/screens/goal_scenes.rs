//! Ten ways to celebrate a goal. Each draws one moment of itself from a `Show`.
use crate::celebration::{Scene, name_card};
use crate::pen::{mix, placed};
use crate::record::{Record, rating_of};
use crate::render::{draw_role_badge, stat_list};
use crate::squad::archetype;
use crate::stage::*;
use crate::ui::{
    ACCENT, INK, TEXT, cover, draw_centered, draw_right, draw_text, fade, text_width, wrapped,
};
use crate::*;
use std::f32::consts::{PI, TAU};

pub(crate) const ALL: &[Scene] = &[
    (card, 0.22),
    (manga, 0.22),
    (big_screen, 0.34),
    (front_page, 0.50),
    (foil_card, 0.80),
    (landing, HIT),
    (pop_art, 0.50),
    (lift_off, 0.20),
    (high_score, 0.12),
    (concert, 0.20),
];

// When the hero reaches the ground.
const HIT: f32 = 0.52;

const NIGHT: Color = Color::new(0.03, 0.05, 0.10, 1.0);

fn card(s: &Show) {
    name_card(s, false);
    let gone = s.out * s.out * 900.0;
    for (n, i) in s.mates.iter().enumerate() {
        let since = s.t - 0.35 - n as f32 * 0.08;
        let at = vec2(
            110.0 + n as f32 * 128.0 - gone,
            250.0 - 420.0 * (1.0 - arrive(since / 0.35)),
        );
        s.dancer(*i, at, 36.0);
        if n % 3 == 0 {
            s.says(n / 3, at - vec2(0.0, 44.0), 22.0);
        }
    }
}

// Three panels of a comic, slammed down one after another.
fn manga(s: &Show) {
    s.backdrop(fade(INK, 0.55));
    let page = Color::from_hex(0xf7f4ec);
    // The big one: the scorer's face with everything rushing past.
    let x = -1500.0 * (1.0 - ease(s.t / 0.22));
    quad(
        [
            vec2(x - 2000.0, -900.0),
            vec2(x + 980.0, -900.0),
            vec2(x + 480.0, 1600.0),
            vec2(x - 2000.0, 1600.0),
        ],
        page,
    );
    let face = vec2(x + 330.0, 400.0);
    for n in 0..64 {
        let a = n as f32 * TAU / 64.0 + 0.05 * chance(n, (s.t * 14.0).floor());
        let way = Vec2::from_angle(a);
        // As far as the panel goes on this side.
        let edge = x + 780.0 - (face.y + way.y * 200.0) * 0.2 - 20.0;
        let far = if way.x > 0.05 {
            ((edge - face.x) / way.x).min(1100.0)
        } else {
            1100.0
        };
        let near = 235.0 + 60.0 * chance(n, 0.3 + (s.t * 14.0).floor());
        if far > near {
            let side = way.perp() * (5.0 + 9.0 * chance(n, 0.7)) * far / 700.0;
            let end = face + way * far;
            draw_triangle(face + way * near, end + side, end - side, INK);
        }
    }
    let pop = 1.0 + 0.25 * (1.0 - ease((s.t - 0.1) / 0.3)) + 0.01 * (s.t * 9.0).sin();
    disc(face.x, face.y, 214.0 * pop, page);
    disc(face.x, face.y, 200.0 * pop, s.color);
    let lean = 0.10 * (s.t * 3.0).sin();
    let proud = Pose {
        shift: Vec2::ZERO,
        lean,
        stretch: Vec2::splat(pop),
    };
    figure(s.player(s.star), face - vec2(0.0, 16.0), 146.0, proud);
    let size = fit(&s.name, 520.0, 120.0);
    let name = arrive((s.t - 0.30) / 0.25);
    if name > 0.0 {
        let at = vec2(x + 340.0, 716.0);
        poster(&s.name, at, size * name.max(0.1), WHITE, INK);
        draw_rectangle(x + 24.0, 24.0, 250.0, 56.0, INK);
        draw_text(&s.small, x + 42.0, 62.0, fit(&s.small, 126.0, 30.0), WHITE);
        draw_right(&s.score, x + 258.0, 64.0, 34.0, ACCENT);
    }

    // Top right: the net, and what it sounds like.
    let y = -1100.0 * (1.0 - ease((s.t - 0.28) / 0.22));
    quad(
        [
            vec2(980.0, y - 900.0),
            vec2(3300.0, y - 900.0),
            vec2(3300.0, y + 700.0),
            vec2(705.0, y + 366.0),
        ],
        s.deep,
    );
    draw_triangle(
        vec2(780.0, y),
        vec2(980.0, y - 900.0),
        vec2(705.0, y + 366.0),
        s.deep,
    );
    let hit = vec2(1060.0, y + 190.0);
    let push = 60.0 * (1.0 - (-(s.t - 0.45).max(0.0) * 5.0).exp());
    let knot = |c: f32, r: f32| {
        let at = vec2(830.0 + c * 40.0, y - 20.0 + r * 40.0);
        let gap = at - hit;
        at + nrm_or(gap) * push * (-gap.length() / 110.0).exp()
    };
    let cord = fade(WHITE, 0.55);
    for r in 0..11 {
        for c in 0..13 {
            let (c, r) = (c as f32, r as f32);
            // Not over the panel below.
            if knot(c, r).y > y + 366.0 + (knot(c, r).x - 705.0) * 0.128 - 40.0 {
                continue;
            }
            let (a, b, d) = (knot(c, r), knot(c + 1.0, r), knot(c, r + 1.0));
            draw_line(a.x, a.y, b.x, b.y, 3.0, cord);
            draw_line(a.x, a.y, d.x, d.y, 3.0, cord);
        }
    }
    football(hit, 58.0, s.t * 2.0);
    let word = arrive((s.t - 0.50) / 0.2);
    if word > 0.0 {
        placed(vec2(1000.0, y + 90.0), -0.12, Vec2::splat(word), || {
            poster("SWOOSH", Vec2::ZERO, 88.0, ACCENT, INK);
        });
    }

    // Bottom right: the others.
    let x = 1500.0 * (1.0 - ease((s.t - 0.55) / 0.22));
    let under = mix(s.color, WHITE, 0.72);
    quad(
        [
            vec2(x + 705.0, 366.0),
            vec2(x + 3300.0, 700.0),
            vec2(x + 3300.0, 1700.0),
            vec2(x + 458.0, 1700.0),
        ],
        under,
    );
    for n in 0..70 {
        // Dots that get smaller upward.
        let (c, r) = ((n % 14) as f32, (n / 14) as f32);
        let at = vec2(x + 660.0 + c * 48.0 + (r % 2.0) * 24.0, 790.0 - r * 34.0);
        disc(at.x, at.y, 13.0 - r * 2.4, fade(s.color, 0.45));
    }
    for (n, i) in s.mates.iter().enumerate() {
        let at = vec2(x + 765.0 + n as f32 * 138.0, 690.0);
        s.dancer(*i, at, 42.0);
        if n % 3 == 1 {
            s.says(n / 3, at - vec2(0.0, 56.0), 23.0);
        }
    }
    if s.t > 0.5 {
        // The gaps between the panels.
        for (width, color) in [(26.0, INK), (16.0, page)] {
            draw_line(960.0, -900.0, 460.0, 1600.0, width, color);
            if s.t > 0.77 {
                draw_line(705.0, 366.0, 3300.0, 700.0, width, color);
            }
        }
        draw_line(960.0, -900.0, 460.0, 1600.0, 16.0, page);
    }
}

fn nrm_or(v: Vec2) -> Vec2 {
    v.normalize_or_zero()
}

// The screen over the stand, with a board of lights running below it.
fn big_screen(s: &Show) {
    s.backdrop(NIGHT);
    let warm = mix(s.color, WHITE, 0.25);
    crowd(60.0, 560.0, s.t, 1.0, [s.color, WHITE, warm]);
    for side in [-1.0_f32, 1.0] {
        let lamp = vec2(W * 0.5 + side * 560.0, 80.0);
        for beam in 0..3 {
            let a = PI * 0.5 + side * (0.35 + beam as f32 * 0.22) + 0.07 * (s.t * 1.4).sin();
            let end = lamp + Vec2::from_angle(a) * 1000.0;
            let wide = Vec2::from_angle(a).perp() * 90.0;
            draw_triangle(lamp, end + wide, end - wide, fade(WHITE, 0.05));
        }
        draw_rectangle(lamp.x - 7.0, 90.0, 14.0, 500.0, INK);
        plate(lamp.x - 62.0, 34.0, 124.0, 74.0, 6.0, INK);
        for n in 0..8 {
            let at = lamp + vec2((n % 4) as f32 * 28.0 - 42.0, (n / 4) as f32 * 30.0 - 24.0);
            disc(at.x, at.y, 11.0, Color::from_hex(0xfffbe0));
        }
    }
    let drop = -640.0 * (1.0 - arrive(s.t / 0.4));
    let (x, y, w, h) = (240.0, 100.0 + drop, 800.0, 420.0);
    plate(x - 18.0, y - 18.0, w + 36.0, h + 36.0, 12.0, INK);
    let turn = s.t - 0.35;
    let calls = turn < 1.25;
    if calls {
        let on = (turn * 7.0).fract() < 0.5;
        let (back, ink) = if on { (s.color, INK) } else { (INK, s.color) };
        draw_rectangle(x, y, w, h, back);
        let word = if s.small == "Own goal" {
            "OWN GOAL"
        } else {
            "GOAL"
        };
        let size = fit(word, w - 70.0, 300.0);
        draw_centered(word, x + w * 0.5, y + h * 0.5 + size * 0.35, size, ink);
    } else {
        draw_rectangle(x, y, w, h, s.deep);
        for n in 0..9 {
            let at = x + ((n as f32 * 100.0 + s.t * 60.0) % 900.0) - 90.0;
            let (a, b) = (at.max(x), (at + 40.0).min(x + w));
            if b > a {
                draw_rectangle(a, y, b - a, h, fade(s.color, 0.22));
            }
        }
        s.dancer(s.star, vec2(x + 190.0, y + 200.0), 104.0);
        let size = fit(&s.name, 400.0, 110.0);
        draw_text(&s.small, x + 372.0, y + 100.0, 36.0, warm);
        draw_text(&s.name, x + 368.0, y + 110.0 + size * 0.85, size, WHITE);
        let line = fit(&s.below, 400.0, 26.0);
        draw_text(&s.below, x + 372.0, y + 160.0 + size * 0.85, line, TEXT);
        draw_text(&s.score, x + 368.0, y + h - 40.0, 92.0, ACCENT);
    }
    // One lamp next to the other.
    for n in 0..80 {
        let at = x + n as f32 * 10.0;
        draw_rectangle(at, y, 2.0, h, fade(BLACK, 0.34));
    }
    for n in 0..42 {
        let at = y + n as f32 * 10.0;
        draw_rectangle(x, at, w, 2.0, fade(BLACK, 0.34));
    }
    // The board.
    draw_rectangle(-900.0, 560.0, W + 1800.0, 62.0, INK);
    let text = if s.line(1).is_empty() {
        s.name.to_uppercase()
    } else {
        s.line(1).to_owned()
    };
    let long = text_width(&text, 40.0) + 90.0;
    let mut at = -900.0 - (s.t * 190.0) % long;
    while at < W + 900.0 {
        draw_text(&text, at, 605.0, 40.0, ACCENT);
        at += long;
    }
    // Grass, and the ones who did it.
    draw_rectangle(-900.0, 622.0, W + 1800.0, 900.0, Color::from_hex(0x1f5a3a));
    draw_rectangle(-900.0, 622.0, W + 1800.0, 5.0, fade(WHITE, 0.6));
    for (n, i) in s.mates.iter().enumerate() {
        let at = vec2(250.0 + n as f32 * 260.0, 716.0);
        oval(at.x, at.y + 52.0, 42.0, 9.0, 0.0, fade(BLACK, 0.3));
        s.dancer(*i, at, 40.0);
        if n % 3 == 0 {
            s.says(n / 3 * 2, at - vec2(0.0, 52.0), 24.0);
        }
    }
    confetti(paper(s.color), s.t, 60);
    flash(s.t - 0.34, 0.5);
}

/// A front page round 0, 0, 600 wide and 740 tall.
pub(crate) fn newspaper(
    s: &Show,
    [headline, quote, under]: [&str; 3],
    tint: Color,
    photo: impl FnOnce(Vec2),
) {
    let sheet = Color::from_hex(0xf0e8d6);
    let ink = Color::from_hex(0x211d19);
    let faint = Color::from_hex(0xb9ae98);
    draw_rectangle(-292.0, -358.0, 600.0, 740.0, fade(BLACK, 0.35));
    draw_rectangle(-300.0, -370.0, 600.0, 740.0, sheet);
    draw_centered("The Daily Kick", 0.0, -304.0, 64.0, ink);
    draw_rectangle(-272.0, -286.0, 544.0, 3.0, ink);
    draw_text("Late edition", -270.0, -262.0, 18.0, ink);
    let day = s.game.round();
    draw_centered(&day, 0.0, -262.0, 18.0, ink);
    draw_right("Price: a pie", 270.0, -262.0, 18.0, ink);
    draw_rectangle(-272.0, -252.0, 544.0, 2.0, ink);
    let size = fit(headline, 544.0, 104.0);
    draw_centered(headline, 0.0, -244.0 + size * 0.84, size, ink);
    let top = -226.0 + size * 0.86;
    // The picture, in dots.
    draw_rectangle(-272.0, top, 344.0, 270.0, tint);
    for n in 0..150 {
        let at = vec2(
            -262.0 + (n % 15) as f32 * 23.0,
            top + 12.0 + (n / 15) as f32 * 27.0,
        );
        disc(
            at.x,
            at.y,
            2.0 + 6.0 * (n / 15) as f32 / 10.0,
            fade(ink, 0.16),
        );
    }
    photo(vec2(-100.0, top + 122.0));
    let caption = fit(under, 344.0, 18.0);
    draw_text(under, -272.0, top + 292.0, caption, ink);
    // The score in its own box, then a column nobody reads.
    draw_rectangle(92.0, top, 180.0, 104.0, ink);
    draw_centered("Score", 182.0, top + 28.0, 18.0, sheet);
    draw_centered(&s.score, 182.0, top + 82.0, 54.0, sheet);
    let text = |x: f32, y: f32, w: f32, rows: usize| {
        for row in 0..rows {
            let last = if row + 1 == rows { 0.55 } else { 1.0 };
            let w = w * last * (0.92 + 0.08 * chance(row, x));
            draw_rectangle(x, y + row as f32 * 13.0, w, 6.0, faint);
        }
    };
    text(92.0, top + 120.0, 180.0, 13);
    let mut y = top + 346.0;
    if !quote.is_empty() {
        let quote = format!("\"{quote}\"");
        for line in wrapped(&quote, 520.0, 34.0) {
            draw_centered(&line, 0.0, y, 34.0, ink);
            y += 40.0;
        }
    }
    let rows = ((344.0 - y) / 13.0).max(0.0) as usize;
    for column in 0..3 {
        text(-272.0 + column as f32 * 188.0, y - 8.0, 168.0, rows);
    }
}

fn table_top(s: &Show, wood: Color) {
    s.backdrop(wood);
    for n in 0..14 {
        let y = n as f32 * 62.0 - 20.0;
        let line = fade(BLACK, 0.22 * s.seen());
        draw_rectangle(-900.0, y, W + 1800.0, 3.0, line);
        let x = chance(n, 0.5) * W;
        draw_rectangle(x, y, 3.0, 62.0, line);
        oval(x + 200.0, y + 30.0, 34.0, 7.0, 0.0, fade(BLACK, 0.10));
    }
}

fn front_page(s: &Show) {
    table_top(s, Color::from_hex(0x5a3b26));
    let come = ease(s.t / 0.55);
    let headline = if s.small == "Own goal" {
        "WRONG NET".to_owned()
    } else {
        let name = s.name.to_uppercase();
        match s.player(s.star).record.goals {
            2 => format!("{name} AGAIN"),
            g if g >= 3 => format!("STOP {name}"),
            _ => format!("{name} DOES IT"),
        }
    };
    placed(
        vec2(W * 0.5, 408.0),
        -0.05 + (1.0 - come) * 11.0,
        Vec2::splat(come.max(0.02)),
        || {
            newspaper(
                s,
                [&headline, s.line(0), &s.below],
                mix(s.color, WHITE, 0.35),
                |at| {
                    let proud = Pose {
                        shift: Vec2::ZERO,
                        lean: 0.06 * (s.t * 2.0).sin(),
                        stretch: Vec2::ONE,
                    };
                    figure(s.player(s.star), at + vec2(0.0, 42.0), 72.0, proud);
                },
            );
        },
    );
    for (n, i) in s.mates.iter().enumerate() {
        let since = (s.t - 0.6 - n as f32 * 0.1) / 0.4;
        let left = n < 2;
        let out = (1.0 - arrive(since)) * 420.0 * if left { -1.0 } else { 1.0 };
        let at = vec2(
            [110.0, 236.0, 1044.0, 1170.0][n] + out,
            [360.0, 640.0, 640.0, 360.0][n],
        );
        s.dancer(*i, at, 50.0);
        if n % 2 == 0 {
            s.says(1 + n / 2, at - vec2(0.0, 62.0), 23.0);
        }
    }
    for n in 0..4 {
        // Photographers.
        let at = 0.75 + n as f32 * 0.55;
        let light = 1.0 - (s.t - at).abs() / 0.12;
        if light > 0.0 {
            let x = [60.0, 1220.0, 120.0, 1160.0][n];
            spikes(
                vec2(x, 70.0 + 50.0 * (n / 2) as f32),
                Vec2::splat(120.0 * light),
                9,
                0.3,
                s.t,
                WHITE,
            );
        }
    }
    flash(s.t - 0.75, 0.35);
}

// The rarest one in the packet.
fn foil_card(s: &Show) {
    s.backdrop(s.deep);
    let shown = fade(s.color, 0.28 * s.seen());
    rays(vec2(W * 0.5, 410.0), s.t * 0.25, 14, shown);
    rays(vec2(W * 0.5, 410.0), -s.t * 0.16, 9, fade(WHITE, 0.05));
    let p = s.player(s.star);
    let turn = (1.0 - ease(s.t / 0.95)) * PI * 4.0;
    let tilt = 0.05 * (s.t * 1.7).sin();
    let flat = turn.cos() * (1.0 - 0.06 * (s.t * 1.3).sin().abs());
    let come = ease(s.t / 0.5);
    let at = vec2(W * 0.5, 420.0 + 700.0 * (1.0 - come));
    placed(at, tilt, vec2(flat.abs().max(0.02), 1.0), || {
        plate(-182.0, -262.0, 376.0, 540.0, 24.0, fade(BLACK, 0.4));
        plate(
            -188.0,
            -270.0,
            376.0,
            540.0,
            24.0,
            Color::from_hex(0xf3e2a0),
        );
        plate(-178.0, -260.0, 356.0, 520.0, 16.0, s.deep);
        // The foil: every colour, moving as the card turns.
        for n in 0..375 {
            let (c, r) = ((n % 15) as f32, (n / 15) as f32);
            let hue = (c * 0.05 + r * 0.03 + s.t * 0.22 + tilt * 3.0).fract();
            let shine = ((c + r) * 0.33 - s.t * 2.6).sin().max(0.0).powi(4);
            let foil = macroquad::color::hsl_to_rgb(hue, 0.85, 0.62);
            let color = mix(mix(s.color, foil, 0.30), WHITE, 0.55 * shine);
            draw_rectangle(-165.0 + c * 22.0, -248.0 + r * 19.84, 22.4, 20.2, color);
        }
        if flat < 0.0 {
            // The back.
            football(Vec2::ZERO, 96.0, 0.4);
            return;
        }
        let ink = INK;
        let rating = format!("{:.0}", rating_of(s.game, s.star) * 10.0);
        draw_centered(&rating, -122.0, -178.0, 72.0, ink);
        draw_role_badge(p.role, vec2(-122.0, -146.0), 17.0);
        draw_centered("Goals", -122.0, -88.0, 18.0, ink);
        draw_centered(&p.record.goals.to_string(), -122.0, -50.0, 44.0, ink);
        figure(p, vec2(36.0, -124.0), 82.0, happy(1, s.t * 0.45, 0));
        plate(-166.0, 18.0, 332.0, 60.0, 8.0, ink);
        let size = fit(&s.name, 306.0, 46.0);
        draw_centered(&s.name, 0.0, 48.0 + size * 0.35, size, WHITE);
        plate(-166.0, 86.0, 332.0, 158.0, 8.0, fade(WHITE, 0.82));
        for (n, (_, name, value)) in stat_list(p).into_iter().enumerate() {
            let x = -150.0 + (n % 2) as f32 * 160.0;
            let y = 114.0 + (n / 2) as f32 * 28.0;
            draw_text(name, x, y, 19.0, ink);
            draw_right(&format!("{:.0}", value * 10.0), x + 140.0, y, 21.0, ink);
        }
    });
    if s.t > 0.8 {
        for n in 0..12 {
            // Glints round the card.
            let phase = (s.t * 0.9 + chance(n, 0.3)).fract();
            let a = chance(n + (s.t * 0.9 + chance(n, 0.3)) as usize * 13, 0.8) * TAU;
            let at = vec2(W * 0.5, 420.0) + Vec2::from_angle(a) * vec2(235.0, 310.0);
            let size = 26.0 * (phase * PI).sin();
            spikes(at, Vec2::splat(size), 4, 0.16, 0.0, WHITE);
        }
    }
    let word = if s.small == "Goal" {
        archetype(p.role).name.to_owned() + ", one of one"
    } else {
        s.small.clone()
    };
    let title = arrive((s.t - 0.7) / 0.3);
    if title > 0.0 {
        let at = vec2(W * 0.5, 92.0);
        poster(
            &word,
            at,
            fit(&word, 900.0, 62.0) * title.max(0.1),
            WHITE,
            INK,
        );
    }
    for (n, i) in s.mates.iter().enumerate() {
        let rise = 500.0 * (1.0 - arrive((s.t - 0.5 - n as f32 * 0.1) / 0.4));
        let at = vec2(
            [130.0, 318.0, 962.0, 1150.0][n],
            [520.0, 640.0, 640.0, 520.0][n] + rise,
        );
        s.dancer(*i, at, 52.0);
        if n % 3 == 0 {
            s.says(n / 3, at - vec2(0.0, 66.0), 25.0);
        }
    }
    confetti(paper(s.color), s.t - 0.6, 50);
}

fn skyline(base: f32, seed: f32, drift: f32, wall: Color, light: Color) {
    let mut x = -420.0 - drift;
    let mut n = 0;
    while x < W + 420.0 {
        let w = 70.0 + 80.0 * chance(n, seed);
        let h = 120.0 + 260.0 * chance(n, seed + 0.4);
        draw_rectangle(x, base - h, w, h + 6.0, wall);
        if chance(n, seed + 0.9) > 0.6 {
            draw_rectangle(x + w * 0.5 - 2.0, base - h - 44.0, 4.0, 46.0, wall);
        }
        let (columns, rows) = ((w / 24.0) as usize, (h / 34.0) as usize);
        for k in 0..columns * rows {
            if chance(k + n * 97, seed + 0.2) > 0.62 {
                let at = vec2(
                    x + 12.0 + (k % columns) as f32 * 24.0,
                    base - h + 14.0 + (k / columns) as f32 * 34.0,
                );
                draw_rectangle(at.x, at.y, 11.0, 15.0, light);
            }
        }
        x += w + 5.0;
        n += 1;
    }
}

// Down from the sky, on one knee, into the middle of the road.
fn landing(s: &Show) {
    s.backdrop(Color::from_hex(0x141b3c));
    let since = s.t - HIT;
    let jolt = shake(since, 20.0);
    let moon = vec2(1010.0, 170.0);
    disc(moon.x, moon.y, 118.0, fade(WHITE, 0.07));
    disc(moon.x, moon.y, 92.0, Color::from_hex(0xf4efd2));
    let far = Color::from_hex(0x232e5c);
    skyline(
        660.0 + jolt.y * 0.5,
        0.31,
        0.0,
        far,
        Color::from_hex(0x55649c),
    );
    let close = Color::from_hex(0x0e1430);
    skyline(700.0 + jolt.y, 0.73, 40.0, close, Color::from_hex(0xf0c766));
    let road = 640.0 + jolt.y;
    draw_rectangle(-900.0, road, W + 1800.0, 900.0, Color::from_hex(0x2b2f3f));
    draw_rectangle(-900.0, road, W + 1800.0, 7.0, Color::from_hex(0x474d63));
    let spot = vec2(W * 0.5, 690.0 + jolt.y);
    if since > 0.0 {
        // The hole and its cracks.
        for n in 0..13 {
            let a = n as f32 * TAU / 13.0 + 0.3 * chance(n, 0.2);
            let mut from = spot;
            let long = (130.0 + 220.0 * chance(n, 0.6)) * ease(since / 0.12);
            for step in 1..=4 {
                let bend = a + (chance(n * 5 + step, 0.9) - 0.5) * 0.9;
                let to = from + Vec2::from_angle(bend) * vec2(1.0, 0.34) * long * 0.25;
                draw_line(from.x, from.y, to.x, to.y, 9.0 - step as f32 * 1.8, INK);
                from = to;
            }
        }
        oval(spot.x, spot.y, 150.0, 40.0, 0.0, INK);
        let ring = since / 0.55;
        if ring < 1.0 {
            for grow in [0.0, 26.0] {
                let far = 130.0 + 760.0 * ease(ring) + grow;
                hoop(
                    spot.x,
                    spot.y,
                    far,
                    far * 0.3,
                    0.0,
                    9.0,
                    fade(WHITE, 0.7 * (1.0 - ring)),
                );
            }
        }
    }
    for (n, i) in s.mates.iter().enumerate() {
        // The landing throws them up.
        let up = (since * 1.7 - n as f32 * 0.05).clamp(0.0, 1.0);
        let at = vec2(
            [120.0, 290.0, 990.0, 1160.0][n],
            676.0 - 210.0 * (up * PI).sin(),
        );
        oval(at.x, 740.0, 50.0, 11.0, 0.0, fade(BLACK, 0.35));
        s.dancer(*i, at, 48.0);
        if n % 3 == 0 {
            s.says(1 + n / 3, at - vec2(0.0, 62.0), 23.0);
        }
    }
    let fall = ((s.t - 0.12) / (HIT - 0.12)).clamp(0.0, 1.0);
    let y = -260.0 + 830.0 * fall * fall + jolt.y;
    let squash = if since > 0.0 {
        0.24 * (-since * 7.0).exp() * (since * 22.0).cos()
    } else {
        -0.12
    };
    let hero = vec2(W * 0.5, y);
    // The cape goes up on the way down, then waves.
    let red = if s.color.r > 0.6 && s.color.g < 0.45 {
        ACCENT
    } else {
        Color::from_hex(0xd8343c)
    };
    let lift = if since > 0.0 {
        (-since * 4.0).exp()
    } else {
        1.0
    };
    let hem = |k: f32| {
        let wave = (s.t * 5.0 + k * 1.3).sin() * 13.0;
        let wide = k * (96.0 - 40.0 * lift);
        hero + vec2(wide + wave * 0.5, 128.0 - 380.0 * lift + wave + k * 4.0)
    };
    for k in 0..6 {
        let (a, b) = (k as f32 / 3.0 - 1.0, (k as f32 + 1.0) / 3.0 - 1.0);
        let top = |k: f32| hero + vec2(k * 74.0, -30.0);
        let shade = if k % 2 == 0 {
            red
        } else {
            mix(red, BLACK, 0.18)
        };
        quad([top(a), top(b), hem(b * 1.7), hem(a * 1.7)], shade);
    }
    let pose = Pose {
        shift: Vec2::ZERO,
        lean: 0.0,
        stretch: vec2(1.0 + squash, 1.0 - squash),
    };
    figure(s.player(s.star), hero, 98.0, pose);
    if since > 0.0 {
        for n in 0..16 {
            // Dust.
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let far = (110.0 + 330.0 * chance(n, 0.4)) * ease(since / 1.1);
            let size = (22.0 + 26.0 * chance(n, 0.8)) * (1.0 - since / 1.3).max(0.0);
            let at = spot + vec2(side * far, -18.0 - 60.0 * chance(n, 0.1) * since);
            disc(at.x, at.y, size, fade(Color::from_hex(0x8d90a6), 0.55));
        }
    }
    let name = arrive((s.t - 0.85) / 0.3);
    if name > 0.0 {
        let size = fit(&s.name, 760.0, 170.0);
        poster(
            &s.name,
            vec2(430.0, 176.0),
            size * name.max(0.1),
            WHITE,
            INK,
        );
        let below = format!("{}   {}", s.below, s.score);
        poster(
            &below,
            vec2(430.0, 232.0),
            30.0,
            mix(s.color, WHITE, 0.45),
            INK,
        );
    }
    s.says(0, hero - vec2(0.0, 118.0), 27.0);
    flash(since, 0.7);
}

// The whole team as a wall of prints.
fn pop_art(s: &Show) {
    s.backdrop(INK);
    let base = s.color;
    let turned = Color::new(
        1.0 - base.r * 0.7,
        1.0 - base.g * 0.7,
        1.0 - base.b * 0.7,
        1.0,
    );
    let loud = [
        base,
        Color::from_hex(0xffd23f),
        turned,
        Color::from_hex(0xff5d8f),
        Color::from_hex(0x3ec6c1),
        mix(base, WHITE, 0.55),
        Color::from_hex(0xff8a3d),
        Color::from_hex(0x6a5af9),
    ];
    let beat = (s.t * 2.2).floor() as usize;
    for n in 0..8 {
        let pop = arrive((s.t - n as f32 * 0.055) / 0.25);
        if pop <= 0.0 {
            continue;
        }
        let at = vec2(
            160.0 + (n % 4) as f32 * 320.0,
            200.0 + (n / 4) as f32 * 400.0,
        );
        let back = loud[(n + beat) % 8];
        let (w, h) = (316.0 * pop, 396.0 * pop);
        draw_rectangle(at.x - w * 0.5, at.y - h * 0.5, w, h, back);
        for dot in 0..40 {
            let (c, r) = ((dot % 10) as f32, (dot / 10) as f32);
            let spot = at + vec2(-144.0 + c * 32.0, 184.0 - r * 30.0) * pop;
            disc(spot.x, spot.y, (12.0 - r * 2.7) * pop, mix(back, INK, 0.30));
        }
        // The scorer in every other one.
        let star = [0, 2, 5, 7].contains(&n);
        let who = if star { s.star } else { s.mates[(n / 2) % 4] };
        let y = if n < 4 { -8.0 } else { 34.0 };
        let pose = happy(s.game.party.dance + n, s.t, 0);
        let pose = Pose {
            shift: pose.shift * 0.42,
            ..pose
        };
        figure(s.player(who), at + vec2(0.0, y), 72.0 * pop, pose);
        if n == 1 || n == 3 {
            s.says(n / 2, at - vec2(0.0, 88.0), 24.0);
        }
    }
    let pop = arrive((s.t - 0.5) / 0.28);
    if pop > 0.0 {
        let at = vec2(W * 0.5, 402.0);
        let beat = 1.0 + 0.03 * (s.t * 13.8).sin();
        let wide = vec2(470.0, 128.0) * pop * beat;
        spikes(at + vec2(8.0, 10.0), wide * 1.05, 17, 0.80, 0.06, INK);
        spikes(at, wide * 1.04, 17, 0.80, 0.06, INK);
        spikes(at, wide, 17, 0.80, 0.06, WHITE);
        spikes(at, wide * 0.94, 17, 0.80, 0.06, ACCENT);
        let size = fit(&s.name, 560.0, 118.0) * pop.max(0.1);
        poster(&s.name, at + vec2(0.0, size * 0.36), size, WHITE, INK);
        plate(at.x - 150.0, at.y + 74.0, 300.0, 42.0, 6.0, INK);
        let size = fit(&s.small, 200.0, 24.0);
        draw_text(&s.small, at.x - 136.0, at.y + 103.0, size, WHITE);
        draw_right(&s.score, at.x + 138.0, at.y + 104.0, 27.0, ACCENT);
    }
    flash(s.t - 0.5, 0.45);
}

// Out of the ground, out of the country, out of the sky.
fn lift_off(s: &Show) {
    s.backdrop(Color::from_hex(0x070a1d));
    for n in 0..150 {
        let deep = 0.3 + 0.7 * chance(n, 0.4);
        let y = (chance(n, 0.8) * 860.0 + s.t * 420.0 * deep) % 860.0 - 30.0;
        let x = (chance(n, 0.1) * (W + 900.0) - s.t * 150.0 * deep).rem_euclid(W + 900.0) - 450.0;
        let long = 26.0 * deep * (1.0 - ease(s.t / 1.6)) + 2.5;
        draw_line(
            x,
            y,
            x + long * 0.36,
            y - long,
            2.6 * deep,
            fade(WHITE, deep),
        );
    }
    // The planet they come from, getting smaller, and the one they pass.
    let home = vec2(150.0 - s.t * 12.0, 860.0 + s.t * 26.0);
    disc(home.x, home.y, 330.0, fade(Color::from_hex(0x7ec8ff), 0.18));
    disc(home.x, home.y, 306.0, Color::from_hex(0x2f7fd0));
    for (x, y, r) in [
        (-110.0, -200.0, 74.0),
        (30.0, -150.0, 96.0),
        (150.0, -210.0, 48.0),
    ] {
        disc(home.x + x, home.y + y, r, Color::from_hex(0x4fae63));
    }
    let other = vec2(1130.0 - s.t * 16.0, 190.0 + s.t * 12.0);
    disc(other.x, other.y, 104.0, mix(s.color, WHITE, 0.15));
    for (y, h) in [(-52.0, 18.0), (-8.0, 26.0), (40.0, 14.0_f32)] {
        let half = (104.0_f32 * 104.0 - y * y).sqrt() - 4.0;
        draw_rectangle(
            other.x - half,
            other.y + y,
            half * 2.0,
            h,
            fade(s.deep, 0.35),
        );
    }
    hoop(
        other.x,
        other.y + 6.0,
        182.0,
        38.0,
        -14.0,
        13.0,
        mix(s.color, WHITE, 0.6),
    );
    for (n, i) in s.mates.iter().enumerate() {
        // Drifting along in helmets.
        let since = s.t - 0.5 - n as f32 * 0.12;
        let come = 900.0 * (1.0 - ease(since / 0.7));
        let bob = vec2(
            (s.t * 0.9 + n as f32).sin(),
            (s.t * 1.2 + n as f32 * 2.0).cos(),
        ) * 14.0;
        let at = vec2(
            [150.0, 330.0, 950.0, 1130.0][n],
            [330.0, 560.0, 610.0, 450.0][n] + come,
        ) + bob;
        let slow = Pose {
            shift: Vec2::ZERO,
            lean: 0.5 * (s.t * 0.8 + n as f32 * 1.7).sin(),
            stretch: Vec2::ONE,
        };
        figure(s.player(*i), at, 46.0, slow);
        disc(
            at.x,
            at.y - 4.0,
            64.0,
            fade(Color::from_hex(0xbfe6ff), 0.20),
        );
        ring(at.x, at.y - 4.0, 64.0, 5.0, fade(WHITE, 0.85));
        disc(at.x - 26.0, at.y - 34.0, 9.0, fade(WHITE, 0.7));
        if n % 3 == 0 {
            s.says(1 + n / 3, at - vec2(0.0, 70.0), 23.0);
        }
    }
    let go = ease(s.t / 0.9);
    let from = vec2(-260.0, 1100.0);
    let hover = vec2((s.t * 1.6).sin() * 9.0, (s.t * 2.3).sin() * 12.0);
    let ball = from + (vec2(640.0, 500.0) - from) * go + hover;
    let way = vec2(-0.55, 0.84);
    for (n, color) in [0xff5a2a_u32, 0xffa62b, 0xfff0b0].into_iter().enumerate() {
        let size = 62.0 - n as f32 * 17.0;
        let long = (330.0 - n as f32 * 84.0) * (1.0 + 0.10 * (s.t * 41.0 + n as f32).sin());
        let side = way.perp() * size;
        let color = Color::from_hex(color);
        let start = ball + way * 34.0;
        draw_triangle(start + side, start - side, start + way * long, color);
        for lick in [-0.55_f32, 0.55] {
            let tip =
                start + way * long * 0.72 + side * lick * 1.5 + side * 0.2 * (s.t * 33.0).sin();
            draw_triangle(start + side * lick * 1.8, start, tip, color);
        }
    }
    football(ball, 74.0, 0.4 + 0.1 * (s.t * 2.0).sin());
    let rider = Pose {
        shift: Vec2::ZERO,
        lean: 0.12 + 0.06 * (s.t * 5.0).sin(),
        stretch: Vec2::ONE,
    };
    figure(s.player(s.star), ball - vec2(-18.0, 146.0), 82.0, rider);
    s.says(0, ball - vec2(-18.0, 246.0), 27.0);
    let name = arrive((s.t - 0.9) / 0.35);
    if name > 0.0 {
        let size = fit(&s.name, 760.0, 118.0);
        poster(
            &s.name,
            vec2(W * 0.5, 716.0),
            size * name.max(0.1),
            WHITE,
            INK,
        );
        let below = if s.small == "Own goal" {
            "Lost, somewhere behind the wrong net"
        } else {
            "Has left the atmosphere"
        };
        let below = format!("{below}   {}", s.score);
        poster(
            &below,
            vec2(W * 0.5, 762.0),
            28.0,
            mix(s.color, WHITE, 0.5),
            INK,
        );
    }
}

/// The picture on an old screen: lines, and corners that are not quite there.
pub(crate) fn tube(seen: f32) {
    for n in 0..200 {
        draw_rectangle(
            -900.0,
            n as f32 * 4.0,
            W + 1800.0,
            1.6,
            fade(BLACK, 0.28 * seen),
        );
    }
}

fn high_score(s: &Show) {
    let green = Color::from_hex(0x63f07b);
    s.backdrop(Color::from_hex(0x060814));
    // The rest of the team marches along, one step at a time.
    let step = (s.t * 3.4).floor();
    let sway = [0.0, 1.0, 2.0, 3.0, 2.0, 1.0][step as usize % 6] * 26.0;
    for (n, i) in s.mates.iter().enumerate() {
        let at = vec2(700.0 + n as f32 * 136.0 + sway - 40.0, 136.0);
        s.dancer(*i, at, 38.0);
    }
    s.says(1, vec2(836.0 + sway - 40.0, 92.0), 20.0);
    // What they are being shot at with.
    let gun = 720.0 + 460.0 * (0.5 + 0.5 * (s.t * 1.3).sin());
    for shot in 0..3 {
        let up = (s.t * 0.9 + shot as f32 / 3.0).fract();
        let y = 720.0 - up * 480.0;
        if y > 238.0 {
            disc(gun, y, 7.0, fade(WHITE, 0.35));
        }
    }
    s.dancer(s.star, vec2(290.0, 214.0), 92.0);
    let size = fit(&s.name, 460.0, 84.0);
    draw_centered(&s.name, 290.0, 438.0, size, WHITE);
    draw_centered(&s.small, 290.0, 478.0, 30.0, mix(s.color, WHITE, 0.4));
    s.says(0, vec2(290.0, 104.0), 24.0);
    draw_centered("1UP", 290.0, 556.0, 30.0, Color::from_hex(0xff5d6c));
    draw_centered(&s.score, 290.0, 646.0, 96.0, WHITE);
    // The table, counting up.
    let points =
        |r: &Record| r.goals * 1000 + r.assists * 500 + r.passes_done * 50 + r.tackles * 100;
    let mut table: Vec<(usize, u32)> = (0..10).map(|i| (i, points(&s.player(i).record))).collect();
    for row in &mut table {
        if row.0 == s.star {
            row.1 += 10_000;
        }
    }
    table.sort_by_key(|(_, points)| std::cmp::Reverse(*points));
    draw_centered("HIGH SCORES", 910.0, 300.0, 58.0, ACCENT);
    for (n, (who, points)) in table.iter().take(6).enumerate() {
        let since = s.t - 0.35 - n as f32 * 0.12;
        if since < 0.0 {
            continue;
        }
        let y = 366.0 + n as f32 * 52.0;
        let you = *who == s.star;
        let blink = you && (s.t * 5.0).fract() < 0.4;
        let color = match (you, blink) {
            (_, true) => WHITE,
            (true, _) => ACCENT,
            _ => green,
        };
        draw_right(&format!("{}", n + 1), 664.0, y, 36.0, color);
        let name = s.player(*who).name.to_uppercase();
        draw_text(&name, 694.0, y, fit(&name, 300.0, 36.0), color);
        let shown = (*points as f32 * ease(since / 1.1)) as u32;
        draw_right(&format!("{shown:06}"), 1190.0, y, 36.0, color);
    }
    if (s.t * 1.8).fract() < 0.6 {
        draw_centered(
            "New high score",
            910.0,
            706.0,
            34.0,
            Color::from_hex(0xff5d6c),
        );
    }
    tube(s.seen());
    flash(s.t - 0.12, 0.35);
}

// Sold out, one night only.
fn concert(s: &Show) {
    s.backdrop(Color::from_hex(0x120b1e));
    let beat = (s.t * 7.4).sin().max(0.0);
    // The wall behind them dances too.
    for n in 0..32 {
        let tall = 60.0
            + 250.0
                * (s.t * (4.0 + 3.0 * chance(n, 0.3)) + n as f32 * 0.7)
                    .sin()
                    .abs();
        let x = 210.0 + n as f32 * 27.0;
        for k in 0..(tall / 20.0) as usize {
            let up = k as f32 / 15.0;
            let color = mix(s.color, WHITE, up * 0.5);
            draw_rectangle(x, 540.0 - k as f32 * 20.0, 22.0, 15.0, fade(color, 0.55));
        }
    }
    let lights = [
        s.color,
        ACCENT,
        mix(s.color, WHITE, 0.5),
        Color::from_hex(0xff5d8f),
    ];
    draw_rectangle(-900.0, 22.0, W + 1800.0, 20.0, Color::from_hex(0x2c2838));
    for n in 0..8 {
        let lamp = vec2(80.0 + n as f32 * 160.0, 48.0);
        let a = PI * 0.5 + 0.5 * (s.t * 1.8 + n as f32 * 0.9).sin();
        let end = lamp + Vec2::from_angle(a) * 900.0;
        let wide = Vec2::from_angle(a).perp() * 110.0;
        let on = 0.10 + 0.08 * ((s.t * 7.4 + n as f32).sin()).max(0.0);
        draw_triangle(lamp, end + wide, end - wide, fade(lights[n % 4], on));
        disc(lamp.x, lamp.y, 13.0, lights[n % 4]);
    }
    draw_rectangle(-900.0, 560.0, W + 1800.0, 90.0, Color::from_hex(0x2c2838));
    draw_rectangle(-900.0, 560.0, W + 1800.0, 6.0, Color::from_hex(0x5a5470));
    for side in [-1.0_f32, 1.0] {
        let x = W * 0.5 + side * 556.0;
        for n in 0..3 {
            let y = 180.0 + n as f32 * 128.0;
            plate(x - 72.0, y, 144.0, 124.0, 8.0, Color::from_hex(0x1c1826));
            let r = 44.0 + 6.0 * beat;
            disc(x, y + 62.0, r, Color::from_hex(0x3c364d));
            disc(x, y + 62.0, r * 0.45, Color::from_hex(0x15121d));
        }
    }
    // The band.
    let spots = [
        vec2(270.0, 486.0),
        vec2(426.0, 504.0),
        vec2(854.0, 504.0),
        vec2(1010.0, 486.0),
    ];
    for (n, i) in s.mates.iter().enumerate() {
        let at = spots[n];
        s.dancer(*i, at, 50.0);
        let steel = Color::from_hex(0xc9cede);
        if n == 0 {
            // Drums.
            for (x, r) in [(-52.0, 27.0), (52.0, 27.0), (0.0, 40.0)] {
                disc(at.x + x, at.y + 62.0, r, steel);
                disc(at.x + x, at.y + 62.0, r - 5.0, s.color);
            }
        } else if n == 3 {
            // Keys.
            plate(at.x - 84.0, at.y + 34.0, 168.0, 28.0, 5.0, WHITE);
            for key in 0..11 {
                draw_rectangle(at.x - 74.0 + key as f32 * 14.0, at.y + 34.0, 7.0, 17.0, INK);
            }
        } else {
            // A guitar each.
            let tilt = if n == 1 { -0.45 } else { 0.45 + PI };
            placed(at + vec2(0.0, 30.0), tilt + 0.1 * beat, Vec2::ONE, || {
                draw_rectangle(10.0, -5.0, 96.0, 10.0, Color::from_hex(0x7a4b2a));
                draw_rectangle(100.0, -8.0, 22.0, 16.0, INK);
                disc(-16.0, 0.0, 25.0, ACCENT);
                disc(12.0, 0.0, 19.0, ACCENT);
                disc(-2.0, 0.0, 8.0, INK);
            });
        }
    }
    let star = vec2(W * 0.5, 416.0);
    s.dancer(s.star, star, 96.0);
    let mic = star + vec2(66.0, 34.0);
    draw_line(
        mic.x,
        mic.y,
        mic.x + 24.0,
        560.0,
        6.0,
        Color::from_hex(0xc9cede),
    );
    disc(mic.x, mic.y, 15.0, INK);
    disc(mic.x - 3.0, mic.y - 3.0, 11.0, Color::from_hex(0x8d93a8));
    let size = fit(&s.name, 640.0, 96.0);
    poster(&s.name, vec2(W * 0.5, 138.0), size, WHITE, INK);
    let below = format!("Live, one night only   {}", s.score);
    poster(&below, vec2(W * 0.5, 184.0), 28.0, ACCENT, INK);
    s.says(2, spots[0] - vec2(0.0, 66.0), 22.0);
    // Hands in the air.
    for n in 0..66 {
        let x = -460.0 + n as f32 * 34.0;
        let hop = 14.0 * (s.t * 7.4 + chance(n, 0.4) * 1.4).sin().abs();
        let y = 668.0 + 26.0 * chance(n, 0.9) - hop;
        let dark = Color::from_hex(0x090610);
        let wave = (s.t * 3.7 + n as f32 * 0.2).sin() * 9.0;
        draw_line(x - 12.0, y + 20.0, x - 15.0 + wave, y - 34.0, 9.0, dark);
        draw_line(x + 12.0, y + 20.0, x + 15.0 + wave, y - 34.0, 9.0, dark);
        disc(x, y, 16.0, dark);
        draw_rectangle(x - 20.0, y + 12.0, 40.0, 200.0, dark);
        if n % 6 == 3 {
            // A scarf.
            draw_line(
                x - 15.0 + wave,
                y - 36.0,
                x + 24.0 + wave,
                y - 36.0,
                13.0,
                s.color,
            );
        }
    }
    // What everybody sings.
    let song = if s.line(1).is_empty() {
        "OLE, OLE OLE OLE"
    } else {
        s.line(1)
    };
    let size = fit(song, 1040.0, 52.0);
    let left = W * 0.5 - text_width(song, size) * 0.5;
    plate(
        left - 28.0,
        712.0,
        text_width(song, size) + 56.0,
        68.0,
        12.0,
        fade(INK, 0.88),
    );
    draw_text(song, left, 762.0, size, fade(WHITE, 0.55));
    let sung = ((s.t - 0.5) / 2.6).clamp(0.0, 1.0) * song.len() as f32;
    let done = &song[..sung as usize];
    draw_text(done, left, 762.0, size, ACCENT);
    let ball = left + text_width(done, size);
    disc(ball, 704.0 - 22.0 * (sung * 0.9).sin().abs(), 9.0, ACCENT);
    cover(fade(s.color, 0.05 * beat));
}
