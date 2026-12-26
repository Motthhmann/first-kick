//! Ten ways to take it when the other side scores. In all of them the star is whoever
//! put the ball in, and the five who suffer are yours.
use crate::celebration::{Scene, name_card};
use crate::goal_scenes::{newspaper, tube};
use crate::pen::{mix, placed};
use crate::stage::*;
use crate::ui::{ACCENT, INK, draw_centered, draw_right, draw_text, fade, text_width};
use crate::*;
use std::f32::consts::{PI, TAU};

pub(crate) const ALL: &[Scene] = &[
    (card, 0.22),
    (own_cloud, 1.50),
    (no_signal, 1.35),
    (sad_page, 0.80),
    (sinking, 0.50),
    (shattered, HIT),
    (blue_screen, 0.16),
    (silent_film, 0.10),
    (desert, 0.20),
    (game_over, 0.30),
];

// When the ball meets the glass.
const HIT: f32 = 0.42;

const KEEPER: usize = 4;
const DROPS: Color = Color::new(0.62, 0.77, 0.87, 0.5);

/// Who did it and the score, small, as nobody wants to know.
fn notice(s: &Show, x: f32, y: f32) {
    let come = 420.0 * (1.0 - ease((s.t - 0.35) / 0.4));
    let x = x - come;
    let size = fit(&s.name, 380.0, 50.0);
    let wide = text_width(&s.name, size)
        .max(text_width(&s.small, 21.0))
        .max(text_width(&s.below, 19.0));
    let score = text_width(&s.score, 46.0);
    plate(x, y, wide + score + 76.0, 118.0, 10.0, fade(INK, 0.86));
    draw_rectangle(x, y + 10.0, 6.0, 98.0, s.color);
    draw_text(
        &s.small,
        x + 24.0,
        y + 31.0,
        21.0,
        mix(s.color, WHITE, 0.45),
    );
    draw_text(&s.name, x + 24.0, y + 78.0, size, WHITE);
    draw_text(&s.below, x + 24.0, y + 104.0, 19.0, fade(WHITE, 0.7));
    draw_text(&s.score, x + wide + 50.0, y + 76.0, 46.0, ACCENT);
}

fn card(s: &Show) {
    name_card(s, true);
    let gone = s.out * s.out * 900.0;
    for i in 0..5 {
        let since = (s.t - 0.4 - i as f32 * 0.09) / 0.4;
        let at = vec2(
            84.0 + i as f32 * 122.0 - gone,
            704.0 + 300.0 * (1.0 - ease(since)),
        );
        s.mourner(i, at, 38.0);
        if i == 0 || i == 3 {
            s.says(i / 3, at - vec2(0.0, 46.0), 21.0);
        }
    }
}

// Everybody has weather. The keeper has their own.
fn own_cloud(s: &Show) {
    s.backdrop(Color::from_hex(0x47535e));
    let ground = 610.0;
    draw_rectangle(-900.0, ground, W + 1800.0, 900.0, Color::from_hex(0x34483f));
    // The goal, with the ball still in it.
    let post = Color::from_hex(0xd9dee0);
    for n in 0..17 {
        let x = 390.0 + n as f32 * 31.0;
        draw_line(x, 236.0, x, ground, 1.8, fade(post, 0.35));
    }
    for n in 0..13 {
        let y = 236.0 + n as f32 * 31.0;
        draw_line(390.0, y, 890.0, y, 1.8, fade(post, 0.35));
    }
    for (x, y, w, h) in [
        (380.0, 226.0, 12.0, 384.0),
        (888.0, 226.0, 12.0, 384.0),
        (380.0, 226.0, 520.0, 12.0),
    ] {
        draw_rectangle(x, y, w, h, post);
    }
    let roll = ease(s.t / 1.4);
    football(vec2(640.0 + 176.0 * roll, 582.0), 28.0, roll * 5.0);
    let at = vec2(620.0, 498.0);
    // A puddle that grows.
    let wide = 90.0 + 130.0 * ease(s.t / 4.0);
    oval(
        at.x,
        646.0,
        wide,
        wide * 0.17,
        0.0,
        Color::from_hex(0x7fa6bd),
    );
    for n in 0..5 {
        let ring = (s.t * 1.3 + n as f32 * 0.2).fract();
        let x = at.x + (chance(n + (s.t * 1.3 + n as f32 * 0.2) as usize * 7, 0.3) - 0.5) * wide;
        hoop(
            x,
            646.0,
            26.0 * ring,
            6.0 * ring,
            0.0,
            2.0,
            fade(WHITE, 0.6 * (1.0 - ring)),
        );
    }
    s.mourner(KEEPER, at, 92.0);
    for n in 0..54 {
        let y = 232.0 + (chance(n, 0.7) * 400.0 + s.t * (520.0 + 200.0 * chance(n, 0.3))) % 400.0;
        let x = at.x - 150.0 + 300.0 * chance(n, 0.9);
        // Round the keeper, not through them.
        if (x - at.x).abs() < 88.0 && y > at.y - 80.0 {
            continue;
        }
        draw_line(x, y, x, y + 20.0, 3.0, fade(DROPS, 1.5));
    }
    let drift = vec2(
        -560.0 * (1.0 - ease(s.t / 0.7)) + (s.t * 1.4).sin() * 9.0,
        0.0,
    );
    let bolt = (s.t - 1.5).abs() < 0.07 || (s.t - 1.72).abs() < 0.05;
    let cloud = if bolt {
        WHITE
    } else {
        Color::from_hex(0x2a3138)
    };
    for (x, y, r) in [
        (-112.0, 12.0, 46.0),
        (-56.0, -18.0, 64.0),
        (16.0, -34.0, 76.0),
        (84.0, -6.0, 58.0),
        (130.0, 18.0, 38.0),
    ] {
        disc(at.x + x + drift.x, 200.0 + y, r, cloud);
    }
    draw_rectangle(at.x - 112.0 + drift.x, 200.0, 242.0, 58.0, cloud);
    if bolt {
        let mut from = vec2(at.x + 60.0, 250.0);
        for step in 0..4 {
            let to = from + vec2(if step % 2 == 0 { -24.0 } else { 14.0 }, 30.0);
            draw_line(from.x, from.y, to.x, to.y, 7.0, ACCENT);
            from = to;
        }
    }
    for i in 0..4 {
        let since = (s.t - 0.4 - i as f32 * 0.1) / 0.5;
        let left = i < 2;
        let out = 420.0 * (1.0 - ease(since)) * if left { -1.0 } else { 1.0 };
        let at = vec2(
            [110.0, 262.0, 1024.0, 1176.0][i] + out,
            [640.0, 684.0, 684.0, 640.0][i],
        );
        s.mourner(i, at, 48.0);
        if i == 2 {
            // One of them came prepared.
            draw_line(at.x + 40.0, at.y + 20.0, at.x + 40.0, at.y - 78.0, 5.0, INK);
            for k in 0..6 {
                let a = |k: usize| PI + PI * k as f32 / 6.0;
                let top = at + vec2(20.0, -74.0);
                let edge = |k: usize| top + Vec2::from_angle(a(k)) * vec2(92.0, 56.0);
                let color = if k % 2 == 0 {
                    Color::from_hex(0xc9444b)
                } else {
                    WHITE
                };
                draw_triangle(top, edge(k), edge(k + 1), color);
            }
        }
    }
    s.says(0, at - vec2(0.0, 100.0), 25.0);
    s.says(1, vec2(110.0, 574.0), 22.0);
    notice(s, 30.0, 40.0);
}

