//! After the final whistle: three ways to enjoy a win, three to get over a defeat, and
//! one for whoever wins all eight. They stay until somebody clicks.
use crate::celebration::Scene;
use crate::gadget_art::{draw_cup, draw_trophy};
use crate::pen::{mix, placed};
use crate::render::home_color;
use crate::stage::*;
use crate::ui::{ACCENT, INK, SOFT, draw_centered, draw_text, fade};
use crate::*;
use std::f32::consts::{PI, TAU};

pub(crate) const WINS: &[Scene] = &[(line_up, 0.5), (parade, 0.3), (night_sky, 0.5)];
pub(crate) const LOSSES: &[Scene] = &[(lights_out, 0.5), (coach_home, 0.3), (here_lies, 0.7)];

const NIGHT: Color = Color::new(0.03, 0.05, 0.10, 1.0);

/// What it says over an ending: how it went, against whom.
fn title(s: &Show, y: f32, won: bool) {
    let come = arrive((s.t - 0.25) / 0.35);
    if come <= 0.0 {
        return;
    }
    let (word, color) = if won {
        ("Won", ACCENT)
    } else {
        ("Lost", Color::from_hex(0xb9c4cf))
    };
    let line = format!("{word} {}", s.score);
    poster(&line, vec2(W * 0.5, y), 124.0 * come.max(0.1), color, INK);
    let below = if won {
        format!("{} beat {}. {}", s.game.team, s.name, s.small)
    } else {
        format!("{} go through. {}", s.name, s.small)
    };
    let size = fit(&below, 900.0, 32.0);
    let seen = ((s.t - 0.6) * 3.0).clamp(0.0, 1.0);
    poster(
        &below,
        vec2(W * 0.5, y + 50.0),
        size,
        fade(WHITE, seen),
        fade(INK, seen),
    );
}

// The usual photo, if the photographer survives the paper.
fn line_up(s: &Show) {
    s.backdrop(s.deep);
    rays(vec2(W * 0.5, 520.0), s.t * 0.14, 16, fade(s.color, 0.26));
    let stage = Color::from_hex(0x20262f);
    draw_rectangle(-900.0, 610.0, W + 1800.0, 900.0, stage);
    draw_rectangle(-900.0, 610.0, W + 1800.0, 8.0, mix(stage, WHITE, 0.3));
    let order = [s.mates[0], s.mates[1], s.star, s.mates[2], s.mates[3]];
    for (n, i) in order.into_iter().enumerate() {
        let far = n as f32 - 2.0;
        let tall = 118.0 - far.abs() * 40.0;
        let x = W * 0.5 + far * 178.0;
        let rise = 380.0 * (1.0 - arrive((s.t - 0.2 - far.abs() * 0.12) / 0.4));
        plate(
            x - 82.0,
            628.0 - tall + rise,
            164.0,
            tall + 60.0,
            6.0,
            mix(s.color, INK, 0.25),
        );
        draw_rectangle(
            x - 82.0,
            628.0 - tall + rise,
            164.0,
            10.0,
            mix(s.color, WHITE, 0.4),
        );
        let at = vec2(x, 556.0 - tall + rise);
        s.dancer(i, at, 54.0);
    }
    let colors = paper(s.color);
    for shot in 0..12 {
        // Two cannons, for as long as anybody is watching.
        let t = s.t - 0.5 - shot as f32 * 1.9;
        let shot_at = if shot % 2 == 0 { 0.0 } else { 0.35 };
        cannon(vec2(40.0, 690.0), vec2(520.0, -760.0), t - shot_at, colors);
        cannon(
            vec2(1240.0, 690.0),
            vec2(-520.0, -760.0),
            t - shot_at,
            colors,
        );
    }
    for x in [40.0, 1240.0] {
        let way = if x < 600.0 { -0.95 } else { -PI + 0.95 };
        placed(vec2(x, 700.0), way, Vec2::ONE, || {
            draw_rectangle(-26.0, -26.0, 110.0, 52.0, Color::from_hex(0x3b4452));
            draw_rectangle(74.0, -31.0, 16.0, 62.0, ACCENT);
        });
        disc(x, 716.0, 30.0, INK);
        disc(x, 716.0, 13.0, Color::from_hex(0x3b4452));
    }
    crowd(752.0, 800.0, s.t, 1.4, [s.color, WHITE, ACCENT]);
    title(s, 158.0, true);
    s.says(0, vec2(W * 0.5 - 178.0 * 2.0, 446.0), 26.0);
    s.says(1, vec2(W * 0.5 + 178.0 * 2.0, 446.0), 26.0);
    flash(s.t - 0.5, 0.5);
}

