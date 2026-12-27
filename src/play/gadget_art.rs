//! Draws what `gadgets` keeps track of. The pictures were modelled in Sculta: see
//! `assets/gear` for the gear and `assets/cup` for the cup.
use crate::ai::{nrm, own_goal};
use crate::gadgets::{FREEZE_WAIT, PORTAL_R, cutout_spot, portal_spot};
use crate::pen::{At, Pen, placed};
use crate::ui::fade;
use crate::*;
use std::f32::consts::{PI, TAU};

/// Columns of the gear sheets, in the order of `assets/gear/make.sh`.
#[derive(Clone, Copy)]
pub(crate) enum Gear {
    Mitts,
    Hopper,
    Periscope,
    Cone,
    Box,
    Honey,
    Horn,
    Octopus,
    Kraken,
    Portal,
    Wormhole,
    Ice,
    Mammoth,
    // These two stand on the pitch.
    Twin,
    Cube,
    // For those who shoot.
    Ram,
    Bin,
    Laser,
    Beret,
    Comet,
    Meteor,
    // The best cards of the second book.
    Dino,
    Castle,
    Queen,
    Skyline,
    Slots,
    Bull,
    Sphinx,
    Stunt,
    Crystal,
    Alarm,
    General,
    Matador,
    Soul,
    Light,
    Dark,
    Loot,
}
// How many of them the sheet has on one line. A line is two pictures high.
const COLUMNS: usize = 19;

thread_local! {
    static SHEETS: [Texture2D; 2] = [
        Texture2D::from_file_with_format(include_bytes!("../../assets/sprites/gear_128.png"), None),
        Texture2D::from_file_with_format(include_bytes!("../../assets/sprites/gear_320.png"), None),
    ];
    static CUP: Texture2D =
        Texture2D::from_file_with_format(include_bytes!("../../assets/sprites/cup.png"), None);
    // What the three leagues play for.
    static TROPHIES: Texture2D =
        Texture2D::from_file_with_format(include_bytes!("../../assets/sprites/trophies.png"), None);
}

/// One picture, two units to each side of `at`. `pixels` is how large a unit is on the
/// window, `size` how large it is here.
fn picture(gear: Gear, behind: bool, at: Vec2, size: Vec2, pixels: f32, turn: f32, tint: Color) {
    SHEETS.with(|sheets| {
        let sheet = &sheets[(pixels >= 40.0) as usize];
        let cell = sheet.width() / COLUMNS as f32;
        let line = gear as usize / COLUMNS * 2 + !behind as usize;
        let all = size * 4.0;
        let params = DrawTextureParams {
            dest_size: Some(all),
            source: Some(Rect::new(
                cell * (gear as usize % COLUMNS) as f32,
                cell * line as f32,
                cell,
                cell,
            )),
            rotation: turn,
            ..Default::default()
        };
        draw_texture_ex(sheet, at.x - all.x * 0.5, at.y - all.y * 0.5, tint, params);
    });
}

fn prop(gear: Gear, behind: bool, at: Vec2, size: Vec2, turn: f32, tint: Color) {
    let scale = fit_pitch(screen_width(), screen_height()).0;
    picture(gear, behind, at, size, size.y * scale, turn, tint);
}

impl Pen {
    /// Something from the gear sheets, worn by whoever this pen draws.
    pub(crate) fn wear(&self, gear: Gear) {
        let one = Vec2::ONE;
        picture(
            gear,
            self.behind,
            Vec2::ZERO,
            one,
            self.pixels(),
            0.0,
            WHITE,
        );
    }
}

/// The Moth Cup, turning. `height` is from the plinth to the feelers.
pub(crate) fn draw_cup(center: Vec2, height: f32, tint: Color) {
    cup((get_time() * 9.0) as usize % 24, center, height, tint);
}

/// The Moth Cup, or what one of the leagues has instead, standing still.
pub(crate) fn draw_trophy(league: Option<usize>, center: Vec2, height: f32, tint: Color) {
    match league {
        None => cup(0, center, height, tint),
        Some(league) => cell_of(&TROPHIES, league, center, height, tint),
    }
}

fn cup(frame: usize, center: Vec2, height: f32, tint: Color) {
    cell_of(&CUP, frame, center, height, tint);
}

// One picture of a sheet with eight to a row.
fn cell_of(
    sheet: &'static std::thread::LocalKey<Texture2D>,
    frame: usize,
    center: Vec2,
    height: f32,
    tint: Color,
) {
    let cell = 320.0;
    let size = height * 1.07;
    sheet.with(|sheet| {
        let (x, y) = ((frame % 8) as f32 * cell, (frame / 8) as f32 * cell);
        let params = DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            source: Some(Rect::new(x, y, cell, cell)),
            ..Default::default()
        };
        let corner = center - vec2(size, size) * 0.5;
        draw_texture_ex(sheet, corner.x, corner.y, tint, params);
    });
}

