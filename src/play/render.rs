//! Draws a match: the pitch, the players in their kits, the HUD and the aim cues.
use crate::abilities::DECOY_LIFE;
use crate::ai::nrm;
use crate::controls::{next_player, planned_kick, teammate_has_ball};
use crate::cosmetics::{Leg, Slot, draw_leg, draw_on_body, draw_over, worn};
use crate::diagnostics::report;
use crate::dribble::{self, Move};
use crate::duel::{max_pressure, pressers, slide_hit, slide_target, tackle_zone};
use crate::passing::{arc_point, kick_cone, over_the_bar};
use crate::pen::{Pen, placed, turned};
use crate::squad::{FORMATIONS, archetype};
use crate::ui::{
    ACCENT, BASE, GOOD, HOVER, LINE, MUTED, PANEL, SOFT, TEXT, draw_centered, draw_label,
    draw_right, draw_text, fade, round_line, round_rect, text_width,
};
use crate::*;

// Each layout is defined once and used for both drawing and clicking.
pub(crate) fn formation_button() -> Rect {
    Rect::new(W - 376.0, 4.0, 176.0, 28.0)
}

pub(crate) fn switch_button() -> Rect {
    Rect::new(W - 192.0, 4.0, 184.0, 28.0)
}

fn draw_button_panel(area: Rect, mouse: Vec2) {
    let fill = if area.contains(mouse) { HOVER } else { PANEL };
    round_rect(area, 7.0, fade(fill, 0.92));
    round_line(area, 7.0, 1.0, LINE);
}

// ---- Kits. Every look was modelled in Sculta (`assets/kits`) and has three layers:
// what is behind the body, the body, and what goes over the face.
#[derive(Clone, Copy)]
enum Layer {
    Behind,
    Body,
    Front,
}

thread_local! {
    static KITS: [Texture2D; 2] = [
        Texture2D::from_file_with_format(include_bytes!("../../assets/sprites/kits_128.png"), None),
        Texture2D::from_file_with_format(include_bytes!("../../assets/sprites/kits_320.png"), None),
    ];
}

// Kit 0 is the plain body, tinted by archetype. The teams follow, then their stars.
const KIT_COLUMNS: usize = teams::TEAMS.len() + 2;

fn draw_layer(kit: usize, layer: Layer, center: Vec2, radius: f32, tint: Color) {
    if let Some(boss) = kit.checked_sub(teams::DRAWN_KITS) {
        match layer {
            // A plain body in their colour, and everything else on top of it.
            Layer::Body => draw_layer(0, layer, center, radius, bosses::BOSSES[boss].color),
            Layer::Behind | Layer::Front => {
                costumes::draw(boss, center, radius, matches!(layer, Layer::Behind));
            }
        }
        return;
    }
    KITS.with(|sheets| {
        let small = radius * fit_pitch(screen_width(), screen_height()).0 < 40.0;
        let sheet = &sheets[if small { 0 } else { 1 }];
        let cell = sheet.width() / KIT_COLUMNS as f32;
        // A cell is four radii wide, so hair and arms have room round the body.
        let size = radius * 4.0;
        draw_texture_ex(
            sheet,
            center.x - size * 0.5,
            center.y - size * 0.5,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                source: Some(Rect::new(
                    cell * kit as f32,
                    cell * layer as usize as f32,
                    cell,
                    cell,
                )),
                ..Default::default()
            },
        );
    });
}

// What sticks out behind a player. Bare arms come in different skin tones.
fn draw_behind(p: &Player, center: Vec2, radius: f32) {
    const TONES: [Color; 5] = [
        Color::from_hex(0xffffff),
        Color::from_hex(0x9c7a6a),
        Color::from_hex(0xe6cdbd),
        Color::from_hex(0x74584c),
        Color::from_hex(0xf6e2d4),
    ];
    let bare_arms = teams::TEAMS
        .get(p.kit.wrapping_sub(1))
        .is_some_and(|t| t.bare_arms);
    let tint = if bare_arms {
        TONES[p.number % 5]
    } else {
        WHITE
    };
    draw_layer(p.kit, Layer::Behind, center, radius, tint);
    cosmetics::draw_behind(p, center, radius);
}

// Body, face, number and headwear. `turn` is how far they have spun away from us.
fn draw_figure(p: &Player, center: Vec2, radius: f32, turn: f32, number: bool) {
    let scale = radius / PLAYER_R;
    if p.flash_timer > 0.0 {
        draw_layer(0, Layer::Body, center, radius, WHITE);
    } else {
        let tint = if p.kit == 0 {
            role_color(p.role)
        } else {
            WHITE
        };
        draw_layer(p.kit, Layer::Body, center, radius, tint);
        if p.kit == 0 {
            // Lifts the shaded lower half, so the number stands out from it.
            draw_circle(center.x, center.y, radius * 0.96, fade(tint, 0.5));
        }
    }
    if p.side == Side::Home {
        // Smooth at any size, and under whatever they wear.
        let width = (radius * 0.12).max(2.0);
        draw_poly_lines(center.x, center.y, 48, radius, 0.0, width, home_color());
    }
    draw_on_body(p, center, radius);
    let face = center.x + turn.sin() * radius * 0.62;
    let width = turn.cos();
    if width > 0.05 {
        for side in [-1.0, 1.0] {
            let eye = vec2(face + side * 5.6 * scale * width, center.y - 4.0 * scale);
            draw_circle(eye.x, eye.y, 3.4 * scale, Color::from_hex(0xf6f7f2));
            draw_circle(
                eye.x,
                eye.y + 0.4 * scale,
                1.9 * scale,
                Color::from_hex(0x15201f),
            );
        }
    }
    draw_layer(p.kit, Layer::Front, center, radius, WHITE);
    draw_over(p, center, radius, width > 0.05);
    if number || width < 0.0 {
        let dark = worn(p, Slot::Back).is_some_and(|c| c.title == "Dragon of Darkness");
        let ink = if p.kit == 0 && !dark {
            Color::from_hex(0x0f201f)
        } else {
            WHITE
        };
        let label = if p.keeper {
            "GK".to_owned()
        } else {
            p.number.to_string()
        };
        let baseline = center.y + 13.0 * scale;
        draw_centered(&label, center.x, baseline, 15.0 * scale, ink);
    }
}

/// The look of one of the teams, without a shirt number.
pub(crate) fn draw_team_face(team: usize, center: Vec2, radius: f32) {
    let stats = Stats::field();
    let mut p = Player::new("", 0, Side::Away, PlayerRole::Striker, stats);
    p.kit = teams::kit_of(team);
    draw_behind(&p, center, radius);
    draw_figure(&p, center, radius, 0.0, false);
}

/// Somebody without anything their cards gave them, where there is no room for more.
fn draw_shirt(p: &Player, center: Vec2, radius: f32) {
    let mut plain = Player::new(p.name, p.number, p.side, p.role, p.stats);
    plain.kit = p.kit;
    draw_portrait(&plain, center, radius);
}

/// A still picture of a player for menus and tables.
pub(crate) fn draw_portrait(p: &Player, center: Vec2, radius: f32) {
    let radius = radius * cosmetics::snug(p);
    draw_behind(p, center, radius);
    if worn(p, Slot::Legs).is_some() {
        draw_standing_legs(p, center, radius);
    }
    draw_figure(p, center, radius, 0.0, true);
}

/// The left `shown` share of the pitch, drawn into `area` as a tactics board.
pub(crate) fn draw_pitch_lines(area: Rect, shown: f32) {
    let at = |x: f32, y: f32| vec2(area.x + area.w * x / shown, area.y + area.h * y);
    let unit = area.h;
    round_rect(area, 14.0, Color::from_hex(0x1f6843));
    let line = Color::from_rgba(226, 243, 222, 120);
    let half = at(0.5, 0.0);
    draw_line(half.x, area.y, half.x, area.y + area.h, 2.0, line);
    draw_circle_lines(half.x, area.y + area.h * 0.5, unit * 0.14, 2.0, line);
    for (width, height) in [(0.14, 0.43), (0.053, 0.215)] {
        let corner = at(0.0, 0.5 - height * 0.5);
        let across = area.w * width / shown;
        draw_rectangle_lines(corner.x, corner.y, across, unit * height, 4.0, line);
    }
    round_line(area, 14.0, 2.0, line);
}