// Everybody saw it live. Then the picture went.
fn no_signal(s: &Show) {
    s.backdrop(Color::from_hex(0x1d1a26));
    let glow = 0.10 + 0.03 * (s.t * 23.0).sin();
    disc(
        W * 0.5,
        320.0,
        560.0,
        fade(Color::from_hex(0x9fb4ff), glow * 0.5),
    );
    disc(
        W * 0.5,
        320.0,
        430.0,
        fade(Color::from_hex(0x9fb4ff), glow * 0.7),
    );
    let (x, y, w, h) = (320.0, 120.0, 640.0, 384.0);
    for side in [-1.0_f32, 1.0] {
        draw_line(
            W * 0.5,
            96.0,
            W * 0.5 + side * 120.0,
            14.0,
            6.0,
            Color::from_hex(0x8a8fa0),
        );
        disc(W * 0.5 + side * 120.0, 14.0, 9.0, Color::from_hex(0x8a8fa0));
    }
    plate(
        x - 38.0,
        y - 34.0,
        w + 76.0,
        h + 84.0,
        30.0,
        Color::from_hex(0x6b4a33),
    );
    plate(x - 20.0, y - 18.0, w + 40.0, h + 36.0, 22.0, INK);
    let replay = s.t < 1.35;
    if replay {
        draw_rectangle(x, y, w, h, Color::from_hex(0x2e6b4c));
        for n in 0..8 {
            draw_rectangle(x + n as f32 * 80.0, y, 40.0, h, fade(WHITE, 0.05));
        }
        s.dancer(s.star, vec2(x + 190.0, y + 196.0), 92.0);
        let size = fit(&s.name, 300.0, 66.0);
        draw_text(&s.small, x + 312.0, y + 140.0, 28.0, WHITE);
        draw_text(&s.name, x + 310.0, y + 212.0, size, WHITE);
        draw_text(&s.score, x + 310.0, y + 296.0, 66.0, ACCENT);
        if (s.t * 3.0).fract() < 0.6 {
            disc(x + 34.0, y + 36.0, 10.0, Color::from_hex(0xff4c4c));
        }
        draw_text("Replay", x + 54.0, y + 45.0, 26.0, WHITE);
    } else {
        let bars = [
            0xd8d8d8_u32,
            0xd6cf3a,
            0x3cc9cf,
            0x3fbf4d,
            0xc846c0,
            0xc93a3a,
            0x3a45c9,
        ];
        for (n, color) in bars.into_iter().enumerate() {
            let wide = w / 7.0;
            draw_rectangle(x + n as f32 * wide, y, wide, h, Color::from_hex(color));
        }
        draw_rectangle(x, y + h * 0.78, w, h * 0.22, INK);
        plate(W * 0.5 - 170.0, y + 122.0, 340.0, 104.0, 10.0, INK);
        draw_centered("No signal", W * 0.5, y + 192.0, 60.0, WHITE);
        let line = format!("{} {}", s.name, s.score);
        draw_centered(&line, W * 0.5, y + h - 28.0, fit(&line, 560.0, 34.0), WHITE);
    }
    // Snow on the picture, thickest when it goes.
    let snow = 0.035 + 0.9 * (1.0 - (s.t - 1.4).abs() / 0.35).max(0.0);
    let tick = (s.t * 24.0) as usize;
    for n in 0..640 {
        let light = chance(n + tick * 641, 0.4);
        if light < snow {
            let at = vec2(x + (n % 32) as f32 * 20.0, y + (n / 32) as f32 * 19.2);
            let grey = chance(n + tick * 641, 0.7);
            draw_rectangle(at.x, at.y, 20.0, 19.4, Color::new(grey, grey, grey, 0.85));
        }
    }
    let roll = (s.t * 170.0) % (h + 60.0) - 60.0;
    let (a, b) = (roll.max(0.0), (roll + 50.0).min(h));
    if b > a {
        draw_rectangle(x, y + a, w, b - a, fade(WHITE, 0.07));
    }
    // The sofa.
    let cloth = Color::from_hex(0x7c3f4a);
    plate(196.0, 600.0, 888.0, 260.0, 46.0, mix(cloth, BLACK, 0.35));
    for i in 0..5 {
        let at = vec2(312.0 + i as f32 * 164.0, 622.0);
        s.mourner(i, at, 54.0);
    }
    plate(180.0, 688.0, 920.0, 300.0, 34.0, cloth);
    for side in [0.0, 1.0] {
        plate(
            140.0 + side * 900.0,
            640.0,
            100.0,
            300.0,
            40.0,
            mix(cloth, WHITE, 0.10),
        );
    }
    draw_rectangle(236.0, 712.0, 804.0, 4.0, fade(BLACK, 0.25));
    // Popcorn nobody is eating.
    let bag = vec2(724.0, 694.0);
    for n in 0..9 {
        let a = n as f32 * 1.3;
        disc(
            bag.x + a.cos() * 25.0,
            bag.y - 12.0 + a.sin() * 9.0,
            11.0,
            Color::from_hex(0xfff2c4),
        );
    }
    for n in 0..5 {
        let color = if n % 2 == 0 {
            Color::from_hex(0xd3434b)
        } else {
            WHITE
        };
        draw_rectangle(bag.x - 35.0 + n as f32 * 14.0, bag.y, 14.0, 60.0, color);
    }
    if s.t > 1.3 {
        s.says(0, vec2(312.0, 566.0), 24.0);
        s.says(2, vec2(968.0, 566.0), 24.0);
    }
}