fn skin(p: &Player) -> (Color, Color) {
    if p.has(Ability::Kraken) {
        (Color::from_hex(0x1f7a80), Color::from_hex(0x8ff5d2))
    } else {
        (Color::from_hex(0x9a5bd0), Color::from_hex(0xe9c6ff))
    }
}

fn arm(pen: &Pen, points: &[At], from: f32, to: f32, colors: (Color, Color)) {
    pen.line(points, from, to, colors.0);
    let last = points.len() - 1;
    for (i, (x, y)) in points.iter().enumerate().skip(2).step_by(2) {
        let wide = from + (to - from) * i as f32 / last as f32;
        pen.disc(*x, *y, wide * 0.27, colors.1);
    }
}

/// The tentacles they have left, waving behind the body.
pub(crate) fn draw_tentacles(p: &Player, center: Vec2, radius: f32) {
    let busy = p.gear.lash.is_some() as u32;
    let count = p.gear.tentacles.saturating_sub(busy);
    if count == 0 || !p.has(Ability::Octopus) {
        return;
    }
    let colors = skin(p);
    Pen::on(center, radius, true, |pen| {
        // Alternating left and right, from the top down.
        for n in 0..count {
            let side = if n % 2 == 0 { -1.0 } else { 1.0 };
            let base = -0.75 + (n / 2) as f32 * 0.70;
            let points: Vec<At> = (0..9)
                .map(|i| {
                    let d = i as f32 / 8.0;
                    let wave = (pen.time * 2.4 + n as f32 * 1.4 - d * 3.4).sin();
                    let turn = base + wave * 0.42 * d;
                    let out = 0.55 + d * 1.35;
                    (side * turn.cos() * out, turn.sin() * out + 0.05)
                })
                .collect();
            arm(pen, &points, 0.38, 0.09, colors);
        }
    });
}

/// The one that is out: dead straight on its way to the ball, curling on the way back.
fn draw_lash(p: &Player) {
    let Some(lash) = p.gear.lash else {
        return;
    };
    let colors = skin(p);
    let tip = p.pos.lerp(lash.tip, lash.back);
    let way = tip - p.pos;
    let slack = 1.0 - lash.back;
    let striking = lash.back >= 1.0;
    if striking {
        // Air it tears through.
        for n in [-1.0, 1.0] {
            let side = nrm(way).perp() * n * 13.0;
            let (a, b) = (tip - way * 0.45 + side, tip - nrm(way) * 12.0 + side * 0.6);
            draw_line(a.x, a.y, b.x, b.y, 2.5, fade(WHITE, 0.55));
        }
    }
    Pen::on(p.pos, PLAYER_R, false, |pen| {
        let points: Vec<At> = (0..=16)
            .map(|i| {
                let d = i as f32 / 16.0;
                let wave = (d * TAU * 1.5 - pen.time * 26.0).sin() * (d * PI).sin();
                let at = way * d + nrm(way).perp() * wave * (5.0 + 34.0 * slack);
                (at.x / PLAYER_R, at.y / PLAYER_R)
            })
            .collect();
        arm(pen, &points, 0.52, 0.24, colors);
        let end = way / PLAYER_R;
        pen.ball(end.x, end.y, 0.42, colors.0);
        pen.disc(end.x, end.y, 0.18, colors.1);
    });
}

fn draw_honey(side: Side) {
    let goal = own_goal(side);
    let out = side.sign();
    let deep = (W - 64.0) * 0.14;
    let half = (H - 68.0) * 0.215;
    let amber = Color::from_rgba(255, 178, 30, 70);
    let x = if out > 0.0 { goal.x } else { goal.x - deep };
    draw_rectangle(x, goal.y - half, deep, half * 2.0, amber);
    // It runs over the line of the box here and there.
    for n in 0..9 {
        let y = goal.y - half + half * 2.0 * (n as f32 + 0.5) / 9.0;
        let r = 9.0 + (n * 5 % 7) as f32 * 1.9;
        draw_circle(goal.x + out * deep, y, r, amber);
    }
    let shine = Color::from_rgba(255, 236, 160, 90);
    for n in 0..7 {
        let at = vec2(
            goal.x + out * (24.0 + (n * 37 % 120) as f32),
            goal.y - half + 22.0 + (n * 83 % 260) as f32,
        );
        draw_ellipse(at.x, at.y, 12.0, 4.0, -24.0, shine);
    }
}