// Slowly through town, on a bus without a roof.
fn parade(s: &Show) {
    s.backdrop(Color::from_hex(0x8fd0ee));
    disc(1100.0, 110.0, 70.0, Color::from_hex(0xfff0b8));
    for n in 0..4 {
        let x = (n as f32 * 420.0 - s.t * 12.0).rem_euclid(1700.0) - 200.0;
        for (dx, r) in [(-46.0, 28.0), (0.0, 42.0), (50.0, 30.0)] {
            disc(x + dx, 90.0 + 34.0 * (n % 2) as f32, r, fade(WHITE, 0.85));
        }
    }
    // Houses going by.
    let walls = [0xd98b6a_u32, 0xe9c78a, 0x9fb7a0, 0xc9a1a6, 0x8ea3c0];
    let drift = s.t * 70.0;
    let first = (drift / 190.0) as usize;
    for n in first..first + 14 {
        let x = n as f32 * 190.0 - drift - 560.0;
        let h = 230.0 + 120.0 * chance(n, 0.4);
        let wall = Color::from_hex(walls[n % 5]);
        draw_rectangle(x, 570.0 - h, 184.0, h, wall);
        draw_triangle(
            vec2(x - 8.0, 570.0 - h),
            vec2(x + 92.0, 500.0 - h),
            vec2(x + 192.0, 570.0 - h),
            mix(wall, INK, 0.45),
        );
        for k in 0..6 {
            let at = vec2(
                x + 22.0 + (k % 2) as f32 * 84.0,
                600.0 - h + (k / 2) as f32 * 82.0,
            );
            draw_rectangle(at.x, at.y, 52.0, 54.0, mix(wall, WHITE, 0.6));
            if chance(k + n * 7, 0.6) > 0.45 {
                // Somebody waving a flag out of the window.
                let wave = (s.t * 7.0 + k as f32).sin() * 5.0;
                draw_rectangle(at.x + 8.0, at.y + 16.0 + wave, 36.0, 24.0, s.color);
            }
        }
    }
    // Bunting.
    for n in 0..40 {
        let x = (n as f32 * 44.0 - drift * 1.2).rem_euclid(1760.0) - 240.0;
        let y = 236.0 + 26.0 * ((x + drift * 1.2) * 0.0143).sin().abs();
        draw_triangle(
            vec2(x, y),
            vec2(x + 34.0, y),
            vec2(x + 17.0, y + 34.0),
            paper(s.color)[n % 4],
        );
    }
    draw_rectangle(-900.0, 570.0, W + 1800.0, 900.0, Color::from_hex(0x565c66));
    draw_rectangle(-900.0, 570.0, W + 1800.0, 24.0, Color::from_hex(0xa9adb3));
    let come = -1300.0 * (1.0 - ease(s.t / 1.0));
    let bob = (s.t * 9.0).sin() * 2.5;
    let bus = vec2(640.0 + come, 500.0 + bob);
    for i in 0..5 {
        let who = [s.mates[0], s.mates[1], s.star, s.mates[2], s.mates[3]][i];
        let at = bus + vec2(-296.0 + i as f32 * 148.0, -148.0);
        s.dancer(who, at, 52.0);
    }
    let body = s.color;
    let (l, r) = (bus.x - 400.0, bus.x + 400.0);
    plate(l, bus.y - 100.0, 800.0, 250.0, 26.0, INK);
    plate(l + 6.0, bus.y - 94.0, 788.0, 238.0, 22.0, body);
    for n in 0..6 {
        let x = l + 34.0 + n as f32 * 108.0;
        plate(x, bus.y + 26.0, 92.0, 56.0, 8.0, Color::from_hex(0x24323c));
        draw_triangle(
            vec2(x + 12.0, bus.y + 76.0),
            vec2(x + 40.0, bus.y + 32.0),
            vec2(x + 54.0, bus.y + 32.0),
            fade(WHITE, 0.25),
        );
    }
    plate(
        r - 112.0,
        bus.y + 6.0,
        84.0,
        92.0,
        10.0,
        Color::from_hex(0x24323c),
    );
    disc(r - 16.0, bus.y + 112.0, 11.0, Color::from_hex(0xfff0b8));
    // The banner.
    draw_rectangle(l + 30.0, bus.y - 78.0, 640.0, 78.0, WHITE);
    let text = if s.line(0).is_empty() {
        "UP THE TABLE WE GO"
    } else {
        s.line(0)
    };
    let size = fit(text, 600.0, 50.0);
    draw_centered(text, l + 350.0, bus.y - 39.0 + size * 0.35, size, INK);
    for x in [l + 150.0, r - 170.0] {
        let hub = vec2(x, 654.0);
        disc(hub.x, hub.y, 52.0, INK);
        disc(hub.x, hub.y, 27.0, Color::from_hex(0xb8bec7));
        for n in 0..5 {
            let at = hub + Vec2::from_angle(s.t * 6.0 + n as f32 * TAU / 5.0) * 16.0;
            disc(at.x, at.y, 4.0, INK);
        }
    }
    crowd(726.0, 800.0, s.t, 1.5, [s.color, WHITE, ACCENT]);
    confetti(paper(s.color), s.t - 0.4, 110);
    title(s, 116.0, true);
    s.says(1, bus + vec2(-296.0, -212.0), 25.0);
    s.says(2, bus + vec2(296.0, -212.0), 25.0);
}