fn sad_page(s: &Show) {
    s.backdrop(Color::from_hex(0x3a4149));
    // Wet stones.
    for n in 0..120 {
        let (c, r) = ((n % 12) as f32, (n / 12) as f32);
        let x = c * 124.0 - 60.0 + (r % 2.0) * 62.0;
        let dark = 0.06 + 0.12 * chance(n, 0.4);
        plate(
            x,
            r * 84.0 - 20.0,
            116.0,
            76.0,
            14.0,
            fade(BLACK, dark * s.seen()),
        );
    }
    // It comes down the way paper does.
    let fall = (s.t / 0.9).min(1.0);
    let swing = (fall * 7.0).cos() * (1.0 - fall);
    let at = vec2(700.0 + swing * 260.0, 408.0 - 900.0 * (1.0 - ease(fall)));
    placed(at, 0.09 + swing * 0.5, Vec2::splat(1.0), || {
        let headline = match s.game.score {
            [_, 1] => "OH NO",
            [ours, theirs] if ours >= theirs => "NERVES",
            _ => "NIGHTMARE",
        };
        let under = format!("{} looks for answers", s.player(KEEPER).name);
        newspaper(
            s,
            [headline, s.line(0), &under],
            Color::from_hex(0x9aa1a6),
            |at| s.mourner(KEEPER, at + vec2(0.0, 20.0), 82.0),
        );
        // Somebody put a cup on it.
        let stain = Color::from_hex(0x6d4326);
        ring(196.0, 268.0, 66.0, 9.0, fade(stain, 0.45));
        ring(200.0, 264.0, 61.0, 3.0, fade(stain, 0.35));
        for n in 0..16 {
            // Rain gets to the ink.
            if s.t > 1.0 + n as f32 * 0.2 {
                let at = vec2(
                    chance(n, 0.2) * 520.0 - 260.0,
                    chance(n, 0.9) * 640.0 - 310.0,
                );
                disc(
                    at.x,
                    at.y,
                    6.0 + 9.0 * chance(n, 0.5),
                    fade(Color::from_hex(0x5d6a72), 0.28),
                );
            }
        }
    });
    rain(s.t, 130, DROPS);
    for i in 0..4 {
        let since = (s.t - 0.5 - i as f32 * 0.1) / 0.5;
        let left = i < 3;
        let out = 420.0 * (1.0 - ease(since)) * if left { -1.0 } else { 1.0 };
        let at = vec2(
            [88.0, 212.0, 330.0, 1166.0][i] + out,
            [560.0, 690.0, 540.0, 620.0][i],
        );
        s.mourner(i, at, 47.0);
        if i == 0 || i == 3 {
            s.says(1 + i / 3, at - vec2(0.0, 58.0), 22.0);
        }
    }
    notice(s, 30.0, 40.0);
}

fn sea(y: f32, height: f32, t: f32, color: Color) {
    let wave =
        |x: f32| y + (x * 0.011 + t).sin() * height + (x * 0.023 - t * 1.4).sin() * height * 0.4;
    for n in 0..72 {
        let x = -480.0 + n as f32 * 32.0;
        quad(
            [
                vec2(x, wave(x)),
                vec2(x + 32.4, wave(x + 32.4)),
                vec2(x + 32.4, H + 900.0),
                vec2(x, H + 900.0),
            ],
            color,
        );
    }
}