/// The lines every pitch has, whatever it is painted on.
pub(crate) fn draw_markings(line: Color) {
    let (w, h) = (W, H);
    let left = 32.;
    let top = 34.;
    let width = w - 64.;
    let height = h - 68.;
    draw_rectangle_lines(left, top, width, height, 2., line);
    draw_line(w * 0.5, top, w * 0.5, h - top, 2., line);
    draw_circle_lines(w * 0.5, h * 0.5, h * 0.13, 2., line);
    draw_circle(w * 0.5, h * 0.5, 3., line);
    let box_w = width * 0.14;
    let box_h = height * 0.43;
    draw_rectangle_lines(left, h * 0.5 - box_h * 0.5, box_w, box_h, 2., line);
    draw_rectangle_lines(
        w - left - box_w,
        h * 0.5 - box_h * 0.5,
        box_w,
        box_h,
        2.,
        line,
    );
    draw_rectangle_lines(
        left,
        h * 0.5 - box_h * 0.25,
        box_w * 0.38,
        box_h * 0.5,
        2.,
        line,
    );
    draw_rectangle_lines(
        w - left - box_w * 0.38,
        h * 0.5 - box_h * 0.25,
        box_w * 0.38,
        box_h * 0.5,
        2.,
        line,
    );
}

pub(crate) fn draw_goals() {
    let (w, h, left) = (W, H, 32.0);
    let mouth = h * 0.30;
    let goal_depth = 30.0;
    let goal_top = h * 0.5 - mouth * 0.5;
    let net_fill = Color::from_rgba(229, 246, 225, 42);
    let net_line = Color::from_rgba(225, 242, 225, 125);
    let frame = Color::from_rgba(242, 250, 234, 245);
    for (x, dir) in [(left, -1.0), (w - left, 1.0)] {
        let net_x = if dir < 0.0 { x - goal_depth } else { x };
        draw_rectangle(net_x, goal_top, goal_depth, mouth, net_fill);
        for column in 1..6 {
            let gx = x + dir * goal_depth * column as f32 / 6.0;
            draw_line(gx, goal_top, gx, goal_top + mouth, 1.0, net_line);
        }
        for row in 1..7 {
            let gy = goal_top + mouth * row as f32 / 7.0;
            draw_line(net_x, gy, net_x + goal_depth, gy, 1.0, net_line);
        }
        draw_rectangle_lines(net_x, goal_top, goal_depth, mouth, 4.0, frame);
        // Draw the goal-line crossbar and both side posts as a bright, thick frame.
        draw_line(x, goal_top, x, goal_top + mouth, 6.0, frame);
        draw_circle(net_x, goal_top, 3.0, frame);
        draw_circle(net_x, goal_top + mouth, 3.0, frame);
    }
}

pub(crate) fn home_color() -> Color {
    Color::from_rgba(75, 185, 255, 255)
}

pub(crate) fn side_color(game: &Game, side: Side) -> Color {
    if side == Side::Home {
        home_color()
    } else {
        game.opponent().color
    }
}

pub(crate) fn role_color(role: PlayerRole) -> Color {
    match role {
        PlayerRole::Striker => Color::from_hex(0xff6f61),
        PlayerRole::Poacher => Color::from_hex(0xff9f45),
        PlayerRole::Sniper => Color::from_hex(0xff9ec4),
        PlayerRole::Playmaker => Color::from_hex(0x5fdde0),
        PlayerRole::Winger => Color::from_hex(0xf8da6b),
        PlayerRole::Trickster => Color::from_hex(0xe07bf0),
        PlayerRole::Engine => Color::from_hex(0xb8e65c),
        PlayerRole::Enforcer => Color::from_hex(0x7fa2ff),
        PlayerRole::Anchor => Color::from_hex(0xb191f4),
        PlayerRole::Sweeper => Color::from_hex(0x62d69a),
        PlayerRole::Keeper => Color::from_hex(0xdfe8d8),
        PlayerRole::Wall => Color::from_hex(0xe0a586),
        PlayerRole::Acrobat => Color::from_hex(0xff8fb3),
        PlayerRole::Rover => Color::from_hex(0x9ad7ff),
    }
}

/// The sign of an archetype on a disc in its colour, the same everywhere in the game.
pub(crate) fn draw_role_badge(role: PlayerRole, center: Vec2, radius: f32) {
    let ink = Color::from_hex(0x10181a);
    Pen::on(center, radius, false, |pen| {
        pen.disc(0.0, 0.0, 1.22, ink);
        pen.disc(0.0, 0.0, 1.0, role_color(role));
        let bar = |points: &[(f32, f32)], width: f32| pen.ribbon(points, width, width, ink);
        let circle = |r: f32, width: f32| {
            let points: Vec<(f32, f32)> = (0..=20)
                .map(|i| turned((r, 0.0), std::f32::consts::TAU * i as f32 / 20.0))
                .collect();
            pen.ribbon(&points, width, width, ink);
        };
        match role {
            // A shot going up.
            PlayerRole::Striker => {
                bar(&[(0.0, 0.62), (0.0, -0.30)], 0.30);
                pen.flat(&[(-0.52, -0.08), (0.0, -0.72), (0.52, -0.08)], ink);
            }
            // The goal they never leave.
            PlayerRole::Poacher => {
                bar(
                    &[(-0.58, 0.46), (-0.58, -0.42), (0.58, -0.42), (0.58, 0.46)],
                    0.22,
                );
                pen.disc(0.0, 0.20, 0.27, ink);
            }
            PlayerRole::Sniper => {
                circle(0.46, 0.18);
                for turn in 0..4 {
                    let turn = turn as f32 * std::f32::consts::FRAC_PI_2;
                    bar(
                        &[turned((0.40, 0.0), turn), turned((0.80, 0.0), turn)],
                        0.18,
                    );
                }
            }
            // Three people and the passes between them.
            PlayerRole::Playmaker => {
                let spots = [(-0.52, 0.38), (0.0, -0.50), (0.52, 0.38)];
                bar(&spots, 0.14);
                bar(&[spots[2], spots[0]], 0.14);
                spots.iter().for_each(|(x, y)| pen.disc(*x, *y, 0.25, ink));
            }
            PlayerRole::Winger => {
                for x in [-0.42, 0.14] {
                    bar(&[(x, -0.48), (x + 0.40, 0.0), (x, 0.48)], 0.24);
                }
            }
            PlayerRole::Trickster => {
                bar(
                    &[(-0.62, 0.40), (-0.22, -0.42), (0.20, 0.42), (0.60, -0.42)],
                    0.24,
                );
            }
            PlayerRole::Engine => {
                circle(0.40, 0.30);
                for tooth in 0..6 {
                    let turn = tooth as f32 * std::f32::consts::TAU / 6.0;
                    bar(
                        &[turned((0.45, 0.0), turn), turned((0.72, 0.0), turn)],
                        0.24,
                    );
                }
            }
            // A dumbbell.
            PlayerRole::Enforcer => {
                bar(&[(-0.40, 0.0), (0.40, 0.0)], 0.20);
                for x in [-0.46, 0.46] {
                    bar(&[(x, -0.40), (x, 0.40)], 0.30);
                }
            }
            PlayerRole::Anchor => {
                bar(&[(0.0, -0.40), (0.0, 0.58)], 0.20);
                bar(&[(-0.30, -0.16), (0.30, -0.16)], 0.18);
                bar(
                    &[
                        (-0.56, 0.16),
                        (-0.34, 0.50),
                        (0.0, 0.62),
                        (0.34, 0.50),
                        (0.56, 0.16),
                    ],
                    0.20,
                );
                pen.disc(0.0, -0.52, 0.18, ink);
            }
            // A shield.
            PlayerRole::Sweeper => pen.flat(
                &[
                    (0.0, -0.66),
                    (0.54, -0.44),
                    (0.50, 0.14),
                    (0.0, 0.68),
                    (-0.50, 0.14),
                    (-0.54, -0.44),
                ],
                ink,
            ),
            // A glove.
            PlayerRole::Keeper => {
                pen.oval_flat(0.0, 0.24, 0.42, 0.40, 0.0, ink);
                for (x, top) in [(-0.30, -0.46), (0.0, -0.60), (0.30, -0.46)] {
                    bar(&[(x, 0.10), (x, top)], 0.22);
                }
                bar(&[(-0.36, 0.26), (-0.62, 0.0)], 0.20);
            }
            // Bricks.
            PlayerRole::Wall => {
                for (x, y, wide) in [
                    (-0.34, -0.40, 0.56),
                    (0.34, -0.40, 0.56),
                    (0.0, 0.0, 0.60),
                    (-0.52, 0.0, 0.26),
                    (0.52, 0.0, 0.26),
                    (-0.34, 0.40, 0.56),
                    (0.34, 0.40, 0.56),
                ] {
                    bar(&[(x - wide * 0.5, y), (x + wide * 0.5, y)], 0.29);
                }
            }
            // Somebody in the middle of a somersault.
            PlayerRole::Acrobat => {
                bar(
                    &[(-0.62, 0.42), (-0.40, -0.24), (0.10, -0.46), (0.46, -0.10)],
                    0.24,
                );
                bar(&[(-0.20, -0.38), (-0.06, 0.24)], 0.20);
                pen.disc(0.44, 0.30, 0.24, ink);
            }
            // A compass needle.
            PlayerRole::Rover => {
                circle(0.62, 0.13);
                pen.flat(&[(0.40, -0.40), (0.14, 0.14), (-0.14, -0.14)], ink);
                pen.flat(&[(-0.40, 0.40), (0.14, 0.14), (-0.14, -0.14)], ink);
            }
        }
    });
}