// Everybody stays out.
fn night_sky(s: &Show) {
    s.backdrop(NIGHT);
    let colors = [
        s.color,
        ACCENT,
        mix(s.color, WHITE, 0.6),
        Color::from_hex(0xff6f91),
    ];
    for n in 0..60 {
        let at = vec2(chance(n, 0.2) * W, chance(n, 0.7) * 420.0);
        disc(at.x, at.y, 1.7, fade(WHITE, 0.6));
    }
    fireworks(s.t, colors);
    // The ground, lit from inside.
    let wall = Color::from_hex(0x131b2c);
    for n in 0..66 {
        let k = ((n as f32 * 32.5 - 1044.0) / 700.0).clamp(-1.0, 1.0);
        let top = 520.0 - 92.0 * (1.0 - k * k).sqrt();
        let x = -420.0 + n as f32 * 32.5;
        draw_rectangle(x, top, 33.0, 200.0, wall);
        draw_rectangle(
            x + 6.0,
            top + 26.0,
            20.0,
            12.0,
            fade(Color::from_hex(0xf0c766), 0.75),
        );
        draw_rectangle(
            x + 6.0,
            top + 52.0,
            20.0,
            12.0,
            fade(Color::from_hex(0xf0c766), 0.45),
        );
    }
    crowd(566.0, 640.0, s.t, 1.3, [s.color, WHITE, ACCENT]);
    draw_rectangle(-900.0, 640.0, W + 1800.0, 900.0, Color::from_hex(0x17402b));
    let glow = 0.06 + 0.05 * (s.t * 5.0).sin().abs();
    draw_rectangle(
        -900.0,
        640.0,
        W + 1800.0,
        900.0,
        fade(colors[(s.t * 1.6) as usize % 4], glow),
    );
    for i in 0..5 {
        let who = [s.mates[0], s.mates[1], s.star, s.mates[2], s.mates[3]][i];
        let rise = 400.0 * (1.0 - arrive((s.t - 0.25 - i as f32 * 0.08) / 0.4));
        let at = vec2(240.0 + i as f32 * 200.0, 668.0 + rise);
        oval(at.x, at.y + 80.0, 62.0, 13.0, 0.0, fade(BLACK, 0.35));
        s.dancer(who, at, 60.0);
        // Sparklers.
        for side in [-1.0_f32, 1.0] {
            let hand = at + vec2(side * 72.0, -44.0 + 12.0 * (s.t * 6.0 + i as f32).sin());
            draw_line(
                hand.x,
                hand.y + 34.0,
                hand.x,
                hand.y,
                3.0,
                Color::from_hex(0x8d93a8),
            );
            let size = 15.0 + 7.0 * chance((s.t * 20.0) as usize + i, side);
            spikes(
                hand,
                Vec2::splat(size),
                7,
                0.25,
                s.t * 9.0,
                Color::from_hex(0xfff0b0),
            );
        }
    }
    title(s, 176.0, true);
    s.says(0, vec2(240.0, 594.0), 26.0);
    s.says(1, vec2(1040.0, 594.0), 26.0);
}