// The SS Clean Sheet had been called unsinkable.
fn sinking(s: &Show) {
    s.backdrop(Color::from_hex(0x2b2c4c));
    draw_rectangle(
        -900.0,
        300.0,
        W + 1800.0,
        180.0,
        fade(Color::from_hex(0xc96a5a), 0.35),
    );
    draw_rectangle(
        -900.0,
        390.0,
        W + 1800.0,
        90.0,
        fade(Color::from_hex(0xf0a06a), 0.40),
    );
    for n in 0..40 {
        let at = vec2(chance(n, 0.3) * W, chance(n, 0.8) * 260.0);
        disc(at.x, at.y, 1.8, fade(WHITE, 0.7));
    }
    sea(470.0, 9.0, s.t * 0.9, Color::from_hex(0x274b6d));
    // What they hit, and who is standing on it.
    let ice = |x: f32, y: f32| vec2(1010.0 + x, 560.0 + y + (s.t * 0.9).sin() * 4.0);
    let (pale, blue) = (Color::from_hex(0xe8f6fb), Color::from_hex(0xa9d3e6));
    quad(
        [
            ice(-210.0, 60.0),
            ice(-120.0, -120.0),
            ice(150.0, -150.0),
            ice(230.0, 60.0),
        ],
        blue,
    );
    quad(
        [
            ice(-210.0, 60.0),
            ice(-120.0, -120.0),
            ice(40.0, -190.0),
            ice(60.0, 60.0),
        ],
        pale,
    );
    draw_triangle(ice(40.0, -190.0), ice(150.0, -150.0), ice(60.0, 60.0), blue);
    s.dancer(s.star, ice(10.0, -262.0), 56.0);
    let size = fit(&s.name, 230.0, 34.0);
    draw_centered(&s.name, ice(-30.0, 0.0).x, ice(0.0, -50.0).y, size, INK);
    draw_centered(&s.score, ice(-30.0, 0.0).x, ice(0.0, 0.0).y, 44.0, INK);
    // Down by the head.
    let down = ((s.t - 0.4) / 4.2).clamp(0.0, 1.0);
    let tilt = 0.08 + 0.36 * down + 0.02 * (s.t * 2.0).sin();
    let come = -900.0 * (1.0 - ease(s.t / 0.55));
    let ship = vec2(420.0 + come, 520.0 + 96.0 * down) + shake(s.t - 0.5, 12.0);
    placed(ship, tilt, Vec2::ONE, || {
        let hull = render::home_color();
        for (x, h) in [(-150.0, 120.0), (-20.0, 130.0), (110.0, 120.0)] {
            // Funnels.
            draw_rectangle(x - 26.0, -100.0 - h, 52.0, h, hull);
            draw_rectangle(x - 26.0, -100.0 - h, 52.0, 26.0, INK);
        }
        draw_rectangle(-250.0, -112.0, 470.0, 64.0, WHITE);
        for n in 0..9 {
            disc(
                -222.0 + n as f32 * 52.0,
                -82.0,
                11.0,
                Color::from_hex(0xf0c766),
            );
        }
        quad(
            [
                vec2(-360.0, -56.0),
                vec2(380.0, -56.0),
                vec2(300.0, 110.0),
                vec2(-300.0, 110.0),
            ],
            mix(hull, INK, 0.62),
        );
        draw_rectangle(-352.0, -50.0, 722.0, 10.0, hull);
        draw_text("SS Clean Sheet", -286.0, 14.0, 44.0, WHITE);
        for i in 0..5 {
            // Holding on, then sliding toward the front.
            let slide = 60.0 * down * (0.4 + i as f32 * 0.2);
            s.mourner(i, vec2(-296.0 + i as f32 * 124.0 + slide, -158.0), 42.0);
        }
    });
    for n in 0..14 {
        let up = (s.t * 0.5 + chance(n, 0.4)).fract();
        let at = ship
            + vec2(
                120.0 + up * 80.0 * chance(n, 0.8) - n as f32 * 18.0,
                -210.0 - up * 170.0,
            );
        disc(
            at.x,
            at.y,
            14.0 + 26.0 * up,
            fade(Color::from_hex(0x9ba0b4), 0.35 * (1.0 - up)),
        );
    }
    sea(612.0, 13.0, s.t * 1.3 + 2.0, Color::from_hex(0x1d3a5c));
    sea(690.0, 16.0, s.t * 1.7 + 5.0, Color::from_hex(0x142a47));
    let ring = vec2(
        690.0 + (s.t * 0.8).sin() * 14.0,
        690.0 + (s.t * 1.7).sin() * 9.0,
    );
    hoop(
        ring.x,
        ring.y,
        44.0,
        20.0,
        -6.0,
        15.0,
        Color::from_hex(0xe9574f),
    );
    for (n, i) in [(0, 0.0), (1, 3.0)] {
        // Over the same heads, wherever the deck has taken them.
        let slide = 60.0 * down * (0.4 + i * 0.2);
        let head = vec2(-296.0 + i * 124.0 + slide, -206.0);
        s.says(n, ship + Vec2::from_angle(tilt).rotate(head), 24.0);
    }
    if s.t > 2.6 {
        poster(
            "The band played on",
            vec2(W * 0.5, 768.0),
            30.0,
            fade(WHITE, 0.9),
            INK,
        );
    }
}