pub(crate) fn upgrade_color(stat: UpgradeStat) -> Color {
    match stat {
        UpgradeStat::Shot => Color::from_rgba(255, 135, 104, 255),
        UpgradeStat::Dribble => Color::from_rgba(250, 215, 112, 255),
        UpgradeStat::Pass => Color::from_rgba(107, 222, 229, 255),
        UpgradeStat::Tackle => Color::from_rgba(201, 137, 232, 255),
        UpgradeStat::Physique => Color::from_rgba(240, 159, 111, 255),
        UpgradeStat::Speed => Color::from_rgba(140, 226, 134, 255),
        UpgradeStat::Stamina => Color::from_rgba(144, 214, 183, 255),
        UpgradeStat::Vision | UpgradeStat::Iq => Color::from_rgba(130, 192, 255, 255),
        UpgradeStat::Composure => Color::from_rgba(255, 185, 218, 255),
        UpgradeStat::Dive => Color::from_rgba(125, 206, 244, 255),
        UpgradeStat::Hands => Color::from_rgba(158, 241, 180, 255),
        UpgradeStat::Height => Color::from_rgba(245, 204, 125, 255),
        UpgradeStat::Agility => Color::from_rgba(156, 235, 228, 255),
        UpgradeStat::Reaction => Color::from_rgba(247, 157, 173, 255),
    }
}

// Legs for someone who stands still.
fn draw_standing_legs(p: &Player, center: Vec2, radius: f32) {
    Pen::on(center, radius, false, |pen| {
        for side in [-1.0, 1.0] {
            let leg = Leg {
                hip: (side * 0.36, 0.45),
                foot: (side * 0.40, 1.34),
                side,
            };
            draw_leg(p, pen, leg);
        }
    });
}

/// The whole figure from head to toe, for the upgrade cards.
pub(crate) fn draw_full_figure(p: &Player, center: Vec2, radius: f32) {
    draw_behind(p, center, radius);
    draw_standing_legs(p, center, radius);
    draw_figure(p, center, radius, 0.0, true);
}

// Drawn before the body, so only the lower legs and feet show around its edge.
fn draw_legs(p: &Player, idx: usize, center: Vec2, r: f32, has_ball: bool) {
    let time = get_time() as f32;
    let speed = p.vel.length();
    let heading = if speed > 12.0 { nrm(p.vel) } else { p.facing };
    let tempo = if p.is_sprinting { 22.0 } else { 15.0 };
    let touching_ball = has_ball && p.dribble_cooldown > 0.55;
    for leg in [-1.0_f32, 1.0] {
        let hip = center + vec2(leg * r * 0.36, r * 0.45);
        let foot = if p.slide_timer > 0.0 {
            center + p.slide_dir * r * 1.5 + p.slide_dir.perp() * leg * r * 0.28
        } else if p.kick_timer > 0.0 && leg > 0.0 {
            // Swing through the ball, then come back under the body.
            let swing = (p.kick_timer / 0.28 * std::f32::consts::PI).sin();
            center + vec2(leg * r * 0.36, r * 1.34).lerp(p.facing * r * 1.5, swing)
        } else {
            let phase = time * tempo + idx as f32 * 1.7 + leg * std::f32::consts::FRAC_PI_2;
            let (stride, lift) = if speed > 12.0 || touching_ball {
                (phase.sin() * r * 0.42, phase.cos().max(0.0) * r * 0.20)
            } else {
                (0.0, 0.0)
            };
            center + vec2(leg * r * 0.36, r * 1.34 - lift) + heading * stride * vec2(1.0, 0.45)
        };
        let unit = |at: Vec2| ((at.x - center.x) / r, (at.y - center.y) / r);
        let leg = Leg {
            hip: unit(hip),
            foot: unit(foot),
            side: leg,
        };
        Pen::on(center, r, false, |pen| draw_leg(p, pen, leg));
    }
}

// The carrier's pressure bar. Its length is their strength, and the marked end is
// the tackle zone of the defender that matters: yours, or the closest opponent.
fn draw_pressure_bar(game: &Game) {
    let Some(c) = game.ball.carrier.filter(|c| !game.players[*c].protected()) else {
        return;
    };
    let near = pressers(game, c);
    let charging = game.tackle_charge.is_some();
    if game.pressure <= 1.0 && !charging {
        return;
    }
    let p = &game.players[c];
    let defending = p.side == Side::Away;
    let defender = if defending {
        Some(game.selected)
    } else {
        near.first().map(|(i, _)| *i)
    };
    let strain = game.strain().min(1.0);
    let width = 0.80 * max_pressure(p);
    let mut y = p.pos.y - PLAYER_R - 30.0;
    if y < 40.0 {
        // No room above them by the top line.
        y = p.pos.y + PLAYER_R + 26.0;
    }
    let x = p.pos.x - width * 0.5;
    let back = Color::from_rgba(8, 18, 20, 235);
    draw_rectangle(x - 3.0, y - 3.0, width + 6.0, 16.0, back);
    let fill = if strain < 0.4 {
        Color::from_rgba(126, 222, 128, 255)
    } else if strain < 0.7 {
        Color::from_rgba(250, 206, 92, 255)
    } else {
        Color::from_rgba(255, 98, 84, 255)
    };
    let zone = defender.map(|d| tackle_zone(&game.players[d]));
    if let Some(zone) = zone {
        let zone_color = Color::from_rgba(255, 98, 84, 95);
        draw_rectangle(x + width * zone, y, width * (1.0 - zone), 10.0, zone_color);
    }
    draw_rectangle(x, y, width * strain, 10.0, fill);
    let Some(zone) = zone else {
        return;
    };
    let mut wins = false;
    if defending {
        // How far the slide would push the bar if it were let go now.
        let power = game.tackle_charge.unwrap_or(0.0);
        let hit = slide_hit(&game.players[game.selected], power) / max_pressure(p);
        if charging {
            let reach = hit.min(1.0 - strain);
            let ghost = Color::from_rgba(255, 255, 255, 170);
            draw_rectangle(x + width * strain, y, width * reach, 10.0, ghost);
        }
        let close = game.players[game.selected].pos.distance(p.pos) < 150.0;
        wins = close && strain + hit >= zone;
    }
    let zone_x = x + width * zone;
    draw_line(zone_x, y - 4.0, zone_x, y + 14.0, 2.5, WHITE);
    if wins {
        let label = if charging { "Let go" } else { "Tackle now" };
        let red = Color::from_rgba(255, 190, 120, 255);
        draw_label(label, p.pos.x, y - 11.0, 20.0, red);
    }
}