/// Everybody beaten: the Moth Cup, or what the league has. It comes up out of the dark, and
/// the lights go on.
pub(crate) fn champions(s: &Show) {
    let season = s.game.season.as_ref();
    let league = season.map(|season| season.league);
    const LIGHTS: f32 = 1.5;
    let gold = Color::from_hex(0xf6c945);
    let lit = ((s.t - LIGHTS) * 5.0).clamp(0.0, 1.0);
    s.backdrop(mix(NIGHT, Color::from_hex(0x3a270c), lit));
    let up = ease((s.t - 0.2) / 1.3);
    let hop = (s.t * 7.4).sin().abs() * 12.0 * lit;
    let cup = vec2(W * 0.5, 900.0 - 584.0 * up - hop);
    // One lamp first, and everything after.
    let lamp = fade(
        Color::from_hex(0xfff0b8),
        0.16 * s.seen() * (1.0 - 0.6 * lit),
    );
    quad(
        [
            vec2(590.0, -200.0),
            vec2(690.0, -200.0),
            vec2(930.0, 900.0),
            vec2(350.0, 900.0),
        ],
        lamp,
    );
    rays(cup, s.t * 0.2, 18, fade(gold, 0.22 * lit));
    rays(cup, -s.t * 0.12, 11, fade(WHITE, 0.06 * lit));
    if lit > 0.0 {
        crowd(640.0, 800.0, s.t, 1.6, [s.color, gold, WHITE]);
        winners(s, cup, gold, s.t - LIGHTS, hop);
    }
    let moths = match league {
        None => {
            draw_cup(cup, 250.0, WHITE);
            14
        }
        Some(_) => {
            draw_trophy(league, cup, 270.0, WHITE);
            3
        }
    };
    // They always find the light.
    for n in 0..moths {
        let k = n as f32;
        let far = 1.0 + 3.4 * (1.0 - ease(s.t / (1.0 + 0.09 * k)));
        let turn = s.t * (0.7 + 0.5 * chance(n, 0.3)) * if n % 2 == 0 { 1.0 } else { -1.0 };
        let ring = vec2(150.0 + 150.0 * chance(n, 0.7), 76.0 + 90.0 * chance(n, 0.5));
        let flutter = vec2((s.t * 5.0 + k).sin(), (s.t * 6.3 + k * 2.0).cos()) * 11.0;
        let at = cup + Vec2::from_angle(turn + k * 0.9) * ring * far + flutter;
        moth(at, 11.0 + 9.0 * chance(n, 0.9), s.t * 17.0 + k, n);
    }
    let since = s.t - LIGHTS;
    let colors = [gold, WHITE, s.color, Color::from_hex(0xffe9a0)];
    confetti(colors, since, 150);
    for shot in 0..12 {
        let t = since - 0.1 - shot as f32 * 1.7;
        cannon(vec2(30.0, 720.0), vec2(560.0, -800.0), t, colors);
        cannon(vec2(1250.0, 720.0), vec2(-560.0, -800.0), t - 0.3, colors);
    }
    let come = arrive((since - 0.05) / 0.4);
    if come > 0.0 {
        let size = fit(&s.game.team, 1080.0, 122.0) * come.max(0.1);
        poster(&s.game.team, vec2(W * 0.5, 104.0), size, gold, INK);
        let title = league.map_or("Moth Cup", |n| worlds::LEAGUES[n].name);
        let line = format!("win the {title}");
        poster(&line, vec2(W * 0.5, 164.0), 44.0, WHITE, INK);
    }
    s.says(2, vec2(218.0, 520.0), 26.0);
    s.says(3, vec2(1062.0, 520.0), 26.0);
    run_in_numbers(s, gold, ease((since - 1.4) / 0.5));
    flash(since, 0.9);
}

// Your five on the steps, with the star holding it up.
fn winners(s: &Show, cup: Vec2, gold: Color, t: f32, hop: f32) {
    let step = Color::from_hex(0x5b3f14);
    for (half, y, h) in [(330.0, 610.0, 60.0), (560.0, 664.0, 200.0)] {
        plate(W * 0.5 - half, y, half * 2.0, h, 8.0, step);
        draw_rectangle(W * 0.5 - half, y, half * 2.0, 9.0, gold);
    }
    for (n, i) in s.mates.iter().enumerate() {
        let x = [218.0, 380.0, 900.0, 1062.0][n];
        let y = if n == 1 || n == 2 { 534.0 } else { 590.0 };
        s.dancer(*i, vec2(x, y), 56.0);
    }
    let star = vec2(W * 0.5, 516.0 - hop);
    // Arms, for once.
    for side in [-1.0_f32, 1.0] {
        let hand = cup + vec2(side * 58.0, 86.0);
        let (x, y) = (star.x + side * 62.0, star.y + 6.0);
        draw_line(x, y, hand.x, hand.y, 22.0, INK);
        draw_line(x, y, hand.x, hand.y, 16.0, mix(s.color, INK, 0.2));
        disc(hand.x, hand.y, 14.0, INK);
        disc(hand.x, hand.y, 11.0, mix(s.color, INK, 0.2));
    }
    figure(s.player(s.star), star, 78.0, happy(1, t * 0.5, 0));
}