// Right through the glass you are looking at.
fn shattered(s: &Show) {
    let since = s.t - HIT;
    let center = vec2(700.0, 330.0);
    if since < 0.0 {
        let near = (s.t / HIT).powi(3);
        let at = vec2(900.0, 560.0).lerp(center, near);
        disc(
            at.x + 30.0 * near,
            at.y + 60.0 * near,
            20.0 + 260.0 * near,
            fade(BLACK, 0.3),
        );
        football(at, 16.0 + 270.0 * near, s.t * 16.0);
        return;
    }
    s.backdrop(Color::from_hex(0x10141b));
    // What was behind the picture.
    for n in 0..9 {
        let y = 60.0 + n as f32 * 92.0;
        let color = [0x8c3b3b_u32, 0x3b6f8c, 0x8c7a3b][n % 3];
        let mut last = vec2(-300.0, y);
        for k in 1..=12 {
            let to = vec2(
                -300.0 + k as f32 * 160.0,
                y + (chance(k + n * 13, 0.4) - 0.5) * 90.0,
            );
            draw_line(
                last.x,
                last.y,
                to.x,
                to.y,
                5.0,
                fade(Color::from_hex(color), 0.35),
            );
            last = to;
        }
    }
    let size = fit(&s.name, 560.0, 150.0);
    let come = arrive((since - 0.25) / 0.35);
    draw_text(&s.small, 64.0, 128.0, 36.0, mix(s.color, WHITE, 0.4));
    if come > 0.0 {
        draw_text(&s.name, 60.0, 138.0 + size * 0.86 * come, size, WHITE);
    }
    draw_text(&s.score, 62.0, 420.0, 100.0, ACCENT);
    // The glass that is left, then the glass that is not.
    let jolt = shake(since, 16.0);
    for n in 0..18 {
        let a = n as f32 * TAU / 18.0 + 0.2 * chance(n, 0.3);
        let b = (n + 1) as f32 * TAU / 18.0 + 0.2 * chance((n + 1) % 18, 0.3);
        let (a, b) = (Vec2::from_angle(a), Vec2::from_angle(b));
        let hold = 175.0 + 120.0 * chance(n, 0.6);
        let (p, q) = (center + jolt + a * hold, center + jolt + b * (hold - 50.0));
        let pane = fade(Color::from_hex(0xbfe0f0), 0.07 + 0.09 * chance(n, 0.8));
        quad([p, center + a * 1700.0, center + b * 1700.0, q], pane);
        let line = fade(WHITE, 0.75);
        let far = center + a * 1700.0;
        draw_line(p.x, p.y, far.x, far.y, 2.6, line);
        draw_line(p.x, p.y, q.x, q.y, 3.4, line);
        for ring in [0.0_f32, 1.0] {
            let r = 330.0 + ring * 210.0 + 60.0 * chance(n, 0.2 + ring);
            let (c, d) = (center + a * r, center + b * (r + 30.0));
            if chance(n, 0.9 + ring) > 0.3 {
                draw_line(c.x, c.y, d.x, d.y, 2.2, fade(WHITE, 0.5));
            }
        }
    }
    for n in 0..60 {
        let way = Vec2::from_angle(chance(n, 0.1) * TAU);
        let push = 160.0 + 560.0 * chance(n, 0.5);
        let at =
            center + way * (60.0 + push * ease(since / 1.1)) + vec2(0.0, 620.0 * since * since);
        if at.y > H + 60.0 {
            continue;
        }
        let size = 14.0 + 40.0 * chance(n, 0.7);
        let turn = since * (3.0 + 7.0 * chance(n, 0.4)) + n as f32;
        let corner = |k: f32, r: f32| at + Vec2::from_angle(turn + k) * size * r;
        draw_triangle(
            corner(0.0, 1.0),
            corner(2.3, 0.8),
            corner(4.0, 0.6),
            fade(Color::from_hex(0xcfeaf6), 0.40 + 0.4 * chance(n, 0.2)),
        );
    }
    // Stuck for a moment. Then it slides off.
    let slip = ((since - 0.9) / 1.8).clamp(0.0, 1.0).powi(2) * 620.0;
    football(center + jolt + vec2(0.0, slip), 150.0, 0.3 + slip * 0.002);
    for i in 0..5 {
        let since = (s.t - 0.9 - i as f32 * 0.09) / 0.4;
        let at = vec2(
            100.0 + i as f32 * 130.0,
            690.0 + 300.0 * (1.0 - ease(since)),
        );
        s.mourner(i, at, 44.0);
        if i == 0 || i == 3 {
            s.says(1 + i / 3, at - vec2(0.0, 56.0), 23.0);
        }
    }
    flash(since, 0.9);
}

