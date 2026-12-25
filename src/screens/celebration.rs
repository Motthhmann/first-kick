//! After a goal: a moment on the pitch while the scorers dance, then their name card
//! crashes in across the screen. The match goes on by itself when it is over.
use crate::ai::{clamp_pitch, nrm};
use crate::pen::{mix, placed};
use crate::render::{draw_effects, draw_full_figure, side_color};
use crate::squad::archetype;
use crate::ui::{BASE, INK, TEXT, Ui, cover, draw_text, fade, text_width};
use crate::*;

// Real seconds, whatever the match speed is.
const CARD_IN: f32 = 1.35;
const CARD_OUT: f32 = 4.35;
pub(crate) const LENGTH: f32 = 4.75;
// The band across the middle leans this much.
const LEAN: f32 = -0.13;
const BAND: f32 = 216.0;

fn age(game: &Game) -> f32 {
    LENGTH - game.celebration_timer
}

/// The scoring team runs to its scorer and dances round them. The others stand there.
pub(crate) fn update(game: &mut Game, dt: f32) {
    let before = age(game);
    game.celebration_timer -= dt / game.settings.tempo();
    let now = age(game);
    for (at, cue) in [(CARD_IN - 0.10, Cue::Swoosh), (CARD_IN + 0.22, Cue::Slam)] {
        if before < at && now >= at {
            game.cue(cue);
        }
    }
    let side = game.kick_side.other();
    let goal = W * 0.5 + side.sign() * W * 0.5;
    let star = game.last_goal.map(|(scorer, _)| scorer);
    // By the corner that the leaning name card leaves in view.
    let party = vec2(
        goal - side.sign() * 230.0,
        H * 0.5 + side.sign() * (H * 0.5 - 170.0),
    );
    for i in 0..game.players.len() {
        let p = &mut game.players[i];
        if p.side != side {
            p.vel *= (1.0 - 5.0 * dt).max(0.0);
            continue;
        }
        let spot = if Some(i) == star {
            party
        } else {
            let turn = std::f32::consts::TAU * (i % 5) as f32 / 5.0 + now * 0.5;
            party + Vec2::from_angle(turn) * vec2(105.0, 80.0)
        };
        let gap = spot - p.pos;
        let speed = (gap.length() * 5.0).min(430.0);
        p.vel = nrm(gap) * speed;
        p.pos = clamp_pitch(p.pos + p.vel * dt, PLAYER_R);
    }
}

/// What a player does on the spot during a celebration: how far up they are, how far
/// they lean and how much they are stretched.
pub(crate) fn dance(game: &Game, i: usize) -> Option<(f32, f32, Vec2)> {
    if game.phase != Phase::GoalCelebration {
        return None;
    }
    let p = &game.players[i];
    if p.side == game.kick_side {
        // Heads down.
        return Some((0.0, 0.0, vec2(1.06, 0.88)));
    }
    let beat = age(game) * 7.4 + i as f32 * 0.35;
    let (s, c) = beat.sin_cos();
    Some(match (i + game.score[p.side.idx()] as usize) % 4 {
        // Jumping on the spot.
        0 => (
            s.abs() * 24.0,
            0.0,
            vec2(1.0 - 0.08 * c.abs(), 1.0 + 0.10 * s.abs()),
        ),
        // Rocking from foot to foot.
        1 => (s.abs() * 7.0, c * 0.42, Vec2::ONE),
        // Down low and up again.
        2 => (
            0.0,
            s * 0.12,
            vec2(1.0 + 0.16 * c.max(0.0), 1.0 - 0.22 * c.max(0.0)),
        ),
        // Cartwheels.
        _ => (s.abs() * 16.0, age(game) * 5.2, Vec2::ONE),
    })
}

/// Slows down into its place, going a little too far first.
fn arrive(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.3 * t * t * t + 1.3 * t * t
}