// Along the bottom: how they got here.
fn run_in_numbers(s: &Show, gold: Color, seen: f32) {
    if seen <= 0.0 {
        return;
    }
    let five = &s.game.players[..5];
    let goals: u32 = s.game.results.iter().map(|r| r[0] as u32).sum();
    let against: u32 = s.game.results.iter().map(|r| r[1] as u32).sum();
    let scorer = five.iter().max_by_key(|p| p.run.goals).unwrap_or(&five[0]);
    let saves = five[4].run.saves;
    let last = match &s.game.season {
        None => (s.game.settings.cups, "cups so far"),
        Some(season) => (season.earned as usize, "coins earned"),
    };
    let facts = [
        (s.game.length().to_string(), "matches won".to_owned()),
        (goals.to_string(), format!("goals, {against} let in")),
        (scorer.run.goals.to_string(), format!("by {}", scorer.name)),
        (saves.to_string(), format!("saves by {}", five[4].name)),
        (last.0.to_string(), last.1.to_owned()),
    ];
    let y = 690.0 + 140.0 * (1.0 - seen);
    draw_rectangle(-900.0, y, W + 1800.0, 300.0, fade(INK, 0.92));
    draw_rectangle(-900.0, y, W + 1800.0, 4.0, gold);
    for (n, (number, what)) in facts.iter().enumerate() {
        let x = 160.0 + n as f32 * 224.0;
        draw_centered(number, x, y + 46.0, 46.0, gold);
        let size = fit(what, 208.0, 20.0);
        draw_centered(what, x, y + 72.0, size, WHITE);
    }
}

fn moth(at: Vec2, size: f32, beat: f32, n: usize) {
    let wing = [0xe9dcc0_u32, 0xd8c39a, 0xf4ead4][n % 3];
    let wing = Color::from_hex(wing);
    let edge = Color::from_hex(0x8a6a42);
    // Seen from above, so the wings only get narrower.
    let open = 0.35 + 0.65 * beat.sin().abs();
    for side in [-1.0_f32, 1.0] {
        let far = side * size * 0.62 * open;
        let low = at + vec2(far * 0.8, size * 0.42);
        oval(low.x, low.y, size * 0.5 * open, size * 0.42, 0.0, edge);
        let high = at + vec2(far, -size * 0.14);
        oval(high.x, high.y, size * 0.74 * open, size * 0.56, 0.0, edge);
        oval(high.x, high.y, size * 0.62 * open, size * 0.44, 0.0, wing);
        disc(high.x, high.y, size * 0.15, edge);
        let tip = at + vec2(side * size * 0.34, -size * 1.05);
        draw_line(at.x, at.y - size * 0.4, tip.x, tip.y, size * 0.08, edge);
    }
    oval(
        at.x,
        at.y,
        size * 0.17,
        size * 0.56,
        0.0,
        Color::from_hex(0x5c4326),
    );
}