fn blue_screen(s: &Show) {
    // The old picture freezes for a moment first.
    let on = s.t - 0.16;
    if on < 0.0 {
        tube(1.0);
        return;
    }
    s.backdrop(Color::from_hex(0x0a5fb4));
    draw_text(":(", 92.0, 218.0, 190.0, WHITE);
    let lines = [
        "Your defence ran into a problem and needs to restart.",
        "We are collecting some excuses, then we will kick off again.",
    ];
    for (n, line) in lines.into_iter().enumerate() {
        draw_text(line, 96.0, 300.0 + n as f32 * 42.0, 32.0, WHITE);
    }
    let share = (ease(on / 3.6) * 97.0) as u32;
    draw_text(&format!("{share}% complete"), 96.0, 420.0, 40.0, WHITE);
    draw_rectangle(98.0, 440.0, 560.0, 6.0, fade(WHITE, 0.3));
    draw_rectangle(98.0, 440.0, 5.6 * share as f32, 6.0, WHITE);
    // Something to point a phone at. It leads nowhere.
    let (x, y) = (96.0, 480.0);
    draw_rectangle(x, y, 160.0, 160.0, WHITE);
    let back = Color::from_hex(0x0a5fb4);
    for n in 0..225 {
        let (c, r) = (n % 15, n / 15);
        let corner = (!(5..=9).contains(&c) && r < 5) || (c < 5 && r > 9);
        if !corner && chance(n, 0.4) > 0.5 {
            draw_rectangle(
                x + 5.0 + c as f32 * 10.0,
                y + 5.0 + r as f32 * 10.0,
                10.0,
                10.0,
                back,
            );
        }
    }
    for (c, r) in [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0)] {
        let (x, y) = (x + 5.0 + c * 10.0, y + 5.0 + r * 10.0);
        draw_rectangle(x, y, 50.0, 50.0, back);
        draw_rectangle(x + 8.0, y + 8.0, 34.0, 34.0, WHITE);
        draw_rectangle(x + 15.0, y + 15.0, 20.0, 20.0, back);
    }
    let code = [
        "BACK_POST_NOT_FOUND",
        "MARKING_TIMED_OUT",
        "OFFSIDE_TRAP_NOT_RESPONDING",
        "KEEPER_ACCESS_VIOLATION",
    ][(s.game.score[1] as usize + s.star) % 4];
    draw_text(&format!("Stop code: {code}"), 284.0, 506.0, 24.0, WHITE);
    draw_text(&format!("Caused by: {}", s.name), 284.0, 542.0, 24.0, WHITE);
    draw_text(&format!("Score: {}", s.score), 284.0, 578.0, 24.0, WHITE);
    draw_text("What failed: everybody", 284.0, 614.0, 24.0, WHITE);
    for i in 0..5 {
        // Loading, still.
        let since = (on - 0.5 - i as f32 * 0.15) / 0.3;
        let pop = arrive(since);
        if pop > 0.0 {
            let at = vec2(700.0 + i as f32 * 122.0, 692.0);
            s.mourner(i, at, 44.0 * pop.max(0.1));
            if i == 0 || i == 3 {
                s.says(i / 3 + 1, at - vec2(0.0, 54.0), 23.0);
            }
        }
    }
    let wheel = vec2(1130.0, 178.0);
    for n in 0..6 {
        let a = s.t * 4.0 - n as f32 * 0.34 + 0.4 * (s.t * 4.0 - n as f32 * 0.34).sin();
        let at = wheel + Vec2::from_angle(a) * 58.0;
        disc(at.x, at.y, 9.0, WHITE);
    }
}

// Everything outside a circle, in black.
fn iris(at: Vec2, r: f32) {
    let edge = |n: usize, far: f32| at + Vec2::from_angle(n as f32 * TAU / 48.0) * far;
    for n in 0..48 {
        quad(
            [
                edge(n, r),
                edge(n, 3600.0),
                edge(n + 1, 3600.0),
                edge(n + 1, r),
            ],
            BLACK,
        );
    }
}

// With a piano playing somewhere.
fn silent_film(s: &Show) {
    let paper = Color::from_hex(0xd9c79c);
    let tick = (s.t * 12.0) as usize;
    let jump = vec2(chance(tick, 0.3) - 0.5, chance(tick, 0.7) - 0.5) * 5.0;
    s.backdrop(Color::from_hex(0x9c8a62));
    if s.t < 2.3 {
        draw_rectangle(-900.0, 560.0, W + 1800.0, 900.0, Color::from_hex(0x6d5f41));
        let post = Color::from_hex(0xe9dcb8);
        for n in 0..19 {
            let x = 340.0 + n as f32 * 33.0 + jump.x;
            draw_line(x, 170.0, x, 560.0, 1.6, fade(post, 0.4));
        }
        for n in 0..12 {
            let y = 170.0 + n as f32 * 34.0 + jump.y;
            draw_line(340.0, y, 940.0, y, 1.6, fade(post, 0.4));
        }
        draw_rectangle(326.0 + jump.x, 156.0 + jump.y, 628.0, 14.0, post);
        draw_rectangle(326.0 + jump.x, 156.0 + jump.y, 14.0, 410.0, post);
        draw_rectangle(940.0 + jump.x, 156.0 + jump.y, 14.0, 410.0, post);
        let at = vec2(560.0, 470.0) + jump;
        s.mourner(KEEPER, at, 86.0);
        // Straight past them, bouncing.
        let roll = (s.t / 1.5).min(1.0);
        let up = (roll * 9.0).sin().abs() * 70.0 * (1.0 - roll);
        football(
            vec2(1180.0 - 370.0 * roll, 560.0 - up) + jump,
            32.0,
            -roll * 9.0,
        );
        s.dancer(s.star, vec2(1120.0, 500.0) + jump, 58.0);
        // Brown over everything.
        ui::cover(fade(Color::from_hex(0x8a6a35), 0.42));
        iris(
            at - vec2(0.0, 12.0),
            1000.0 - 880.0 * ease((s.t - 0.5) / 1.1),
        );
        if s.t > 2.1 {
            ui::cover(fade(BLACK, (s.t - 2.1) / 0.2));
        }
    } else {
        ui::cover(Color::from_hex(0x15110a));
        let frame = |grow: f32, thick: f32| {
            let r = Rect::new(
                150.0 - grow,
                120.0 - grow,
                980.0 + grow * 2.0,
                520.0 + grow * 2.0,
            );
            draw_rectangle_lines(r.x + jump.x, r.y + jump.y, r.w, r.h, thick, paper);
        };
        frame(0.0, 6.0);
        frame(18.0, 3.0);
        for (x, y) in [
            (150.0, 120.0),
            (1130.0, 120.0),
            (150.0, 640.0),
            (1130.0, 640.0),
        ] {
            spikes(vec2(x, y) + jump, Vec2::splat(46.0), 8, 0.45, 0.0, paper);
            disc(x + jump.x, y + jump.y, 13.0, Color::from_hex(0x15110a));
        }
        let quote = if s.line(0).is_empty() {
            "Words fail us."
        } else {
            s.line(0)
        };
        let quote = format!("\"{quote}\"");
        let lines = ui::wrapped(&quote, 860.0, 68.0);
        let top = 340.0 - (lines.len() as f32 - 1.0) * 40.0;
        for (n, line) in lines.iter().enumerate() {
            let at = vec2(W * 0.5, top + n as f32 * 80.0) + jump;
            draw_centered(line, at.x, at.y, 68.0, paper);
        }
        let who = format!("{}, goalkeeper", s.player(KEEPER).name);
        draw_centered(
            &who,
            W * 0.5 + jump.x,
            500.0 + jump.y,
            32.0,
            fade(paper, 0.8),
        );
        let score = format!("{}  {}", s.name, s.score);
        draw_centered(
            &score,
            W * 0.5 + jump.x,
            590.0 + jump.y,
            30.0,
            fade(paper, 0.6),
        );
        s.mourner(KEEPER, vec2(W * 0.5, 706.0) + jump, 42.0);
        ui::cover(fade(Color::from_hex(0x8a6a35), 0.12));
    }
    // An old film, badly kept.
    for n in 0..4 {
        let id = n + tick * 5;
        let x = chance(id, 0.5) * W;
        if chance(id, 0.2) > 0.45 {
            draw_line(x, -100.0, x + 6.0, H + 100.0, 1.6, fade(paper, 0.5));
        }
        let (x, y) = (chance(id, 0.8) * W, chance(id, 0.1) * H);
        disc(x, y, 2.0 + 7.0 * chance(id, 0.6), fade(BLACK, 0.7));
    }
    ui::cover(fade(BLACK, 0.10 * chance(tick, 0.9)));
}