fn draw_stats(game: &Game) {
    let area = Rect::new(12.0, 150.0, 300.0, 566.0);
    round_rect(area, 12.0, fade(BASE, 0.93));
    for (row, line) in report(&[game.stats]).lines().enumerate() {
        let y = area.y + 24.0 + row as f32 * 19.5;
        let (name, values) = line.split_at(16);
        draw_text(name.trim(), area.x + 12.0, y, 18.0, WHITE);
        for (column, value) in values.split_whitespace().enumerate() {
            let right = area.x + 215.0 + column as f32 * 70.0;
            draw_text(value, right - text_width(value, 18.0), y, 18.0, WHITE);
        }
    }
}

// The sweep of the ball during a roulette, and the weave of a zigzag.
fn draw_skill_trail(p: &Player, center: Vec2) {
    if p.dribble_timer <= 0.0 || p.dribble_move == Move::Burst {
        return;
    }
    let ball = p.facing.to_angle() + dribble::ball_turn(p);
    let sweep = if p.dribble_move == Move::Roulette {
        -2.4
    } else {
        -dribble::ball_turn(p)
    };
    let ring = PLAYER_R + BALL_R;
    for step in 0..12 {
        let a = Vec2::from_angle(ball + sweep * step as f32 / 12.0) * ring + center;
        let b = Vec2::from_angle(ball + sweep * (step + 1) as f32 / 12.0) * ring + center;
        let color = Color::new(1.0, 1.0, 0.85, 0.85 * (1.0 - step as f32 / 12.0));
        draw_line(a.x, a.y, b.x, b.y, 9.0, color);
    }
}

// Part of a ring, clockwise from the top.
fn draw_arc_share(at: Vec2, radius: f32, width: f32, share: f32, color: Color) {
    let steps = (48.0 * share).ceil().max(1.0) as usize;
    let point = |n: usize, r: f32| {
        let turn = share * n as f32 / steps as f32 - 0.25;
        at + Vec2::from_angle(turn * std::f32::consts::TAU) * r
    };
    let (inner, outer) = (radius - width * 0.5, radius + width * 0.5);
    for n in 0..steps {
        let (a, b) = (point(n, inner), point(n, outer));
        let (c, d) = (point(n + 1, outer), point(n + 1, inner));
        draw_triangle(a, b, c, color);
        draw_triangle(a, c, d, color);
    }
}

// The breath a player has left, round them, where you are looking anyway. Yours is
// always there; your teammates' shows once they are tired.
fn draw_stamina(p: &Player, at: Vec2, radius: f32, yours: bool) {
    let left = p.stamina_now / 100.0;
    if !yours && left > 0.6 {
        return;
    }
    let color = match left {
        l if l > 0.55 => GOOD,
        l if l > 0.25 => Color::from_hex(0xf5b840),
        _ => ui::BAD,
    };
    // Blinks when there is almost nothing left.
    let blink = left < 0.15 && (get_time() as f32 * 9.0).sin() > 0.3;
    let color = if blink { WHITE } else { color };
    let (width, alpha) = if yours { (7.5, 1.0) } else { (4.0, 0.8) };
    let ring = radius + 14.0;
    draw_arc_share(at, ring, width + 3.0, 1.0, fade(BASE, 0.72 * alpha));
    draw_arc_share(at, ring, width, left, fade(color, alpha));
}

// `yours` is somebody the person at the mouse could be playing as.
fn draw_player(p: &Player, idx: usize, selected: usize, carrier: Option<usize>, yours: bool) {
    let time = get_time() as f32;
    let bob = if p.vel.length() > 15.0 {
        (time * if p.is_sprinting { 23.0 } else { 16.0 } + idx as f32).sin()
            * if p.is_sprinting { 3.5 } else { 2.4 }
    } else {
        (time * 2.0 + idx as f32).sin() * 0.8
    };
    let squash = 1.0 + p.hit_scale + if p.slide_timer > 0.0 { 0.12 } else { 0.0 };
    let radius = PLAYER_R * archetype(p.role).size;
    // Up in the air for a high ball: further from the grass and closer to the eye.
    let up = p.off_the_ground();
    let r = radius * squash * (1.0 + 0.13 * up);
    let y = p.pos.y + bob - 17.0 * up;
    let mouse = cursor_on_pitch();
    let hovering = yours && selected < 10 && p.pos.distance(mouse) < PLAYER_R * 1.6;
    if hovering && idx != selected {
        draw_circle_lines(
            p.pos.x,
            y,
            r + 4.0,
            1.5,
            Color::from_rgba(235, 255, 235, 185),
        );
    }
    if idx == selected {
        draw_circle(p.pos.x, y, r + 10., Color::from_rgba(255, 240, 151, 22));
        draw_circle_lines(p.pos.x, y, r + 6., 3., Color::from_rgba(255, 240, 151, 230));
    }
    let center = vec2(p.pos.x, y);
    if p.using(powers::Power::Vanish) {
        // Yours stay visible enough to play with.
        let seen = if p.side == Side::Home { 0.55 } else { 0.14 };
        draw_poly_lines(center.x, center.y, 40, r, 0.0, 2.0, fade(WHITE, seen));
        draw_circle(center.x, center.y, r, fade(WHITE, seen * 0.22));
        for side in [-5.6, 5.6] {
            draw_circle(center.x + side, center.y - 4.0, 2.6, fade(WHITE, seen));
        }
        return;
    }
    if selected < 10 {
        effects::draw_lift(p, center, r);
    }
    draw_behind(p, center, r);
    draw_legs(p, idx, center, r, carrier == Some(idx));
    let spinning = p.dribble_timer > 0.0;
    draw_figure(p, center, r, dribble::body_turn(p), !spinning);
    if p.stun_timer > 0.0 {
        for star in 0..3 {
            let angle = time * 5.0 + star as f32 * std::f32::consts::TAU / 3.0;
            let spot = vec2(
                p.pos.x + angle.cos() * r * 0.9,
                y - r - 5.0 + angle.sin() * 4.0,
            );
            draw_circle(spot.x, spot.y, 2.6, Color::from_rgba(255, 226, 122, 255));
        }
    }
    draw_skill_trail(p, vec2(p.pos.x, y));
    if p.role != PlayerRole::Keeper {
        draw_role_badge(p.role, center + vec2(-r * 0.92, r * 0.62), 7.0);
    }
    if yours && selected < 10 && idx != selected {
        draw_stamina(p, center, r, false);
        effects::draw_power(p, center, r, false);
    }
    if p.dive_timer > 0.0 {
        let direction = nrm(p.dive_dir);
        let start = vec2(p.pos.x, y) + direction * (r + 4.0);
        let end = start + direction * (28.0);
        draw_line(start.x, start.y, end.x, end.y, 3.0, WHITE);
        let side = vec2(-direction.y, direction.x) * 5.0;
        draw_triangle(
            end,
            end - direction * 11.0 + side,
            end - direction * 11.0 - side,
            WHITE,
        );
    }
    if p.slide_timer > 0.0 {
        let direction = nrm(p.slide_dir);
        let start = vec2(p.pos.x, y) + direction * (r + 2.0);
        let end = start + direction * (24.0);
        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            2.5,
            Color::from_rgba(255, 245, 188, 245),
        );
        let side = vec2(-direction.y, direction.x) * 4.0;
        draw_triangle(
            end,
            end - direction * 9.0 + side,
            end - direction * 9.0 - side,
            Color::from_rgba(255, 245, 188, 245),
        );
    }
}

