use super::*;
use crate::abilities::{DECOY_LIFE, evolution};
use crate::ai::nrm;
use crate::controls::{planned_kick, teammate_has_ball};
use crate::diagnostics::report;
use crate::dribble::{self, Move};
use crate::duel::{max_pressure, pressers, slide_hit, tackle_zone};
use crate::passing::arc_point;
use crate::upgrades::{next_match, title_of, upgrade_apply, upgrade_target};

// Each layout is defined once and used for both drawing and clicking.
pub(super) fn formation_button() -> Rect {
    Rect::new(W - 412.0, 3.0, 190.0, 28.0)
}

pub(super) fn switch_button() -> Rect {
    Rect::new(W - 216.0, 3.0, 204.0, 28.0)
}

fn card_row(i: usize, count: f32, width: f32, gap: f32, y: f32, height: f32) -> Rect {
    let start = (W - width * count - gap * (count - 1.0)) * 0.5;
    Rect::new(start + i as f32 * (width + gap), y, width, height)
}

fn player_card(i: usize) -> Rect {
    card_row(i, 5.0, 226.0, 14.0, H * 0.24, H * 0.55)
}

fn upgrade_card(i: usize) -> Rect {
    card_row(i, 3.0, 380.0, 24.0, H * 0.25, H * 0.52)
}

fn restart_button() -> Rect {
    Rect::new(W * 0.5 - 150.0, H * 0.66, 300.0, 62.0)
}

thread_local! {
    static FONT: Font =
        load_ttf_font_from_bytes(include_bytes!("../assets/Barlow-SemiBold.ttf")).unwrap();
}

// Glyph height in window pixels for a size on the pitch, so text stays sharp when
// the picture is scaled. Quarter steps limit how many sizes are cached.
fn glyph_pixels(size: f32) -> f32 {
    let zoom = (fit_pitch(screen_width(), screen_height()).0 * 4.0).ceil() / 4.0;
    (size * zoom).round().max(1.0)
}

fn text_width(text: &str, size: f32) -> f32 {
    let pixels = glyph_pixels(size);
    FONT.with(|font| measure_text(text, Some(font), pixels as u16, size / pixels).width)
}

fn draw_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let pixels = glyph_pixels(size);
    FONT.with(|font| {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: Some(font),
                font_size: pixels as u16,
                font_scale: size / pixels,
                color,
                ..Default::default()
            },
        )
    });
}

fn draw_centered(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(text, x - text_width(text, size) * 0.5, y, size, color);
}

// A label on a dark plate, readable on top of anything.
fn draw_label(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let width = text_width(text, size) + 20.0;
    let plate = Color::from_rgba(10, 24, 26, 235);
    let x = x.clamp(width * 0.5 + 4.0, W - width * 0.5 - 4.0);
    draw_rectangle(x - width * 0.5, y - size, width, size * 1.4, plate);
    draw_centered(text, x, y, size, color);
}

fn draw_button_panel(area: Rect, mouse: Vec2) {
    let (fill, line, thickness) = if area.contains(mouse) {
        (
            Color::from_rgba(37, 63, 46, 238),
            Color::from_rgba(196, 255, 156, 235),
            2.0,
        )
    } else {
        (
            Color::from_rgba(12, 24, 27, 204),
            Color::from_rgba(231, 245, 225, 70),
            1.0,
        )
    };
    draw_rectangle(area.x, area.y, area.w, area.h, fill);
    draw_rectangle_lines(area.x, area.y, area.w, area.h, thickness, line);
}