fn cactus(x: f32, y: f32, size: f32) {
    let (green, dark) = (Color::from_hex(0x3f6b45), Color::from_hex(0x2f5236));
    let bar = |x0: f32, y0: f32, w: f32, h: f32, color: Color| {
        plate(
            x + x0 * size,
            y + y0 * size,
            w * size,
            h * size,
            w * size * 0.5,
            color,
        );
    };
    bar(-1.1, -2.3, 0.42, 1.2, dark);
    bar(-1.1, -1.5, 1.2, 0.42, dark);
    bar(0.7, -2.9, 0.42, 1.3, dark);
    bar(0.0, -2.0, 1.1, 0.42, dark);
    bar(-0.32, -4.0, 0.64, 4.2, green);
}

// Nobody back there for miles.
fn desert(s: &Show) {
    s.backdrop(Color::from_hex(0xf2a65a));
    for (n, color) in [0xd9634a_u32, 0xe57c4e, 0xee9455, 0xf4ad62, 0xf8c878]
        .into_iter()
        .enumerate()
    {
        let y = n as f32 * 92.0;
        let top = if n == 0 { -900.0 } else { y };
        draw_rectangle(
            -900.0,
            top,
            W + 1800.0,
            y + 93.0 - top,
            Color::from_hex(color),
        );
    }
    disc(860.0, 330.0 + s.t * 5.0, 116.0, Color::from_hex(0xffe3a1));
    let dune = |y: f32, tall: f32, off: f32, color: Color| {
        for n in 0..56 {
            let x = -480.0 + n as f32 * 40.0;
            let top = |x: f32| {
                y + ((x + off) * 0.0052).sin() * tall + ((x + off) * 0.013).sin() * tall * 0.25
            };
            quad(
                [
                    vec2(x, top(x)),
                    vec2(x + 40.4, top(x + 40.4)),
                    vec2(x + 40.4, H + 900.0),
                    vec2(x, H + 900.0),
                ],
                color,
            );
        }
    };
    dune(440.0, 34.0, 100.0, Color::from_hex(0xc07a45));
    dune(510.0, 26.0, 700.0, Color::from_hex(0xd08d50));
    cactus(1130.0, 566.0, 58.0);
    cactus(80.0, 530.0, 34.0);
    dune(590.0, 14.0, 300.0, Color::from_hex(0xe0a262));
    // A bird that is prepared to wait.
    let bird = vec2(1130.0, 322.0);
    let dark = Color::from_hex(0x2a2024);
    oval(bird.x, bird.y, 24.0, 32.0, 12.0, dark);
    disc(
        bird.x - 14.0,
        bird.y - 32.0 + (s.t * 2.0).sin() * 3.0,
        11.0,
        Color::from_hex(0xd99a86),
    );
    draw_triangle(
        vec2(bird.x - 23.0, bird.y - 34.0),
        vec2(bird.x - 40.0, bird.y - 24.0),
        vec2(bird.x - 21.0, bird.y - 27.0),
        ACCENT,
    );
    // The sign.
    let wood = Color::from_hex(0x7a5230);
    draw_rectangle(228.0, 376.0, 15.0, 250.0, wood);
    for (y, text, way) in [
        (372.0, "Our goal", -1.0_f32),
        (436.0, "Our defence: 40 miles", 1.0),
    ] {
        let w = text_width(text, 28.0) + 44.0;
        let x = 236.0 - w * 0.5 + way * 24.0;
        draw_rectangle(x, y, w, 48.0, mix(wood, WHITE, 0.25));
        let edge = if way > 0.0 { x + w } else { x };
        draw_triangle(
            vec2(edge, y),
            vec2(edge, y + 48.0),
            vec2(edge + way * 24.0, y + 24.0),
            mix(wood, WHITE, 0.25),
        );
        draw_centered(text, x + w * 0.5, y + 34.0, 28.0, INK);
    }
    for i in 0..5 {
        let come = ease((s.t - 0.15 - i as f32 * 0.08) / 0.5);
        let at = vec2(396.0 + i as f32 * 138.0, 640.0 + 260.0 * (1.0 - come));
        // Long shadows.
        quad(
            [
                at + vec2(-34.0, 60.0),
                at + vec2(34.0, 60.0),
                at + vec2(-90.0, 150.0),
                at + vec2(-170.0, 150.0),
            ],
            fade(Color::from_hex(0x6b3f2a), 0.35),
        );
        s.mourner(i, at, 47.0);
        if i == 1 || i == 4 {
            s.says(i / 4, at - vec2(0.0, 58.0), 24.0);
        }
    }
    // And there it goes.
    let x = -120.0 + s.t * 330.0;
    let up = (s.t * 4.2).sin().abs() * 84.0;
    let weed = vec2(x, 706.0 - up);
    oval(
        x,
        756.0,
        56.0 - up * 0.2,
        9.0,
        0.0,
        fade(Color::from_hex(0x6b3f2a), 0.4),
    );
    for n in 0..11 {
        let a = s.t * 5.0 + n as f32 * 0.57;
        let off = weed + Vec2::from_angle(a) * 13.0;
        let r = 30.0 + 16.0 * chance(n, 0.5);
        let color = if n % 2 == 0 { 0x8a6234 } else { 0x6d4a25 };
        hoop(
            off.x,
            off.y,
            r,
            r * 0.62,
            a.to_degrees(),
            4.0,
            Color::from_hex(color),
        );
    }
    notice(s, 30.0, 40.0);
}