fn draw_portal(at: Vec2, worm: bool, open: f32) {
    let (gear, deep, light) = if worm {
        (Gear::Wormhole, 0x2a1040, 0xe08cff)
    } else {
        (Gear::Portal, 0x0c2140, 0x7cd0ff)
    };
    let time = get_time() as f32;
    let (wide, high) = (PORTAL_R * 0.52 * open, PORTAL_R * open);
    let light = Color::from_hex(light);
    placed(at, 0.0, vec2(wide / high.max(0.01), 1.0), || {
        draw_poly(0.0, 0.0, 40, high * 0.95, 0.0, Color::from_hex(deep));
        // Three arms going down the drain.
        for arm in 0..3 {
            let mut last = Vec2::ZERO;
            for step in 1..=14 {
                let d = step as f32 / 14.0;
                let turn = arm as f32 * TAU / 3.0 + time * 4.0 - d * 3.6;
                let next = Vec2::from_angle(turn) * high * 0.9 * d;
                draw_line(
                    last.x,
                    last.y,
                    next.x,
                    next.y,
                    3.5 * d,
                    fade(light, 0.8 * d),
                );
                last = next;
            }
        }
    });
    // The ring of the picture is 1.46 units across its middle.
    prop(gear, true, at, vec2(wide, high) / 1.46, 0.0, WHITE);
}

/// Everything that belongs to the pitch, below the players.
pub(crate) fn draw_on_pitch(game: &Game) {
    for i in [4, 9] {
        let p = &game.players[i];
        if p.has(Ability::HoneyTrap) {
            draw_honey(p.side);
        }
        if let Some(at) = portal_spot(game, i) {
            let worm = p.has(Ability::Wormhole);
            draw_portal(at, worm, 1.0);
            if let Some((exit, left)) = p.gear.exit {
                draw_portal(exit, worm, (left * 5.0).min(1.0));
            }
        }
        if let Some(at) = cutout_spot(p) {
            draw_ellipse(at.x, at.y + 23.0, 15.0, 5.0, 0.0, fade(BLACK, 0.28));
            prop(Gear::Twin, false, at, Vec2::splat(18.0), 0.0, WHITE);
        }
        if let Some((at, since)) = p.gear.fallen {
            // Tips over backwards and stays there.
            let share = (since * 5.0).min(1.0);
            let turn = -p.side.sign() * share * share * 1.45;
            let seen = 1.0 - 0.35 * share;
            let color = fade(WHITE, seen);
            prop(Gear::Twin, false, at, Vec2::splat(18.0), turn, color);
        }
    }
}

/// Everything above the players: the tentacle that is out, ice and noise.
pub(crate) fn draw_over_players(game: &Game) {
    for p in &game.players {
        draw_lash(p);
        if p.iced > 0.0 {
            let color = fade(WHITE, (p.iced * 3.0).min(0.72));
            prop(Gear::Cube, false, p.pos, Vec2::splat(23.0), 0.0, color);
        }
        if p.has(Ability::Foghorn) && p.hit_scale > 0.0 {
            for ring in 0..3 {
                let grown = (0.35 - p.hit_scale) * 330.0 + ring as f32 * 22.0 + 30.0;
                let color = Color::from_rgba(255, 224, 130, 255);
                let color = fade(color, (p.hit_scale * 2.4).min(0.8));
                draw_poly_lines(p.pos.x, p.pos.y, 48, grown, 0.0, 4.0, color);
            }
        }
        if p.has(Ability::DeepFreeze) && p.gear.chill <= 0.0 {
            // Cold and ready.
            let time = get_time() as f32;
            for n in 0..5 {
                let turn = time * 0.7 + n as f32 * TAU / 5.0;
                let at = p.pos + Vec2::from_angle(turn) * 32.0;
                let color = Color::from_rgba(210, 242, 255, 230);
                for arm in 0..3 {
                    let way = Vec2::from_angle(turn + arm as f32 * PI / 3.0) * 4.5;
                    draw_line(
                        at.x - way.x,
                        at.y - way.y,
                        at.x + way.x,
                        at.y + way.y,
                        1.6,
                        color,
                    );
                }
            }
        }
    }
}

/// Round the ball, so drawn after it.
pub(crate) fn draw_ice(game: &Game) {
    if game.ball.frozen > 0.0 {
        let at = game.ball.pos;
        // Shakes just before it cracks.
        let late = (0.35 - game.ball.frozen).max(0.0) * 9.0;
        let shake = (get_time() as f32 * 60.0).sin() * late;
        let color = fade(WHITE, 0.82);
        let at = at + vec2(shake, 0.0);
        prop(Gear::Cube, false, at, Vec2::splat(15.0), 0.0, color);
    }
}

/// What is left of an ability right now, for whoever looks at a player.
pub(crate) fn left_of(p: &Player, ability: Ability) -> Option<String> {
    match ability {
        Ability::Octopus => Some(format!("{} left", p.gear.tentacles)),
        Ability::DeepFreeze if p.gear.chill > 0.0 => {
            Some(format!("ready in {:.0}", p.gear.chill.min(FREEZE_WAIT)))
        }
        Ability::NineLives if p.lives > 0 => Some("ready".to_owned()),
        _ => None,
    }
}