/// The paths somebody has in play, with what is left of them right now.
fn cards_now(p: &Player) -> Vec<(usize, String)> {
    let mut paths = paths::sorted(p);
    paths.retain(|n| !upgrades::is_resting(p, *n));
    let line = |n: &usize| {
        let card = &p.cards[*n];
        match card.ability.and_then(|a| gadget_art::left_of(p, a)) {
            Some(left) => format!("{}  {left}", card.title),
            None => card.title.to_owned(),
        }
    };
    paths.iter().map(|n| (*n, line(n))).collect()
}

pub(crate) fn quality_color(quality: u8) -> Color {
    match quality {
        0 | 1 => Color::from_rgba(188, 206, 198, 255),
        2 => Color::from_rgba(112, 190, 255, 255),
        3 => Color::from_rgba(204, 140, 255, 255),
        4 => Color::from_rgba(255, 200, 84, 255),
        _ => Color::from_rgba(255, 122, 92, 255),
    }
}

// Cards of whoever is under the cursor, so opponents can be read too.
fn draw_ability_tooltip(game: &Game) {
    let cursor = cursor_on_pitch();
    let known = |p: &Player| p.side == Side::Away || !p.cards.is_empty();
    let under = |p: &&Player| p.pos.distance(cursor) < PLAYER_R * 1.6 && known(p);
    let Some(p) = game
        .players
        .iter()
        .find(under)
        .filter(|_| !game.aim && game.phase == Phase::Playing)
    else {
        return;
    };
    let lines = cards_now(p);
    let born = p.person.trait_names().replace('+', ", ");
    let height = if born.is_empty() { 60.0 } else { 84.0 } + 24.0 * lines.len() as f32;
    let x = (p.pos.x + 30.0).min(W - 250.0);
    let y = (p.pos.y - height - 10.0).max(40.0);
    let area = Rect::new(x, y, 240.0, height);
    round_rect(area, 10.0, fade(PANEL, 0.96));
    round_line(area, 10.0, 1.0, LINE);
    draw_text(p.name, x + 12.0, y + 26.0, 22.0, side_color(game, p.side));
    draw_role_badge(p.role, vec2(x + 20.0, y + 41.0), 7.0);
    draw_text(archetype(p.role).name, x + 36.0, y + 47.0, 18.0, SOFT);
    for (row, (n, line)) in lines.iter().enumerate() {
        let color = quality_color(p.cards[*n].quality);
        draw_text(line, x + 12.0, y + 69.0 + row as f32 * 24.0, 19.0, color);
    }
    if !born.is_empty() {
        let size = stage::fit(&born, 216.0, 18.0);
        draw_text(&born, x + 12.0, y + height - 13.0, size, MUTED);
    }
}

fn draw_decoys(game: &Game) {
    for decoy in &game.decoys {
        let p = &game.players[decoy.player];
        let fade = (decoy.life / DECOY_LIFE).clamp(0.0, 1.0) * 0.75;
        let ghost = Color::new(1.0, 1.0, 1.0, fade);
        let tint = if p.kit == 0 {
            role_color(p.role)
        } else {
            WHITE
        };
        let tint = Color { a: fade, ..tint };
        draw_layer(p.kit, Layer::Behind, decoy.pos, PLAYER_R, ghost);
        draw_layer(p.kit, Layer::Body, decoy.pos, PLAYER_R, tint);
        draw_layer(p.kit, Layer::Front, decoy.pos, PLAYER_R, ghost);
    }
}

// A team name in its colour, shrunk if it would run into the score.
fn draw_team_name(name: &str, x: f32, right: bool, color: Color) {
    let size = 21.0 * (156.0 / text_width(name, 21.0)).min(1.0);
    if right {
        draw_right(name, x, 26.0, size, color);
    } else {
        draw_text(name, x, 26.0, size, color);
    }
}

// Where the cards of the selected player are listed, while they are.
fn own_cards(game: &Game) -> Option<Rect> {
    let p = &game.players[game.selected];
    let count = cards_now(p).len();
    let height = 14.0 + 23.0 * count as f32;
    let near = |at: Vec2| at.x < 290.0 && at.y < 70.0 + height;
    let clear = count > 0 && !near(p.pos) && !near(game.ball.pos);
    clear.then(|| Rect::new(8.0, 38.0, 220.0, height))
}

/// What the cards in that list do, while the mouse is on them.
pub(crate) fn explain_hud(ui: &mut ui::Ui, game: &Game) {
    let Some(area) = own_cards(game) else {
        return;
    };
    if game.phase != Phase::Playing || game.paused || game.aim {
        return;
    }
    let p = &game.players[game.selected];
    for (row, (n, _)) in cards_now(p).iter().enumerate() {
        let line = Rect::new(area.x, 43.0 + row as f32 * 23.0, area.w, 23.0);
        ui.explain(line, || tips::of_owned(p, *n));
    }
}

// Everything sits in the strip above the pitch, so nobody ever plays underneath it.
fn draw_hud(game: &Game) {
    let x = W * 0.5;
    let strip = |x: f32, width: f32| {
        round_rect(Rect::new(x, 2.0, width, 30.0), 8.0, fade(BASE, 0.93));
    };
    strip(x - 238.0, 476.0);
    draw_shirt(&game.players[0], vec2(x - 220.0, 17.0), 11.0);
    draw_shirt(&game.players[5], vec2(x + 216.0, 18.0), 10.0);
    let away = game.opponent();
    draw_team_name(&game.team, x - 200.0, false, home_color());
    draw_team_name(away.name, x + 192.0, true, away.color);
    let score = format!("{} - {}", game.score[0], game.score[1]);
    draw_centered(&score, x, 27.0, 28.0, TEXT);
    let left = game.time_left.max(0.) as u32;
    let (clock, color) = if game.overtime {
        ("Next goal wins".to_owned(), ACCENT)
    } else {
        let color = if left < 15 { ACCENT } else { TEXT };
        (format!("{}:{:02}", left / 60, left % 60), color)
    };
    let width = text_width(&clock, 21.0) + 24.0;
    strip(x - 246.0 - width, width);
    draw_right(&clock, x - 258.0, 24.0, 21.0, color);

    let p = &game.players[game.selected];
    strip(8.0, 220.0);
    draw_text(p.name, 20.0, 24.0, 21.0, role_color(p.role));
    let stamina = p.stamina_now / 100.0;
    let bar = if stamina > 0.3 { GOOD } else { ui::BAD };
    let after = 32.0 + text_width(p.name, 21.0);
    ui::meter(after, 14.0, 216.0 - after, stamina, bar);
    // Their cards hang below it, out of the way when play comes near.
    if let Some(area) = own_cards(game) {
        round_rect(area, 8.0, fade(BASE, 0.80));
        for (row, (n, line)) in cards_now(p).iter().enumerate() {
            let y = 61.0 + row as f32 * 23.0;
            let card = &p.cards[*n];
            draw_text(line, 20.0, y, 19.0, quality_color(card.quality));
            if card.power.is_some() {
                let ready = p.power_wait <= 0.0;
                paths::small_key("F", vec2(area.x + area.w - 18.0, y - 6.0), 9.0, ready);
            }
        }
    }

    let formation = FORMATIONS[game.formations[0]].name;
    let switch_mode = match game.quick_switch_mode {
        QuickSwitchMode::Ball => "near ball",
        QuickSwitchMode::Cursor => "near cursor",
    };
    let mouse = cursor_on_pitch();
    for (area, key, text) in [
        (formation_button(), "Z/X", formation.to_owned()),
        (switch_button(), "E", format!("Switch {switch_mode}")),
    ] {
        draw_button_panel(area, mouse);
        draw_text(key, area.x + 10.0, area.y + 20.0, 17.0, MUTED);
        draw_right(&text, area.x + area.w - 10.0, area.y + 20.0, 17.0, TEXT);
    }
    if !game.settings.hints {
        return;
    }
    // What the mouse does right now, instead of every control at once.
    let ready = p.power.is_some() && p.power_wait <= 0.0;
    let help = if game.ball.carrier == Some(game.selected) {
        "Left click: point at the goal to shoot, anywhere else to pass there      Q: send a teammate there      Hold Space: kick it high      Right click: skill move"
    } else if teammate_has_ball(game) {
        "Left click a spot to ask for the ball there      Q: send a teammate there      E: take over the player with the ball"
    } else {
        "Hold right click, then let go: power tackle      E: switch player      Shift: sprint"
    };
    let help = match p.power.filter(|_| ready) {
        Some(power) => format!("{help}      F: {}", powers::title(power)),
        None => help.to_owned(),
    };
    draw_rectangle(0., H - 34., W, 34., fade(BASE, 0.88));
    let size = stage::fit(&help, W - 32.0, 20.0);
    draw_centered(&help, x, H - 11., size, SOFT);
}