fn draw_pitch(w: f32, h: f32) {
    let grass_a = Color::from_rgba(31, 104, 67, 255);
    let grass_b = Color::from_rgba(35, 115, 72, 255);
    clear_background(Color::from_rgba(15, 51, 38, 255));
    let left = 32.;
    let top = 34.;
    let width = w - 64.;
    let height = h - 68.;
    draw_rectangle(left, top, width, height, grass_a);
    for n in 0..10 {
        if n % 2 == 0 {
            draw_rectangle(
                left + width * n as f32 / 10.,
                top,
                width / 10.,
                height,
                grass_b,
            );
        }
    }
    let line = Color::from_rgba(226, 243, 222, 155);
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

fn team_color(side: Side) -> Color {
    if side == Side::Home {
        Color::from_rgba(75, 185, 255, 255)
    } else {
        Color::from_rgba(255, 104, 111, 255)
    }
}

fn role_color(role: PlayerRole, side: Side) -> Color {
    let base = match role {
        PlayerRole::Striker => Color::from_rgba(255, 125, 107, 255),
        PlayerRole::Playmaker => Color::from_rgba(102, 222, 224, 255),
        PlayerRole::Winger => Color::from_rgba(248, 218, 107, 255),
        PlayerRole::Anchor => Color::from_rgba(177, 145, 244, 255),
        PlayerRole::Keeper => Color::from_rgba(164, 237, 126, 255),
    };
    if side == Side::Home {
        base
    } else {
        Color::new(base.r * 0.88, base.g * 0.88, base.b * 0.96, 1.0)
    }
}

fn upgrade_color(stat: UpgradeStat) -> Color {
    match stat {
        UpgradeStat::Shot => Color::from_rgba(255, 135, 104, 255),
        UpgradeStat::Dribble => Color::from_rgba(250, 215, 112, 255),
        UpgradeStat::Pass => Color::from_rgba(107, 222, 229, 255),
        UpgradeStat::Tackle => Color::from_rgba(201, 137, 232, 255),
        UpgradeStat::Physique => Color::from_rgba(240, 159, 111, 255),
        UpgradeStat::Speed => Color::from_rgba(140, 226, 134, 255),
        UpgradeStat::Stamina => Color::from_rgba(144, 214, 183, 255),
        UpgradeStat::Vision => Color::from_rgba(130, 192, 255, 255),
        UpgradeStat::Composure => Color::from_rgba(255, 185, 218, 255),
        UpgradeStat::Dive => Color::from_rgba(125, 206, 244, 255),
        UpgradeStat::Hands => Color::from_rgba(158, 241, 180, 255),
        UpgradeStat::Height => Color::from_rgba(245, 204, 125, 255),
        UpgradeStat::Agility => Color::from_rgba(156, 235, 228, 255),
        UpgradeStat::Reaction => Color::from_rgba(247, 157, 173, 255),
    }
}

fn draw_upgrade_marks(p: &Player, center: Vec2, radius: f32) {
    for (i, mark) in p.upgrade_marks.iter().take(8).enumerate() {
        let angle = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * i as f32 / 8.0;
        let point = center + vec2(angle.cos(), angle.sin()) * (radius * 0.72);
        draw_circle(point.x, point.y, 3.2, upgrade_color(*mark));
        draw_circle_lines(point.x, point.y, 3.2, 0.8, WHITE);
    }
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
        draw_line(
            hip.x,
            hip.y,
            foot.x,
            foot.y,
            6.0,
            Color::from_rgba(20, 29, 31, 255),
        );
        let shoe = Color::from_rgba(244, 239, 217, 255);
        draw_ellipse(foot.x, foot.y, 6.2, 4.2, 0.0, shoe);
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
    let (x, y) = (p.pos.x - width * 0.5, p.pos.y - PLAYER_R - 30.0);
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
        let label = if charging { "LET GO!" } else { "TACKLE!" };
        let red = Color::from_rgba(255, 190, 120, 255);
        draw_label(label, p.pos.x, y - 11.0, 20.0, red);
    }
}