// One pylon after another.
fn lights_out(s: &Show) {
    s.backdrop(Color::from_hex(0x0b1013));
    let out = |n: usize| s.t - 0.5 - n as f32 * 0.5;
    let on = (0..4).filter(|n| out(*n) < 0.0).count() as f32 / 4.0;
    crowd(236.0, 470.0, 0.0, 0.0, [SOFT, GRAY, DARKGRAY]);
    draw_rectangle(
        -900.0,
        200.0,
        W + 1800.0,
        280.0,
        fade(BLACK, 0.70 - 0.45 * on),
    );
    let grass = mix(
        Color::from_hex(0x0b1c16),
        Color::from_hex(0x2e6f4a),
        on * 0.9,
    );
    draw_rectangle(-900.0, 480.0, W + 1800.0, 900.0, grass);
    for n in 0..6 {
        let x = n as f32 * 260.0 - 100.0;
        quad(
            [
                vec2(x + 60.0, 480.0),
                vec2(x + 160.0, 480.0),
                vec2(x + 90.0, 900.0),
                vec2(x - 90.0, 900.0),
            ],
            fade(WHITE, 0.015 + 0.03 * on),
        );
    }
    for n in 0..4 {
        let x = [96.0, 1184.0, 330.0, 950.0][n];
        let big = if n < 2 { 1.0 } else { 0.72 };
        let top = if n < 2 { 70.0 } else { 150.0 };
        draw_rectangle(x - 6.0 * big, top, 12.0 * big, 480.0 - top, INK);
        plate(
            x - 74.0 * big,
            top - 40.0 * big,
            148.0 * big,
            84.0 * big,
            6.0,
            Color::from_hex(0x1b2126),
        );
        // It flickers before it gives up.
        let dark = out(n);
        let lit = dark < 0.0 && (dark < -0.25 || (dark * 60.0).sin() > 0.0);
        for k in 0..8 {
            let at = vec2(x, top)
                + vec2((k % 4) as f32 * 34.0 - 51.0, (k / 4) as f32 * 36.0 - 18.0) * big;
            let color = if lit {
                Color::from_hex(0xfffbe0)
            } else {
                Color::from_hex(0x39424a)
            };
            disc(at.x, at.y, 13.0 * big, color);
            if lit {
                disc(at.x, at.y, 34.0 * big, fade(WHITE, 0.06));
            }
        }
        if lit {
            let to = vec2(W * 0.5, 640.0);
            draw_triangle(
                vec2(x, top),
                to + vec2(330.0, 0.0),
                to - vec2(330.0, 0.0),
                fade(WHITE, 0.07),
            );
        }
    }
    // All that is left.
    let spot = ((s.t - 2.5) / 0.3).clamp(0.0, 1.0);
    let center = vec2(W * 0.5, 650.0);
    draw_triangle(
        vec2(W * 0.5, -40.0),
        center + vec2(400.0, 0.0),
        center - vec2(400.0, 0.0),
        fade(WHITE, 0.07 * spot),
    );
    oval(
        center.x,
        center.y,
        400.0,
        74.0,
        0.0,
        fade(Color::from_hex(0xe8f3d8), 0.20 * spot),
    );
    for i in 0..5 {
        let at = vec2(
            384.0 + i as f32 * 128.0,
            608.0 + [0.0, 14.0, 20.0, 14.0, 0.0][i],
        );
        oval(at.x, at.y + 62.0, 50.0, 10.0, 0.0, fade(BLACK, 0.4));
        s.mourner(i, at, 50.0);
        // Dark until the lamp finds them.
        let shade = (0.62 * (1.0 - on) * (1.0 - spot)).max(0.0);
        disc(at.x, at.y, 54.0, fade(Color::from_hex(0x0b1c16), shade));
    }
    football(vec2(1010.0, 712.0), 22.0, 0.5);
    title(s, 128.0, false);
    if spot > 0.5 {
        s.says(0, vec2(384.0, 548.0), 26.0);
        s.says(1, vec2(896.0, 548.0), 26.0);
    }
}