// A line of text leaning forward, as if it could not wait.
fn slanted(text: &str, at: Vec2, size: f32, color: Color) {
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

fn quad(points: [Vec2; 4], color: Color) {
    draw_triangle(points[0], points[1], points[2], color);
    draw_triangle(points[0], points[2], points[3], color);
}

// Paper in the team's colours, coming down for as long as they celebrate.
fn confetti(color: Color, age: f32) {
    let colors = [
        color,
        WHITE,
        mix(color, BLACK, 0.35),
        mix(color, WHITE, 0.5),
    ];
    for n in 0..90 {
        let f = n as f32;
        let chance = |k: f32| (f * k).fract();
        let start = chance(0.377) * 1.6;
        let fall = (age - start) * (190.0 + 130.0 * chance(0.719));
        if fall < 0.0 {
            continue;
        }
        let y = (fall + chance(0.531) * 200.0) % (H + 60.0) - 30.0;
        let x = chance(0.618) * W + (age * 2.4 + f).sin() * 26.0;
        // Turning over as it falls.
        let flip = (age * 7.0 + f).cos().abs().max(0.12);
        placed(vec2(x, y), age * 2.0 + f, vec2(1.0, flip), || {
            draw_rectangle(-6.0, -5.0, 12.0, 10.0, colors[n % 4]);
        });
    }
}

/// Draws over the pitch. A click, Enter or Space skips the rest.
pub(crate) fn show(ui: &Ui, game: &mut Game) {
    let age = age(game);
    let side = game.kick_side.other();
    let color = side_color(game, side);
    if side == Side::Home {
        confetti(color, age);
    }
    if age < CARD_IN {
        draw_effects(game);
        return;
    }
    let t = age - CARD_IN;
    let leaving = ((age - CARD_OUT) / (LENGTH - CARD_OUT)).clamp(0.0, 1.0);
    cover(fade(BASE, 0.42 * (t * 5.0).min(1.0) * (1.0 - leaving)));
    // Everything on the band is drawn in its own leaning space, 0, 0 in the middle.
    let middle = vec2(W * 0.5, H * 0.52);
    // A short shake as it lands.
    let hit = t - 0.24;
    let shake = if (0.0..0.3).contains(&hit) {
        (hit * 90.0).sin() * 9.0 * (1.0 - hit / 0.3)
    } else {
        0.0
    };
    placed(middle + vec2(0.0, shake), LEAN, Vec2::ONE, || {
        band(game, color, t, leaving);
    });
    // One white frame, like a camera going off.
    let flash = 1.0 - (t - 0.22).abs() / 0.10;
    if flash > 0.0 {
        cover(Color::new(1.0, 1.0, 1.0, 0.55 * flash));
    }
    let skip = is_key_pressed(KeyCode::Space) || ui.pressed || ui.enter;
    if skip && t > 0.5 && leaving <= 0.0 {
        game.celebration_timer = LENGTH - CARD_OUT;
    }
}

fn band(game: &Game, color: Color, t: f32, leaving: f32) {
    const FAR: f32 = 1100.0;
    // Sweeps in from the right and leaves to the left.
    let front = FAR - (t / 0.20).min(1.0) * FAR * 2.0;
    let back = FAR - leaving * leaving * FAR * 2.0;
    let half = BAND * 0.5;
    let strip = |top: f32, bottom: f32, ink: Color| {
        let (l, r) = (front, back);
        quad(
            [vec2(l, top), vec2(r, top), vec2(r, bottom), vec2(l, bottom)],
            ink,
        );
    };
    let deep = mix(color, Color::from_hex(0x0a1012), 0.62);
    strip(-half - 22.0, half + 22.0, INK);
    strip(-half - 12.0, half + 12.0, color);
    strip(-half, half, deep);
    // Speed lines, all rushing the same way.
    for n in 0..34 {
        let f = n as f32;
        let chance = |k: f32| (f * k).fract();
        let y = -half + 4.0 + (BAND - 14.0) * chance(0.618);
        let long = 160.0 + 420.0 * chance(0.271);
        let speed = 1500.0 + 1900.0 * chance(0.843);
        let x = FAR - (t * speed + chance(0.457) * 2600.0) % 2800.0;
        let (l, r) = (x.max(front), (x + long).min(back));
        if r > l {
            let thick = 2.0 + 5.0 * chance(0.139);
            let light = mix(color, WHITE, 0.35);
            draw_rectangle(l, y, r - l, thick, fade(light, 0.16 + 0.22 * chance(0.9)));
        }
    }
    let gone = leaving * leaving * 2400.0;
    // The scorer comes from the right, their name from the left.
    let slide = arrive((t - 0.10) / 0.42);
    let drift = t * 7.0;
    let face = vec2(1000.0 - 1310.0 * slide - drift - gone, -26.0);
    let (who, assist) = match game.last_goal {
        Some((scorer, assist)) => (Some(scorer), assist),
        None => (game.ball.kicker, None),
    };
    let own_goal = game.last_goal.is_none();
    if let Some(who) = who {
        let p = &game.players[who];
        // Copies that have not quite caught up.
        for echo in (1..4).rev() {
            let lag = (1.0 - slide).abs() * 210.0 * echo as f32;
            if lag > 6.0 {
                draw_circle(
                    face.x + lag,
                    face.y,
                    118.0 - echo as f32 * 14.0,
                    fade(color, 0.30 / echo as f32),
                );
            }
        }
        let turn = if own_goal { 0.35 } else { -LEAN };
        let pop = 1.0 + 0.10 * (1.0 - ((t - 0.3) / 0.25).clamp(0.0, 1.0));
        placed(face, turn, Vec2::splat(pop), || {
            draw_full_figure(p, Vec2::ZERO, 112.0);
        });
    }
    let words = arrive((t - 0.20) / 0.38);
    let x = -1500.0 + 1355.0 * words + drift - gone;
    let (small, name, below) = match who {
        Some(who) if !own_goal => {
            let p = &game.players[who];
            let goals = p.record.goals;
            let small = match goals {
                2 => "Two for them today",
                3 => "Hat-trick",
                g if g > 3 => "Somebody stop them",
                _ => "Goal",
            };
            let kind = archetype(p.role).name;
            let below = match assist {
                Some(a) => format!("{kind}, set up by {}", game.players[a].name),
                None => format!("{kind}, all alone"),
            };
            (small, p.name, below)
        }
        Some(who) => (
            "Own goal",
            game.players[who].name,
            "Wrong end of the pitch".to_owned(),
        ),
        None => ("Goal", "Own goal", String::new()),
    };
    let size = (700.0 / text_width(name, 100.0) * 100.0).min(168.0);
    let above = 52.0 - size * 0.72 - 12.0;
    slanted(small, vec2(x + 28.0, above), 34.0, mix(color, WHITE, 0.45));
    slanted(name, vec2(x + 6.0, 52.0 + 6.0), size, INK);
    slanted(name, vec2(x, 52.0), size, WHITE);
    slanted(&below, vec2(x - 10.0, 94.0), 28.0, TEXT);
    // The score rides on the band's lower edge.
    let score = format!("{} - {}", game.score[0], game.score[1]);
    let width = text_width(&score, 54.0) + 56.0;
    let left = 620.0 - width - 90.0 + 900.0 * (1.0 - arrive((t - 0.34) / 0.35)) - gone;
    let (top, low) = (half - 26.0, half + 44.0);
    quad(
        [
            vec2(left + 14.0, top),
            vec2(left + width + 14.0, top),
            vec2(left + width, low),
            vec2(left, low),
        ],
        WHITE,
    );
    slanted(&score, vec2(left + 32.0, low - 15.0), 54.0, INK);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_celebration_takes_the_same_time_at_any_speed_and_gathers_the_team() {
        for speed in 0..settings::SPEEDS.len() {
            let mut game = Game::new();
            game.settings.speed = speed;
            game.phase = Phase::GoalCelebration;
            game.kick_side = Side::Away;
            game.last_goal = Some((0, Some(1)));
            game.players[0].pos = vec2(1100.0, 300.0);
            game.celebration_timer = LENGTH;
            let mut seconds = 0.0;
            while game.celebration_timer > 0.0 {
                let dt = game.settings.tempo() / 60.0;
                update(&mut game, dt);
                seconds += 1.0 / 60.0;
            }
            assert!((seconds - LENGTH).abs() < 0.05);
            for i in 1..4 {
                let gap = game.players[i].pos.distance(game.players[0].pos);
                assert!((40.0..170.0).contains(&gap), "{gap}");
            }
            assert!(game.cues.contains(&Cue::Slam));
        }
    }
}