// Says that an ability is back, over the middle of the pitch where eyes pass anyway.
fn draw_ready_note(game: &Game) {
    let Some((text, name, left)) = &game.ready_note else {
        return;
    };
    let seen = (left * 3.0).min(1.0) * ((2.2 - left) * 6.0).clamp(0.0, 1.0);
    let line = format!("{name}: {text}");
    let width = text_width(&line, 20.0) + 58.0;
    let area = Rect::new((W - width) * 0.5, 42.0 - 8.0 * (1.0 - seen), width, 34.0);
    round_rect(area, 17.0, fade(BASE, 0.90 * seen));
    let key = Rect::new(area.x + 8.0, area.y + 6.0, 22.0, 22.0);
    round_rect(key, 6.0, fade(ACCENT, seen));
    let ink = fade(Color::from_hex(0x171a10), seen);
    draw_centered("F", key.x + 11.0, key.y + 17.0, 19.0, ink);
    draw_text(&line, area.x + 40.0, area.y + 24.0, 20.0, fade(TEXT, seen));
}

fn draw_arrow(from: Vec2, to: Vec2, width: f32, head: f32, color: Color) {
    let dir = nrm(to - from);
    let start = from + dir * (PLAYER_R + 4.0);
    let end = from + dir * from.distance(to).max(60.0);
    let neck = end - dir * head;
    draw_line(start.x, start.y, neck.x, neck.y, width, color);
    let side = dir.perp() * head * 0.48;
    draw_triangle(end, neck + side, neck - side, color);
}

// The path a kick will take, ending in an arrowhead.
fn draw_path(from: Vec2, to: Vec2, bow: f32, width: f32, color: Color) {
    const STEPS: usize = 24;
    let to = from + nrm(to - from) * from.distance(to).max(60.0);
    let mut last = from;
    for step in 1..=STEPS {
        let point = arc_point(from, to, bow, step as f32 / STEPS as f32);
        if last.distance(from) > PLAYER_R {
            draw_line(last.x, last.y, point.x, point.y, width, color);
        }
        if step == STEPS {
            let direction = nrm(point - last);
            let side = direction.perp() * 9.0;
            draw_triangle(point + direction * 15.0, point + side, point - side, color);
        }
        last = point;
    }
}

// Everywhere a shot can go. It bends with a curled one, and nobody knows what is going on
// inside the one of a knuckleball.
fn draw_cone(game: &Game, kick: &Kick, bow: f32, wavy: bool, color: Color) {
    const STEPS: usize = 18;
    let from = game.players[game.selected].pos;
    let half = kick_cone(game, game.selected, kick);
    if half < 0.004 {
        return;
    }
    let time = get_time() as f32;
    let edge = |side: f32, s: f32| {
        let to = from + Vec2::from_angle(side * half).rotate(kick.to - from);
        let point = arc_point(from, to, bow, s);
        let wave = (s * 17.0 - time * 7.0 + side).sin() * 13.0 * s * (1.0 - s) * 4.0;
        let across = nrm(to - from).perp();
        point + if wavy { across * wave } else { Vec2::ZERO }
    };
    let start = (PLAYER_R + 8.0) / from.distance(kick.to).max(60.0);
    let mut vertices = Vec::new();
    for step in 0..=STEPS {
        let s = start + (1.0 - start) * step as f32 / STEPS as f32;
        for side in [-1.0, 1.0] {
            let p = edge(side, s);
            vertices.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, fade(color, 0.15)));
        }
    }
    for side in 0..2 {
        for step in 0..STEPS {
            let (a, b) = (&vertices[step * 2 + side], &vertices[step * 2 + 2 + side]);
            let (a, b) = (a.position, b.position);
            draw_line(a.x, a.y, b.x, b.y, 1.5, fade(color, 0.45));
        }
    }
    draw_mesh(&Mesh {
        vertices,
        indices: (0..STEPS as u16)
            .flat_map(|n| [0, 1, 2, 1, 3, 2].map(|k| n * 2 + k))
            .collect(),
        texture: None,
    });
}

// Always there, so you can see where a kick, a slide or a skill move would go.
fn draw_pointer(from: Vec2, to: Vec2) {
    let direction = nrm(to - from);
    let start = from + direction * (PLAYER_R + 13.0);
    let tip = start + direction * 44.0;
    let color = Color::new(1.0, 0.96, 0.72, 0.42);
    let neck = tip - direction * 17.0;
    draw_line(start.x, start.y, neck.x, neck.y, 6.0, color);
    let side = direction.perp() * 11.0;
    draw_triangle(tip, neck + side, neck - side, color);
}

// Where teammates have been sent, and the way they are going.
fn draw_runs(game: &Game) {
    for (i, run) in game.runs.iter().enumerate() {
        let Some(run) = run else {
            continue;
        };
        let p = &game.players[i];
        // What the other side is up to is for you to find out.
        if p.side == Side::Away && !game.show_stats {
            continue;
        }
        // Runs they came up with themselves are drawn thinner, without a flag.
        let sent = run.kind == RunKind::Sent;
        let color = Color::from_rgba(150, 214, 255, if sent { 255 } else { 150 });
        let time = get_time() as f32;
        if p.pos.distance(run.to) > 50.0 {
            // Dashes that move the way they run.
            let way = run.to - p.pos;
            let count = (way.length() / 18.0) as usize;
            let moving = (time * 2.5).fract();
            for dash in 1..count {
                let at = p.pos + way * ((dash as f32 + moving) / count as f32);
                let tip = at + nrm(way) * 5.0;
                let side = nrm(way).perp() * 5.0;
                let back = at - nrm(way) * 4.0;
                draw_triangle(tip, back + side, back - side, fade(color, 0.85));
            }
        }
        if !sent {
            continue;
        }
        // A flag on the spot.
        let (x, y) = (run.to.x, run.to.y);
        draw_ellipse_lines(x, y, 17.0, 10.0, 0.0, 3.0, color);
        draw_line(x, y, x, y - 34.0, 3.0, WHITE);
        let wave = (time * 6.0).sin() * 3.0;
        draw_triangle(
            vec2(x, y - 34.0),
            vec2(x, y - 18.0),
            vec2(x + 22.0, y - 26.0 + wave),
            color,
        );
        draw_label(p.name, x, y - 42.0, 18.0, color);
    }
}