fn game_over(s: &Show) {
    s.backdrop(Color::from_hex(0x07060d));
    // Down they come, one letter after another.
    let word = "GAME OVER?";
    let size = 168.0;
    let mut x = W * 0.5 - text_width(word, size) * 0.5;
    for (n, letter) in word.chars().enumerate() {
        let letter = letter.to_string();
        let since = (s.t - n as f32 * 0.055).max(0.0);
        // Bouncing once.
        let y = match since {
            t if t < 0.3 => -420.0 * (1.0 - (t / 0.3).powi(2)),
            t => -46.0 * ((t - 0.3) * 9.0).sin().abs() * (-(t - 0.3) * 5.0).exp(),
        };
        draw_text(&letter, x + 6.0, 226.0 + y, size, Color::from_hex(0x5a1420));
        draw_text(&letter, x, 218.0 + y, size, Color::from_hex(0xff4d5e));
        x += text_width(&letter, size);
    }
    let left = 9 - ((s.t - 0.7).max(0.0) * 2.3) as u32 % 10;
    draw_centered("Continue", 640.0, 322.0, 44.0, WHITE);
    let beat = 1.0 - ((s.t - 0.7).max(0.0) * 2.3).fract();
    draw_centered(&left.to_string(), 640.0, 440.0, 118.0 + 22.0 * beat, ACCENT);
    // One life fewer.
    for n in 0..3 {
        let at = vec2(150.0 + n as f32 * 84.0, 390.0);
        let lost = n == 2;
        let since = (s.t - 0.9).max(0.0);
        let drop = if lost { 300.0 * since * since } else { 0.0 };
        let split = if lost { (since * 60.0).min(24.0) } else { 0.0 };
        let color = Color::from_hex(0xff4d5e);
        for side in [-1.0_f32, 1.0] {
            let at = at + vec2(side * split, drop);
            disc(at.x + side * 14.0, at.y - 10.0, 16.0, color);
            draw_triangle(
                at + vec2(side * 29.0, -3.0),
                at + vec2(0.0, -14.0),
                at + vec2(0.0, 30.0),
                color,
            );
        }
    }
    // Player two is having a wonderful time.
    s.dancer(s.star, vec2(1080.0, 396.0), 60.0);
    let size = fit(&s.name, 300.0, 34.0);
    draw_centered(&s.name, 1080.0, 516.0, size, mix(s.color, WHITE, 0.4));
    draw_centered(&s.score, 1080.0, 562.0, 40.0, WHITE);
    for i in 0..5 {
        let since = (s.t - 0.5 - i as f32 * 0.12) / 0.35;
        let at = vec2(
            170.0 + i as f32 * 158.0,
            690.0 - 520.0 * (1.0 - ease(since)),
        );
        if since > 0.0 {
            s.mourner(i, at, 47.0);
        }
        if i == 0 || i == 3 {
            s.says(i / 3, at - vec2(0.0, 58.0), 23.0);
        }
    }
    if (s.t * 1.8).fract() < 0.6 {
        draw_right("Insert goal", 1240.0, 700.0, 32.0, fade(WHITE, 0.8));
    }
    draw_rectangle(-900.0, 752.0, W + 1800.0, 6.0, fade(WHITE, 0.25));
    tube(s.seen());
}