// Nobody is saying anything. It is four hours.
fn coach_home(s: &Show) {
    s.backdrop(Color::from_hex(0x121826));
    // Lights of places that are not home.
    for n in 0..26 {
        let deep = 0.3 + 0.7 * chance(n, 0.5);
        let x = (chance(n, 0.3) * 1700.0 - s.t * 210.0 * deep).rem_euclid(1700.0) - 200.0;
        let y = 230.0 + 220.0 * chance(n, 0.8);
        let color = [0xf0c766_u32, 0xff8a5c, 0x9fc4ff][n % 3];
        disc(x, y, 26.0 * deep, fade(Color::from_hex(color), 0.13));
        disc(x, y, 7.0 * deep, fade(Color::from_hex(color), 0.6));
    }
    for n in 0..68 {
        // Hills.
        let x = -480.0 + n as f32 * 34.0;
        let top = |x: f32| 470.0 + ((x + s.t * 60.0) * 0.006).sin() * 44.0;
        quad(
            [
                vec2(x, top(x)),
                vec2(x + 34.4, top(x + 34.4)),
                vec2(x + 34.4, 700.0),
                vec2(x, 700.0),
            ],
            Color::from_hex(0x0c111b),
        );
    }
    draw_rectangle(-900.0, 640.0, W + 1800.0, 900.0, Color::from_hex(0x1d232e));
    for n in 0..9 {
        let x = (n as f32 * 240.0 - s.t * 520.0).rem_euclid(2160.0) - 440.0;
        draw_rectangle(x, 742.0, 120.0, 9.0, fade(WHITE, 0.4));
    }
    // A sign now and then.
    let sign = 1700.0 - (s.t * 330.0) % 3200.0;
    draw_rectangle(sign + 96.0, 380.0, 12.0, 270.0, Color::from_hex(0x5b6470));
    plate(sign, 300.0, 210.0, 92.0, 8.0, Color::from_hex(0x1f6b46));
    draw_centered("Home", sign + 105.0, 338.0, 30.0, WHITE);
    draw_centered("240 miles", sign + 105.0, 374.0, 26.0, WHITE);
    let bob = (s.t * 7.0).sin() * 2.0;
    let (x, y) = (110.0 - 1300.0 * (1.0 - ease(s.t / 1.0)), 366.0 + bob);
    let body = mix(home_color(), INK, 0.35);
    // Lamps in the rain.
    draw_triangle(
        vec2(x + 1040.0, y + 212.0),
        vec2(x + 1700.0, y + 170.0),
        vec2(x + 1700.0, y + 350.0),
        fade(Color::from_hex(0xfff0b8), 0.14),
    );
    plate(x - 6.0, y - 6.0, 1062.0, 296.0, 40.0, INK);
    plate(x, y, 1050.0, 284.0, 36.0, body);
    plate(
        x + 24.0,
        y + 30.0,
        1004.0,
        140.0,
        20.0,
        Color::from_hex(0x2b3444),
    );
    for i in 0..5 {
        let window = x + 40.0 + i as f32 * 164.0;
        plate(
            window,
            y + 38.0,
            152.0,
            124.0,
            10.0,
            Color::from_hex(0xc9b98a),
        );
        s.mourner(i, vec2(window + 76.0, y + 104.0), 42.0);
        // The sill.
        draw_rectangle(window, y + 150.0, 152.0, 47.0, body);
        for n in 0..5 {
            // Drops running down the glass.
            let run = (s.t * (0.3 + 0.4 * chance(n + i * 5, 0.3)) + chance(n, 0.8)).fract();
            let at = vec2(window + 16.0 + n as f32 * 29.0, y + 44.0 + run * 92.0);
            draw_line(at.x, at.y - 14.0, at.x, at.y, 2.4, fade(WHITE, 0.45));
        }
    }
    draw_rectangle(x, y + 196.0, 1050.0, 14.0, mix(home_color(), WHITE, 0.3));
    draw_text(&s.game.team, x + 330.0, y + 250.0, 38.0, fade(WHITE, 0.9));
    disc(x + 1034.0, y + 224.0, 13.0, Color::from_hex(0xfff0b8));
    for wheel in [190.0, 830.0] {
        let hub = vec2(x + wheel, 656.0);
        disc(hub.x, hub.y, 48.0, INK);
        disc(hub.x, hub.y, 22.0, Color::from_hex(0x7f8894));
        let spoke = Vec2::from_angle(s.t * 11.0) * 18.0;
        draw_line(
            hub.x - spoke.x,
            hub.y - spoke.y,
            hub.x + spoke.x,
            hub.y + spoke.y,
            5.0,
            INK,
        );
        for n in 0..6 {
            // Spray.
            let far = (s.t * 2.4 + n as f32 / 6.0).fract();
            let at = hub + vec2(-40.0 - 120.0 * far, 30.0 - 50.0 * (far * PI).sin());
            disc(at.x, at.y, 9.0 * (1.0 - far), fade(SKYBLUE, 0.35));
        }
    }
    rain(s.t, 170, Color::new(0.62, 0.77, 0.87, 0.42));
    title(s, 128.0, false);
    if s.t > 0.9 {
        s.says(0, vec2(x + 116.0, y + 34.0), 25.0);
        s.says(1, vec2(x + 772.0, y + 34.0), 25.0);
    }
}