// Three, two, one, over the pitch. The first time both teams are introduced.
fn draw_countdown(game: &Game) {
    let Some(count) = &game.countdown else {
        return;
    };
    let numbers = count.beat * 3.0;
    if count.left > numbers {
        celebration::versus(game, 1.0 - (count.left - numbers) / INTRO);
        return;
    }
    let since = numbers - count.left;
    if count.kind == CountKind::Restart && since < 0.3 && game.party.scene != 0 {
        // Out of the dark the last scene ended in.
        ui::cover(fade(BASE, 1.0 - since / 0.3));
    }
    let (text, share) = if count.left > 0.0 {
        let number = (count.left / count.beat).ceil();
        (format!("{number}"), number - count.left / count.beat)
    } else if count.kind == CountKind::Resume {
        return;
    } else {
        ("Play".to_owned(), -count.left / 0.6)
    };
    // Lands large and settles, then fades into the next.
    let size = 150.0 + 110.0 * (1.0 - share * 4.0).max(0.0);
    let seen = ((1.0 - share) * 3.0).min(1.0);
    let (x, y) = (W * 0.5, H * 0.32);
    if count.left > 0.0 {
        draw_arc_share(vec2(x, y - 52.0), 108.0, 12.0, 1.0, fade(BASE, 0.7));
        draw_arc_share(vec2(x, y - 52.0), 108.0, 12.0, 1.0 - share, ACCENT);
    }
    draw_centered(&text, x + 5.0, y + 5.0, size, fade(BASE, seen));
    draw_centered(&text, x, y, size, fade(WHITE, seen));
}

fn draw_aim(game: &Game) {
    draw_call(game);
    draw_runs(game);
    let cursor = cursor_on_pitch();
    let me = &game.players[game.selected];
    if !game.aim && game.tackle_charge.is_none() && cursor.distance(me.pos) > PLAYER_R {
        draw_pointer(me.pos, cursor);
    }
    // Who E would change to.
    if let Some(next) = next_player(game, cursor) {
        let at = game.players[next].pos;
        let faint = Color::from_rgba(255, 240, 151, 120);
        draw_circle_lines(at.x, at.y, PLAYER_R + 7.0, 1.5, faint);
    }
    if let Some(charge) = game.tackle_charge {
        let direction = nrm(slide_target(game, cursor) - me.pos);
        let color = Color::new(1.0, 0.85 - 0.5 * charge, 0.4 - 0.2 * charge, 0.95);
        let end = me.pos + direction * (70.0 + 70.0 * charge);
        draw_arrow(me.pos, end, 4.0 + 5.0 * charge, 20.0, color);
        draw_charge_bar(me.pos, charge, color);
        strikes::draw_brace(me, charge);
        return;
    }
    let Some(kick) = planned_kick(game, cursor) else {
        return;
    };
    if !game.aim {
        // Before the button is held, only hint at who would get the ball.
        if let Some(i) = kick.receiver {
            let hint = Color::from_rgba(123, 255, 184, 110);
            let pos = game.players[i].pos;
            draw_circle_lines(pos.x, pos.y, 27.0, 2.0, hint);
        }
        return;
    }
    let from = me.pos;
    if kick.to_light {
        let color = Color::from_hex(0xfff2b0);
        draw_circle_lines(kick.to.x, kick.to.y, 27.0, 3.0, color);
        draw_path(from, kick.to - nrm(kick.to - from) * 30.0, 0.0, 4.5, color);
        draw_label("One-two", kick.to.x, kick.to.y - 40.0, 20.0, color);
        return;
    }
    let Some(i) = kick.receiver else {
        // From pale yellow to red as the shot charges.
        let charge = game.charge;
        let color = Color::new(1.0, 0.92 - 0.52 * charge, 0.52 - 0.24 * charge, 1.0);
        let glow = Color::new(1.0, 0.9, 0.5, 0.30);
        draw_rectangle(W - 32.0, H * 0.35, 30.0, H * 0.30, glow);
        let knuckles = kick.full_power && me.has(Ability::Knuckleball);
        let bow = if knuckles { 0.0 } else { kick.bow };
        draw_cone(game, &kick, bow, knuckles, color);
        if controls::aims_at_wall(me, kick.to) {
            // Off the wall it turns toward the goal by itself.
            let goal = ai::target_goal(me.side);
            draw_dashes(kick.to, goal, fade(color, 0.7));
        }
        draw_path(from, kick.to, bow, 3.0 + 3.0 * charge, color);
        let label = match kick {
            _ if knuckles => "Knuckleball".to_owned(),
            _ if kick.rise > 0.0 => match over_the_bar(game, game.selected, &kick) {
                share if share < 0.01 => "High shot".to_owned(),
                share => format!("High shot, {:.0}% go over", share * 100.0),
            },
            _ if bow != 0.0 => "Curled shot".to_owned(),
            _ => "Shoot".to_owned(),
        };
        let x = (kick.to.x - 60.0).min(W - 20.0 - text_width(&label, 22.0) * 0.5);
        draw_label(&label, x, (kick.to.y - 26.0).max(64.0), 22.0, color);
        draw_charge_bar(from, charge, color);
        if game.ball.carrier == Some(game.selected) {
            strikes::draw_charge(game.ball.pos, me, charge);
        }
        return;
    };
    let color = Color::from_rgba(123, 255, 184, 255);
    let r = &game.players[i];
    draw_circle_lines(r.pos.x, r.pos.y, 29.0, 3.0, color);
    let end = if kick.through {
        // Where the ball goes, and the run the teammate will make to it.
        draw_circle_lines(kick.to.x, kick.to.y, 15.0, 3.0, color);
        draw_dashes(r.pos, kick.to, color);
        kick.to - nrm(kick.to - from) * 15.0
    } else {
        r.pos - nrm(r.pos - from) * 34.0
    };
    if kick.aerial {
        draw_high_path(from, kick.to, color);
    } else {
        draw_path(from, end, kick.bow, 4.5, color);
    }
    let name = r.name;
    if kick.through {
        let label = format!("{name} runs here");
        draw_label(&label, kick.to.x, kick.to.y - 28.0, 20.0, color);
    } else {
        let label = format!(
            "{} to {name}",
            if kick.aerial { "High pass" } else { "Pass" }
        );
        draw_label(&label, r.pos.x, r.pos.y - 44.0, 20.0, color);
    }
}

// A high pass: the ball's arc through the air above its shadow on the ground.
fn draw_high_path(from: Vec2, to: Vec2, color: Color) {
    let rise = 30.0 + from.distance(to) * 0.12;
    let at = |s: f32| from.lerp(to, s) - vec2(0.0, (s * std::f32::consts::PI).sin() * rise);
    for step in 1..24 {
        let (a, b) = (at(step as f32 / 24.0), at((step + 1) as f32 / 24.0));
        draw_line(a.x, a.y, b.x, b.y, 5.0, color);
    }
    draw_dashes(from, to, Color::from_rgba(7, 22, 18, 150));
    draw_circle_lines(to.x, to.y, 15.0, 3.0, color);
}

fn draw_dashes(from: Vec2, to: Vec2, color: Color) {
    let count = (from.distance(to) / 11.0) as usize;
    for dash in (0..count).step_by(2) {
        let a = from.lerp(to, dash as f32 / count as f32);
        let b = from.lerp(to, (dash + 1) as f32 / count as f32);
        draw_line(a.x, a.y, b.x, b.y, 2.5, color);
    }
}

fn draw_charge_bar(at: Vec2, charge: f32, color: Color) {
    let back = Color::from_rgba(10, 20, 22, 225);
    draw_rectangle(at.x - 40.0, at.y + 36.0, 80.0, 11.0, back);
    draw_rectangle(at.x - 38.0, at.y + 38.0, 76.0 * charge, 7.0, color);
}