fn draw_stats(game: &Game) {
    let area = Rect::new(12.0, 150.0, 300.0, 566.0);
    let back = Color::from_rgba(8, 18, 20, 235);
    draw_rectangle(area.x, area.y, area.w, area.h, back);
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

fn draw_player(p: &Player, idx: usize, selected: usize, carrier: Option<usize>) {
    let time = get_time() as f32;
    let bob = if p.vel.length() > 15.0 {
        (time * if p.is_sprinting { 23.0 } else { 16.0 } + idx as f32).sin()
            * if p.is_sprinting { 3.5 } else { 2.4 }
    } else {
        (time * 2.0 + idx as f32).sin() * 0.8
    };
    let squash = 1.0 + p.hit_scale + if p.slide_timer > 0.0 { 0.12 } else { 0.0 };
    let radius = if p.keeper { PLAYER_R * 1.06 } else { PLAYER_R };
    let r = radius * squash;
    let color = if p.flash_timer > 0.0 {
        WHITE
    } else {
        role_color(p.role, p.side)
    };
    let y = p.pos.y + bob;
    let mouse = cursor_on_pitch();
    let hovering = idx < 4 && p.pos.distance(mouse) < PLAYER_R * 1.6;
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
    draw_circle(
        p.pos.x + 2.,
        y + 5.,
        r + 1.,
        Color::from_rgba(5, 22, 18, 95),
    );
    draw_legs(p, idx, vec2(p.pos.x, y), r, carrier == Some(idx));
    draw_circle(p.pos.x, y, r, color);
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
    draw_circle_lines(p.pos.x, y, r, 3.0, team_color(p.side));
    draw_circle_lines(
        p.pos.x,
        y,
        r - 2.0,
        1.0,
        Color::from_rgba(245, 250, 242, 190),
    );
    draw_circle(
        p.pos.x - 4.,
        y - 5.,
        r * 0.27,
        Color::from_rgba(255, 255, 255, 95),
    );
    let label = if p.keeper {
        "GK".to_owned()
    } else {
        p.number.to_string()
    };
    // A skill move turns the body: the face slides round and the back shows the number.
    let turn = dribble::body_turn(p);
    let face = p.pos.x + turn.sin() * r * 0.62;
    let eye = Color::from_rgba(25, 40, 39, 255);
    let width = turn.cos();
    if width > 0.05 {
        draw_circle(face - 5.0 * width, y - 4.0, 2.2, eye);
        draw_circle(face + 5.0 * width, y - 4.0, 2.2, eye);
    }
    if p.dribble_timer <= 0.0 || width < 0.0 {
        let ink = Color::from_rgba(15, 32, 31, 255);
        draw_centered(&label, p.pos.x, y + 12.0, 16.0, ink);
    }
    draw_skill_trail(p, vec2(p.pos.x, y));
    draw_upgrade_marks(p, vec2(p.pos.x, y), r);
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

fn draw_player_portrait(p: &Player, center: Vec2, radius: f32) {
    let outline = team_color(p.side);
    draw_line(
        center.x - radius * 0.34,
        center.y + radius * 0.48,
        center.x - radius * 0.42,
        center.y + radius * 0.90,
        2.5,
        Color::from_rgba(22, 31, 31, 245),
    );
    draw_line(
        center.x + radius * 0.34,
        center.y + radius * 0.48,
        center.x + radius * 0.42,
        center.y + radius * 0.90,
        2.5,
        Color::from_rgba(22, 31, 31, 245),
    );
    draw_circle(center.x, center.y, radius, role_color(p.role, p.side));
    draw_circle_lines(center.x, center.y, radius, 2.5, outline);
    draw_circle(
        center.x - radius * 0.25,
        center.y - radius * 0.22,
        radius * 0.12,
        WHITE,
    );
    draw_circle(
        center.x + radius * 0.25,
        center.y - radius * 0.22,
        radius * 0.12,
        WHITE,
    );
    draw_circle(
        center.x - radius * 0.25,
        center.y - radius * 0.22,
        radius * 0.055,
        DARKGRAY,
    );
    draw_circle(
        center.x + radius * 0.25,
        center.y - radius * 0.22,
        radius * 0.055,
        DARKGRAY,
    );
    draw_upgrade_marks(p, center, radius);
}

/// An ability with its progress toward evolving.
fn ability_line(p: &Player, ability: Ability) -> String {
    let title = title_of(ability);
    match evolution(ability).filter(|e| !p.has(e.into)) {
        Some(goal) => {
            let done = p.feats.iter().find(|(a, _)| *a == ability);
            let done = done.map_or(0, |(_, count)| (*count).min(goal.feats));
            format!("{title}  {done}/{}", goal.feats)
        }
        None => title.to_owned(),
    }
}

fn quality_color(quality: u8) -> Color {
    match quality {
        1 => Color::from_rgba(188, 206, 198, 255),
        2 => Color::from_rgba(112, 190, 255, 255),
        3 => Color::from_rgba(204, 140, 255, 255),
        _ => Color::from_rgba(255, 200, 84, 255),
    }
}

// Abilities of whoever is under the cursor, so opponents can be read too.
fn draw_ability_tooltip(game: &Game) {
    let cursor = cursor_on_pitch();
    let under = |p: &&Player| p.pos.distance(cursor) < PLAYER_R * 1.6 && !p.abilities.is_empty();
    let Some(p) = game
        .players
        .iter()
        .find(under)
        .filter(|_| !game.aim && game.phase == Phase::Playing)
    else {
        return;
    };
    let lines: Vec<String> = p.abilities.iter().map(|a| ability_line(p, *a)).collect();
    let height = 42.0 + 24.0 * lines.len() as f32;
    let x = (p.pos.x + 30.0).min(W - 250.0);
    let y = (p.pos.y - height - 10.0).max(80.0);
    draw_rectangle(x, y, 240.0, height, Color::from_rgba(8, 18, 20, 235));
    draw_rectangle_lines(x, y, 240.0, height, 3.0, team_color(p.side));
    draw_text(p.name, x + 12.0, y + 26.0, 22.0, team_color(p.side));
    for (row, line) in lines.iter().enumerate() {
        draw_text(line, x + 12.0, y + 51.0 + row as f32 * 24.0, 19.0, WHITE);
    }
}

fn draw_ball(pos: Vec2) {
    let shadow = Color::from_rgba(7, 22, 18, 95);
    draw_circle(pos.x + 1., pos.y + 2., BALL_R + 1., shadow);
    let leather = Color::from_rgba(246, 248, 230, 255);
    draw_circle(pos.x, pos.y, BALL_R, leather);
    let seam = Color::from_rgba(39, 56, 52, 255);
    draw_circle_lines(pos.x, pos.y, BALL_R, 1.4, seam);
    draw_circle(pos.x + 1., pos.y - 1., 2.8, seam);
}

fn draw_decoys(game: &Game) {
    for decoy in &game.decoys {
        let p = &game.players[decoy.player];
        let fade = (decoy.life / DECOY_LIFE).clamp(0.0, 1.0) * 0.75;
        let mut color = role_color(p.role, p.side);
        color.a = fade;
        draw_circle(decoy.pos.x, decoy.pos.y, PLAYER_R, color);
        color = team_color(p.side);
        color.a = fade;
        draw_circle_lines(decoy.pos.x, decoy.pos.y, PLAYER_R, 3.0, color);
    }
}

fn draw_hud(game: &Game, w: f32) {
    let x = w * 0.5;
    let soft = Color::from_rgba(200, 220, 210, 255);
    draw_rectangle(x - 215., 6., 430., 66., Color::from_rgba(12, 24, 27, 235));
    draw_text("HOME", x - 200., 48., 24., team_color(Side::Home));
    let away = x + 200. - text_width("AWAY", 24.);
    draw_text("AWAY", away, 48., 24., team_color(Side::Away));
    let score = format!("{}  -  {}", game.score[0], game.score[1]);
    draw_centered(&score, x, 42., 38., WHITE);
    let clock = if game.overtime {
        "SUDDEN DEATH".to_owned()
    } else {
        let left = game.time_left.max(0.) as u32;
        format!("{}:{:02}", left / 60, left % 60)
    };
    let line = format!("Match {}/{RUN_LENGTH}   {clock}", game.stage);
    draw_centered(&line, x, 65., 18., Color::from_rgba(255, 224, 140, 255));

    let p = &game.players[game.selected];
    let (px, py) = (12., 80.);
    let panel = 62.0 + 23.0 * p.abilities.len() as f32;
    draw_rectangle(px, py, 236., panel, Color::from_rgba(12, 24, 27, 215));
    draw_text(p.name, px + 12., py + 28., 25., role_color(p.role, p.side));
    draw_rectangle(
        px + 12.,
        py + 40.,
        212.,
        10.,
        Color::from_rgba(50, 66, 64, 255),
    );
    let stamina = p.stamina_now / 100.0;
    let bar = if stamina > 0.3 {
        Color::from_rgba(134, 224, 142, 255)
    } else {
        Color::from_rgba(255, 128, 100, 255)
    };
    draw_rectangle(px + 12., py + 40., 212. * stamina, 10., bar);
    for (row, ability) in p.abilities.iter().enumerate() {
        let y = py + 73.0 + row as f32 * 23.0;
        let line = ability_line(p, *ability);
        draw_text(&line, px + 12.0, y, 19.0, quality_color(3));
    }

    let formation = ["Balanced", "Wide", "Attacking"][game.formation];
    let switch_mode = match game.quick_switch_mode {
        QuickSwitchMode::Ball => "near ball",
        QuickSwitchMode::Cursor => "near cursor",
    };
    let mouse = cursor_on_pitch();
    for (area, text) in [
        (formation_button(), format!("Z/X  {formation}")),
        (switch_button(), format!("E  Switch {switch_mode}")),
    ] {
        draw_button_panel(area, mouse);
        draw_text(&text, area.x + 10.0, area.y + 20.0, 18.0, WHITE);
    }

    // What the mouse does right now, instead of every control at once.
    let help = if game.ball.carrier == Some(game.selected) {
        "LEFT CLICK: point at the goal to shoot, anywhere else to pass there     HOLD SPACE: high pass     RIGHT CLICK: skill move"
    } else if teammate_has_ball(game) {
        "LEFT CLICK a spot to ask for the ball there     E: take over the player with the ball"
    } else {
        "HOLD RIGHT CLICK, then let go: power tackle     E: switch player     SHIFT: sprint"
    };
    draw_rectangle(0., H - 34., w, 34., Color::from_rgba(8, 20, 22, 215));
    draw_centered(help, x, H - 11., 20., soft);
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

fn draw_aim(game: &Game) {
    draw_call(game);
    let cursor = cursor_on_pitch();
    let me = &game.players[game.selected];
    if let Some(charge) = game.tackle_charge {
        let direction = nrm(game.ball.pos - me.pos);
        let color = Color::new(1.0, 0.85 - 0.5 * charge, 0.4 - 0.2 * charge, 0.95);
        let end = me.pos + direction * (70.0 + 70.0 * charge);
        draw_arrow(me.pos, end, 4.0 + 5.0 * charge, 20.0, color);
        draw_charge_bar(me.pos, charge, color);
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
    let Some(i) = kick.receiver else {
        // From pale yellow to red as the shot charges.
        let charge = game.charge;
        let color = Color::new(1.0, 0.92 - 0.52 * charge, 0.52 - 0.24 * charge, 1.0);
        let glow = Color::new(1.0, 0.9, 0.5, 0.30);
        draw_rectangle(W - 32.0, H * 0.35, 30.0, H * 0.30, glow);
        draw_path(from, kick.to, kick.bow, 3.0 + 3.0 * charge, color);
        draw_label("SHOOT", kick.to.x - 60.0, kick.to.y - 26.0, 22.0, color);
        draw_charge_bar(from, charge, color);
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
    let name = r.name.to_uppercase();
    if kick.through {
        let label = format!("{name} RUNS HERE");
        draw_label(&label, kick.to.x, kick.to.y - 28.0, 20.0, color);
    } else {
        let label = format!(
            "{} TO {name}",
            if kick.aerial { "HIGH PASS" } else { "PASS" }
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
    draw_label("PASS HERE", call.point.x, call.point.y - 28.0, 20.0, color);
}

fn draw_effects(game: &Game) {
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
        let x = popup.pos.x - width * 0.5;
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

fn draw_toast(game: &Game, w: f32, h: f32) {
    if game.message_time <= 0. {
        return;
    }
    let width = text_width(&game.message, 24.) + 40.;
    let plate = Color::from_rgba(12, 24, 27, 240);
    draw_rectangle(w * 0.5 - width * 0.5, h - 86., width, 42., plate);
    draw_centered(&game.message, w * 0.5, h - 57., 24., WHITE);
}

fn stat_list(p: &Player) -> [(&'static str, f32); 10] {
    let s = &p.stats;
    if p.keeper {
        [
            ("Dive", s.dive),
            ("Hands", s.hands),
            ("Height", s.height),
            ("Agility", s.agility),
            ("Reaction", s.reaction),
            ("Pass", s.pass),
            ("Tackle", s.tackle),
            ("Stamina", s.stamina),
            ("Vision", s.vision),
            ("IQ", s.iq),
        ]
    } else {
        [
            ("Shot", s.shot),
            ("Dribble", s.dribble),
            ("Pass", s.pass),
            ("Speed", s.speed),
            ("Stamina", s.stamina),
            ("Tackle", s.tackle),
            ("Physique", s.physique),
            ("Vision", s.vision),
            ("IQ", s.iq),
            ("Calm", s.composure),
        ]
    }
}

fn overlay() {
    draw_rectangle(
        -W * 4.0,
        -H * 4.0,
        W * 9.0,
        H * 9.0,
        Color::from_rgba(6, 14, 17, 218),
    );
}

fn draw_player_pick(game: &Game, w: f32, h: f32) {
    overlay();
    let green = Color::from_rgba(205, 255, 155, 255);
    let soft = Color::from_rgba(215, 230, 224, 255);
    let (title, help) = if game.win_pick {
        ("MATCH WON!", "Better cards for winning. Who gets one?")
    } else {
        ("GOAL!", "Who gets the upgrade?")
    };
    draw_centered(title, w * 0.5, h * 0.13, 58.0, green);
    draw_centered(help, w * 0.5, h * 0.19, 28.0, soft);
    let mouse = cursor_on_pitch();
    for (i, p) in game.players.iter().take(5).enumerate() {
        let card = player_card(i);
        let Rect { x, y, w: cw, h: ch } = card;
        let hover = card.contains(mouse);
        let (fill, edge) = if hover {
            (Color::from_rgba(39, 65, 54, 255), WHITE)
        } else {
            (
                Color::from_rgba(22, 39, 40, 255),
                role_color(p.role, p.side),
            )
        };
        draw_rectangle(x, y, cw, ch, fill);
        draw_rectangle_lines(x, y, cw, ch, if hover { 7.0 } else { 4.0 }, edge);
        let center = x + cw * 0.5;
        draw_player_portrait(p, vec2(center, y + 48.), 30.);
        draw_centered(p.name, center, y + 114., 29., WHITE);
        for (n, (name, value)) in stat_list(p).into_iter().enumerate() {
            let left = x + 14. + (n / 5) as f32 * 102.;
            let row = y + 146. + (n % 5) as f32 * 25.;
            draw_text(name, left, row, 18., soft);
            let value = format!("{value:.0}");
            let right = left + 94. - text_width(&value, 20.);
            draw_text(&value, right, row, 20., WHITE);
        }
        for (row, ability) in p.abilities.iter().take(6).enumerate() {
            let y = y + 282. + row as f32 * 24.;
            draw_centered(&ability_line(p, *ability), center, y, 20., quality_color(3));
        }
    }
    let foot = "Upgrades stay with this player for the whole run.";
    draw_centered(foot, w * 0.5, h * 0.87, 22., soft);
}

fn wrapped(text: &str, width: f32, size: f32) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let longer = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && text_width(&longer, size) > width {
            out.push(std::mem::replace(&mut line, word.to_owned()));
        } else {
            line = longer;
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

fn draw_upgrade_pick(game: &Game, w: f32, h: f32) {
    overlay();
    let soft = Color::from_rgba(222, 236, 228, 255);
    let p = &game.players[game.pending_target.unwrap_or(0)];
    let title = format!("UPGRADE YOUR {}", p.name.to_uppercase());
    let green = Color::from_rgba(205, 255, 155, 255);
    draw_centered(&title, w * 0.5, h * 0.13, 50.0, green);
    draw_centered("Pick one card", w * 0.5, h * 0.19, 28.0, soft);
    let mouse = cursor_on_pitch();
    for (i, card) in game.cards.iter().enumerate() {
        let area = upgrade_card(i);
        let Rect { x, y, w: cw, h: ch } = area;
        let hover = area.contains(mouse);
        let color = quality_color(card.quality);
        let fill = if hover {
            Color::from_rgba(42, 68, 58, 255)
        } else {
            Color::from_rgba(20, 36, 38, 255)
        };
        draw_rectangle(x, y, cw, ch, fill);
        draw_rectangle(x, y, cw, 48.0, color);
        let edge = if hover { WHITE } else { color };
        draw_rectangle_lines(x, y, cw, ch, if hover { 9.0 } else { 5.0 }, edge);
        let ink = Color::from_rgba(14, 24, 28, 255);
        let quality = format!("QUALITY {}", card.quality);
        draw_text(&quality, x + 20., y + 34., 26., ink);
        for pip in 0..card.quality {
            draw_circle(x + cw - 26. - pip as f32 * 22., y + 25., 7., ink);
        }
        draw_text(card.title, x + 20., y + 96., 38., WHITE);
        draw_rectangle(x + 20., y + 108., 70., 5., upgrade_color(card.stat));
        let mut row = y + 148.;
        let price = Color::from_rgba(255, 146, 134, 255);
        for (text, color) in [(card.detail, soft), (card.drawback, price)] {
            for line in wrapped(text, cw - 40., 25.) {
                draw_text(&line, x + 20., row, 25., color);
                row += 31.;
            }
            row += 8.;
        }
        if let Some(next) = card.ability.and_then(evolution) {
            let gold = quality_color(4);
            draw_text("EVOLVES IF YOU", x + 20., y + ch - 46., 18., gold);
            draw_text(next.task, x + 20., y + ch - 20., 22., gold);
        }
    }
    let foot = if game.win_pick {
        "Next: a stronger team."
    } else {
        "Then play goes on."
    };
    draw_centered(foot, w * 0.5, h * 0.87, 22., soft);
}

fn draw_finish(game: &Game, w: f32, h: f32) {
    overlay();
    let won = game.winner == Some(Side::Home);
    let (title, color, prompt) = if won {
        (
            "RUN COMPLETE",
            Color::from_rgba(205, 255, 155, 255),
            format!("You won all {RUN_LENGTH} matches!"),
        )
    } else {
        (
            "RUN OVER",
            Color::from_rgba(255, 164, 160, 255),
            format!("You lost in match {} of {RUN_LENGTH}.", game.stage),
        )
    };
    draw_centered(title, w * 0.5, h * 0.36, 76., color);
    let score = format!("{}  -  {}", game.score[0], game.score[1]);
    draw_centered(&score, w * 0.5, h * 0.47, 54., WHITE);
    draw_centered(&prompt, w * 0.5, h * 0.58, 30., WHITE);
    let button = restart_button();
    let fill = if button.contains(cursor_on_pitch()) {
        Color::from_rgba(206, 255, 155, 255)
    } else {
        Color::from_rgba(147, 205, 112, 255)
    };
    draw_rectangle(button.x, button.y, button.w, button.h, fill);
    let ink = Color::from_rgba(19, 35, 24, 255);
    draw_centered("NEW RUN", w * 0.5, button.y + 43.0, 32.0, ink);
}

fn draw_goal_celebration(game: &Game, w: f32, h: f32) {
    overlay();
    let scorer = game.kick_side.other();
    let ours = scorer == Side::Home;
    let titles = if ours {
        ["GOOOOAL!", "ABSOLUTE SCENES!", "THE NET IS STILL SHAKING!"]
    } else {
        ["THEY SCORED", "NOT AGAIN", "THAT ONE HURT"]
    };
    let title = titles[(game.score[scorer.idx()] as usize - 1) % 3];
    let pulse = 1.0 + (get_time() as f32 * 7.0).sin().abs() * 0.07;
    let gold = Color::from_rgba(255, 239, 164, 255);
    draw_centered(title, w * 0.5, h * 0.39, 68.0 * pulse, gold);
    let score = format!("{}  -  {}", game.score[0], game.score[1]);
    draw_centered(&score, w * 0.5, h * 0.50, 48.0, WHITE);
    let line = if ours {
        "Upgrade time!"
    } else {
        "No upgrade for conceding. Go and get it back."
    };
    draw_centered(line, w * 0.5, h * 0.58, 28.0, WHITE);
    draw_effects(game);
}

pub(super) fn handle_phase_click(game: &mut Game) -> bool {
    if !is_mouse_button_pressed(MouseButton::Left) {
        return false;
    }
    let cursor = cursor_on_pitch();
    match game.phase {
        Phase::ChoosePlayer => {
            for i in 0..5 {
                if player_card(i).contains(cursor) {
                    upgrade_target(game, i);
                    return true;
                }
            }
        }
        Phase::GoalCelebration => {}
        Phase::ChooseUpgrade => {
            for i in 0..game.cards.len() {
                if upgrade_card(i).contains(cursor) {
                    let upgrade = game.cards[i];
                    if let Some(target) = game.pending_target {
                        upgrade_apply(&mut game.players[target], upgrade);
                        game.selected = target.min(3);
                        let side = game.kick_side;
                        let name = game.players[target].name;
                        if game.win_pick {
                            next_match(game);
                        } else {
                            game.phase = Phase::Playing;
                            game.reset_kickoff(side);
                            game.toast(&format!("{} learned {}!", name, upgrade.title));
                        }
                    }
                    return true;
                }
            }
        }
        Phase::Finished => {
            if restart_button().contains(cursor) {
                *game = Game::new();
                game.reset_kickoff(Side::Home);
                return true;
            }
        }
        Phase::Playing => {}
    }
    false
}

pub(super) fn draw_game(game: &Game) {
    let (w, h) = (W, H);
    draw_pitch(w, h);
    draw_text(
        super::version::GAME_VERSION,
        18.0,
        25.0,
        13.0,
        Color::from_rgba(217, 236, 217, 220),
    );
    draw_decoys(game);
    for (i, p) in game.players.iter().enumerate() {
        draw_player(p, i, game.selected, game.ball.carrier);
    }
    if game.possession_grace > 0.0 {
        if let Some(i) = game.grace_carrier {
            let player = &game.players[i];
            let pulse = 1.0 + (get_time() as f32 * 11.0).sin().abs() * 0.08;
            let alpha = (game.possession_grace / 0.72).clamp(0.25, 1.0);
            let color = Color::from_rgba(188, 252, 255, (alpha * 220.0) as u8);
            draw_circle_lines(
                player.pos.x,
                player.pos.y,
                (PLAYER_R + 11.0) * pulse,
                2.5,
                color,
            );
        }
    }
    if game.possession_note_timer > 0.0 {
        let ours = game.ball.last_side == Side::Home;
        let color = team_color(if ours { Side::Home } else { Side::Away });
        draw_label(&game.possession_note, w * 0.5, 104.0, 26.0, color);
    }
    // A cross rises off its shadow and comes down again.
    let height = game.ball.flying().map_or(0.0, |s| {
        (s * std::f32::consts::PI).sin() * (30.0 + game.ball.flight * 0.12)
    });
    if height > 0.0 {
        let shade = Color::from_rgba(7, 22, 18, 120);
        draw_ellipse(
            game.ball.pos.x,
            game.ball.pos.y,
            BALL_R,
            BALL_R * 0.7,
            0.0,
            shade,
        );
    }
    draw_ball(game.ball.pos - vec2(0.0, height));
    if let Some(fake) = &game.fake_ball {
        draw_ball(fake.pos);
    }
    if game.match_speed < 1.0 {
        draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(60, 90, 170, 45));
    }
    draw_hud(game, w);
    draw_aim(game);
    draw_toast(game, w, h);
    if game.phase != Phase::GoalCelebration {
        draw_effects(game);
        draw_pressure_bar(game);
        draw_ability_tooltip(game);
    }
    if game.show_stats {
        draw_stats(game);
    }
    if game.paused {
        overlay();
        draw_centered("PAUSED", w * 0.5, h * 0.47, 72., WHITE);
        draw_centered("Press P to go on", w * 0.5, h * 0.54, 28., WHITE);
    }
    match game.phase {
        Phase::Playing => {}
        Phase::GoalCelebration => draw_goal_celebration(game, w, h),
        Phase::ChoosePlayer => draw_player_pick(game, w, h),
        Phase::ChooseUpgrade => draw_upgrade_pick(game, w, h),
        Phase::Finished => draw_finish(game, w, h),
    }
}