// Gone too soon, or about when everybody expected.
fn here_lies(s: &Show) {
    s.backdrop(Color::from_hex(0x182028));
    let moon = vec2(1050.0, 150.0);
    disc(moon.x, moon.y, 96.0, fade(WHITE, 0.05));
    disc(moon.x, moon.y, 66.0, Color::from_hex(0xdfe5dc));
    disc(
        moon.x + 24.0,
        moon.y - 14.0,
        58.0,
        Color::from_hex(0x1b242c),
    );
    for n in 0..5 {
        let x = (n as f32 * 360.0 + s.t * 16.0) % 1800.0 - 260.0;
        oval(
            x,
            226.0 + 40.0 * (n % 2) as f32,
            170.0,
            15.0,
            0.0,
            fade(WHITE, 0.05),
        );
    }
    let far = Color::from_hex(0x111920);
    for n in 0..36 {
        // Firs.
        let x = -400.0 + n as f32 * 60.0;
        let tall = 130.0 + 110.0 * chance(n, 0.4);
        draw_triangle(
            vec2(x - 42.0, 560.0),
            vec2(x + 42.0, 560.0),
            vec2(x, 560.0 - tall),
            far,
        );
    }
    draw_rectangle(-900.0, 548.0, W + 1800.0, 900.0, Color::from_hex(0x22332c));
    for (x, y, k) in [
        (150.0, 560.0, 0.5),
        (300.0, 540.0, 0.4),
        (1010.0, 542.0, 0.4),
        (1150.0, 566.0, 0.55),
    ] {
        // Older runs.
        let stone = Color::from_hex(0x3a444b);
        plate(
            x - 60.0 * k,
            y - 130.0 * k,
            120.0 * k,
            150.0 * k,
            54.0 * k,
            stone,
        );
    }
    let rise = 460.0 * (1.0 - ease((s.t - 0.1) / 0.7));
    let (x, y) = (W * 0.5, 262.0 + rise);
    let stone = Color::from_hex(0x8b959b);
    plate(x - 178.0, y - 6.0, 356.0, 420.0, 150.0, INK);
    plate(x - 170.0, y, 340.0, 420.0, 144.0, stone);
    plate(
        x - 170.0,
        y + 10.0,
        326.0,
        410.0,
        138.0,
        mix(stone, WHITE, 0.10),
    );
    let cut = Color::from_hex(0x323b40);
    football(vec2(x, y + 58.0), 30.0, 0.2);
    draw_centered("Here lies", x, y + 134.0, 32.0, cut);
    draw_centered("our run", x, y + 184.0, 54.0, cut);
    let span = match s.game.stage {
        1 => "Match 1 to match 1".to_owned(),
        n => format!("Match 1 to match {n}"),
    };
    draw_centered(&span, x, y + 222.0, 24.0, cut);
    let by = format!("Taken from us by {}", s.name);
    draw_centered(&by, x, y + 256.0, fit(&by, 290.0, 22.0), cut);
    draw_centered(&s.score, x, y + 306.0, 46.0, cut);
    draw_rectangle(-900.0, 610.0, W + 1800.0, 900.0, Color::from_hex(0x2a3f36));
    oval(x, 640.0, 230.0, 40.0, 0.0, Color::from_hex(0x4a3a2c));
    for n in 0..7 {
        // Flowers.
        let at = vec2(x - 96.0 + n as f32 * 32.0, 628.0 + 7.0 * (n % 2) as f32);
        draw_line(
            at.x,
            at.y,
            at.x,
            at.y + 24.0,
            3.0,
            Color::from_hex(0x4d8a55),
        );
        let color = paper(home_color())[n % 4];
        for k in 0..5 {
            let p = at + Vec2::from_angle(k as f32 * TAU / 5.0) * 7.0;
            disc(p.x, p.y, 6.0, color);
        }
        disc(at.x, at.y, 5.0, ACCENT);
    }
    // The run itself, on its way.
    let up = ((s.t - 1.6) / 6.0).clamp(0.0, 1.0);
    if s.t > 1.6 {
        let ghost = vec2(x + 250.0 + (s.t * 1.8).sin() * 22.0, 470.0 - 420.0 * up);
        let pale = fade(WHITE, 0.55 * (1.0 - up));
        disc(ghost.x, ghost.y, 33.0, pale);
        for n in 0..3 {
            let wave = (s.t * 5.0 + n as f32).sin() * 4.0;
            disc(
                ghost.x - 22.0 + n as f32 * 22.0,
                ghost.y + 30.0 + wave,
                11.0,
                pale,
            );
        }
        disc(
            ghost.x - 11.0,
            ghost.y - 4.0,
            5.0,
            fade(INK, 0.8 * (1.0 - up)),
        );
        disc(
            ghost.x + 11.0,
            ghost.y - 4.0,
            5.0,
            fade(INK, 0.8 * (1.0 - up)),
        );
        hoop(
            ghost.x,
            ghost.y - 46.0,
            22.0,
            7.0,
            0.0,
            4.0,
            fade(ACCENT, 1.0 - up),
        );
    }
    for i in 0..5 {
        let left = i < 3;
        let since = (s.t - 0.6 - i as f32 * 0.1) / 0.5;
        let out = 520.0 * (1.0 - ease(since)) * if left { -1.0 } else { 1.0 };
        let at = vec2(
            [98.0, 230.0, 372.0, 912.0, 1064.0][i] + out,
            [664.0, 700.0, 660.0, 664.0, 700.0][i],
        );
        s.mourner(i, at, 52.0);
    }
    for candle in [vec2(478.0, 668.0), vec2(804.0, 668.0)] {
        draw_rectangle(
            candle.x - 9.0,
            candle.y,
            18.0,
            46.0,
            Color::from_hex(0xe9e2cc),
        );
        let sway = (s.t * 9.0 + candle.x).sin() * 3.0;
        disc(candle.x, candle.y - 12.0, 46.0, fade(ACCENT, 0.09));
        draw_triangle(
            candle + vec2(-7.0, -4.0),
            candle + vec2(7.0, -4.0),
            candle + vec2(sway, -32.0),
            Color::from_hex(0xffb13d),
        );
        disc(candle.x, candle.y - 7.0, 7.0, Color::from_hex(0xffe08a));
    }
    title(s, 128.0, false);
    s.says(0, vec2(98.0, 600.0), 25.0);
    s.says(1, vec2(1064.0, 636.0), 25.0);
}