// The spot the player asked for the ball, until it is played or refused.
fn draw_call(game: &Game) {
    let Some(call) = &game.call else {
        return;
    };
    let color = Color::from_rgba(255, 236, 140, 255);
    let pulse = 16.0 + (get_time() as f32 * 8.0).sin() * 4.0;
    draw_circle_lines(call.point.x, call.point.y, pulse, 3.5, color);
    draw_dashes(game.ball.pos, call.point, color);
    draw_label("Pass here", call.point.x, call.point.y - 28.0, 20.0, color);
}

pub(crate) fn draw_effects(game: &Game) {
    for particle in &game.particles {
        let alpha = (particle.life / particle.duration).clamp(0.0, 1.0);
        let mut color = particle.color;
        color.a *= alpha;
        draw_circle(
            particle.pos.x,
            particle.pos.y,
            particle.radius * alpha.max(0.25),
            color,
        );
    }
    let mut occupied: Vec<(f32, f32, f32, f32)> = Vec::new();
    for popup in &game.popups {
        if popup.delay > 0.0 {
            continue;
        }
        let progress = 1.0 - popup.life / popup.duration;
        let fade = (popup.life / 0.30).clamp(0.0, 1.0);
        let rarity_scale = match popup.rarity {
            PhraseRarity::Common => 1.0,
            PhraseRarity::Rare => 1.14,
            PhraseRarity::Specialty => 1.30,
        };
        let pop = (1.0 + (1.0 - progress * 3.0).clamp(0.0, 1.0) * 0.25) * rarity_scale;
        let size = (21.0 * pop).clamp(16.0, 38.0);
        let width = text_width(&popup.text, size);
        let x = (popup.pos.x - width * 0.5).clamp(4.0, W - width - 4.0);
        let mut y = popup.pos.y;
        for _ in 0..8 {
            let overlaps = occupied.iter().any(|(left, top, right, bottom)| {
                x < *right && x + width > *left && y - size < *bottom && y > *top
            });
            if !overlaps {
                break;
            }
            y -= size * 0.92;
        }
        occupied.push((x, y - size, x + width, y));
        let mut shade = Color::from_rgba(20, 34, 28, 230);
        shade.a *= fade;
        let mut color = popup.color;
        color.a *= fade;
        for (ox, oy) in [(-1.5, 1.5), (1.5, 1.5), (0.0, -1.5)] {
            draw_text(&popup.text, x + ox, y + oy, size, shade);
        }
        draw_text(&popup.text, x, y, size, color);
        if popup.rarity != PhraseRarity::Common {
            let accent = if popup.rarity == PhraseRarity::Specialty {
                Color::from_rgba(255, 224, 123, (fade * 255.0) as u8)
            } else {
                Color::from_rgba(179, 232, 255, (fade * 255.0) as u8)
            };
            draw_line(
                x - 7.0,
                y - size * 0.43,
                x - 2.0,
                y - size * 0.43,
                2.0,
                accent,
            );
            draw_line(
                x + width + 2.0,
                y - size * 0.43,
                x + width + 7.0,
                y - size * 0.43,
                2.0,
                accent,
            );
        }
    }
}

fn draw_toast(game: &Game) {
    if game.message_time <= 0. {
        return;
    }
    let width = text_width(&game.message, 24.) + 40.;
    let plate = Rect::new((W - width) * 0.5, H - 86.0, width, 42.0);
    round_rect(plate, 10.0, fade(BASE, 0.94));
    draw_centered(&game.message, W * 0.5, H - 57., 24., TEXT);
}

/// The ten stats this kind of player uses.
pub(crate) fn stat_list(p: &Player) -> [(UpgradeStat, &'static str, f32); 10] {
    use UpgradeStat::*;
    let mut stats = p.stats;
    let list = if p.keeper {
        [
            Dive, Hands, Height, Agility, Reaction, Pass, Tackle, Stamina, Vision, Iq,
        ]
    } else {
        [
            Shot, Composure, Dribble, Speed, Stamina, Pass, Vision, Iq, Tackle, Physique,
        ]
    };
    list.map(|stat| (stat, stat.name(), *stats.get_mut(stat)))
}

/// The pitch, the players and the ball, without any interface on top.
pub(crate) fn draw_pitch_and_players(game: &Game) {
    clear_background(Color::from_hex(game.ground.world().around));
    pitches::draw_under(&game.ground, true);
    if game.is_final() && game.season.is_none() {
        // Painted on the grass for the occasion.
        let paint = Color::new(1.0, 1.0, 1.0, 0.20);
        gadget_art::draw_trophy(None, vec2(W * 0.5, H * 0.5), 124.0, paint);
    }
    gadget_art::draw_on_pitch(game);
    effects::draw_under(game);
    strikes::draw_under(game);
    draw_decoys(game);
    // Whoever stands lower on the screen is in front, so hair and arms overlap well.
    let mut order: Vec<usize> = (0..game.players.len()).collect();
    order.sort_by(|a, b| game.players[*a].pos.y.total_cmp(&game.players[*b].pos.y));
    let selected = if game.autoplay || game.phase != Phase::Playing {
        usize::MAX
    } else {
        game.selected
    };
    for i in order {
        let p = &game.players[i];
        let shade = Color::from_rgba(5, 22, 18, 95);
        let radius = PLAYER_R * archetype(p.role).size + 1.0;
        draw_circle(p.pos.x + 2.0, p.pos.y + 5.0, radius, shade);
        let yours = game.playable(i);
        let draw = || draw_player(p, i, selected, game.ball.carrier, yours);
        match celebration::dance(game, i) {
            // Turned and stretched round the player's own middle.
            Some(pose) => {
                let middle = Vec2::from_angle(pose.lean).rotate(p.pos * pose.stretch);
                let shift = p.pos - middle + pose.shift * PLAYER_R;
                placed(shift, pose.lean, pose.stretch, draw);
            }
            None => draw(),
        }
    }
    gadget_art::draw_over_players(game);
    effects::draw_over(game);
    if let Some(p) = game.players.get(selected) {
        // On top of whoever is close, so it is never hidden.
        let radius = PLAYER_R * archetype(p.role).size;
        draw_stamina(p, p.pos, radius, true);
        effects::draw_power(p, p.pos, radius, true);
    }
    if game.possession_grace > 0.0
        && let Some(i) = game.grace_carrier
    {
        let player = &game.players[i];
        let pulse = 1.0 + (get_time() as f32 * 11.0).sin().abs() * 0.08;
        let alpha = (game.possession_grace / 0.72).clamp(0.25, 1.0);
        let color = Color::from_rgba(188, 252, 255, (alpha * 220.0) as u8);
        draw_circle_lines(
            player.pos.x,
            player.pos.y,
            (PLAYER_R + 24.0) * pulse,
            2.5,
            color,
        );
    }
    balls::draw_in_play(game);
    pitches::draw_over(&game.ground);
    gadget_art::draw_ice(game);
}

pub(crate) fn draw_game(game: &Game) {
    // A hard knock makes the whole ground jump.
    let jolt = game.shake.min(0.5) * 22.0;
    let time = get_time() as f32;
    let off = vec2((time * 71.0).sin(), (time * 93.0).cos()) * jolt;
    placed(off, 0.0, Vec2::ONE, || draw_pitch_and_players(game));
    if game.match_speed < 1.0 {
        draw_rectangle(0.0, 0.0, W, H, Color::from_rgba(60, 90, 170, 45));
    }
    if game.phase != Phase::Playing || game.paused {
        return;
    }
    draw_hud(game);
    if game.possession_note_timer > 0.0 {
        let color = side_color(game, game.ball.last_side);
        draw_label(&game.possession_note, W * 0.5, 66.0, 26.0, color);
    }
    draw_aim(game);
    draw_toast(game);
    draw_ready_note(game);
    draw_effects(game);
    draw_pressure_bar(game);
    draw_ability_tooltip(game);
    draw_countdown(game);
    if game.show_stats {
        draw_stats(game);
    }
}
