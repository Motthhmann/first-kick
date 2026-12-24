use super::*;
use crate::abilities::{DECOY_LIFE, evolution};
use crate::ai::nrm;
use crate::controls::planned_kick;
use crate::diagnostics::report;
use crate::duel::{max_pressure, pressers, tackle_zone};
use crate::passing::arc_point;
use crate::upgrades::{next_match, title_of, upgrade_apply, upgrade_target};

// Each layout is defined once and used for both drawing and clicking.
pub(super) fn formation_button() -> Rect {
    Rect::new(W - 190.0, 90.0, 174.0, 48.0)
}

pub(super) fn switch_button() -> Rect {
    Rect::new(W - 190.0, 144.0, 174.0, 38.0)
}

fn card_row(i: usize, count: f32, width: f32, gap: f32, y: f32, height: f32) -> Rect {
    let start = (W - width * count - gap * (count - 1.0)) * 0.5;
    Rect::new(start + i as f32 * (width + gap), y, width, height)
}

fn player_card(i: usize) -> Rect {
    card_row(i, 5.0, 186.0, 18.0, H * 0.34, H * 0.36)
}

fn upgrade_card(i: usize) -> Rect {
    card_row(i, 3.0, 310.0, 20.0, H * 0.35, H * 0.35)
}

fn restart_button() -> Rect {
    Rect::new(W * 0.5 - 140.0, H * 0.67, 280.0, 48.0)
}

// Shadows macroquad's draw_text: renders glyphs at the window's real size so
// text stays sharp when the pitch is scaled. Quarter steps limit cached sizes.
fn draw_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let zoom = (fit_pitch(screen_width(), screen_height()).0 * 4.0).ceil() / 4.0;
    let pixels = (size * zoom).round().max(1.0);
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font_size: pixels as u16,
            font_scale: size / pixels,
            color,
            ..Default::default()
        },
    );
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
    if near.is_empty() && game.pressure <= 0.0 {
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
    let width = 0.62 * max_pressure(p);
    let (x, y) = (p.pos.x - width * 0.5, p.pos.y - PLAYER_R - 22.0);
    draw_rectangle(
        x - 2.0,
        y - 2.0,
        width + 4.0,
        11.0,
        Color::from_rgba(8, 18, 20, 235),
    );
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
        draw_rectangle(x + width * zone, y, width * (1.0 - zone), 7.0, zone_color);
    }
    draw_rectangle(x, y, width * strain, 7.0, fill);
    if let Some(zone) = zone {
        let zone_x = x + width * zone;
        draw_line(zone_x, y - 3.0, zone_x, y + 10.0, 2.0, WHITE);
        if defending && strain >= zone && near.iter().any(|(i, _)| *i == game.selected) {
            let label = "SLIDE!";
            let m = measure_text(label, None, 14, 1.0);
            draw_text(label, p.pos.x - m.width * 0.5, y - 7.0, 14.0, WHITE);
        }
    }
}

fn draw_stats(game: &Game) {
    let area = Rect::new(16.0, 186.0, 270.0, 482.0);
    draw_rectangle(
        area.x,
        area.y,
        area.w,
        area.h,
        Color::from_rgba(8, 18, 20, 225),
    );
    for (row, line) in report(&[game.stats]).lines().enumerate() {
        let y = area.y + 22.0 + row as f32 * 17.0;
        draw_text(
            line,
            area.x + 10.0,
            y,
            15.0,
            Color::from_rgba(214, 232, 220, 255),
        );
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
    let fs = 14.0;
    let text = measure_text(&label, None, fs as u16, 1.);
    draw_text(
        &label,
        p.pos.x - text.width * 0.5,
        y + text.height * 0.34,
        fs,
        Color::from_rgba(15, 32, 31, 255),
    );
    let eye = Color::from_rgba(25, 40, 39, 255);
    draw_circle(p.pos.x - 5.0, y - 3.0, 1.8, eye);
    draw_circle(p.pos.x + 5.0, y - 3.0, 1.8, eye);
    draw_line(p.pos.x - 4.0, y + 5.0, p.pos.x + 4.0, y + 5.0, 1.3, eye);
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
    if carrier == Some(idx) {
        let dot = vec2(p.pos.x, y) + p.facing * (r + 5.);
        draw_circle(dot.x, dot.y, 5., WHITE);
        draw_circle_lines(dot.x, dot.y, 5., 1.5, DARKGRAY);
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
    let height = 30.0 + 18.0 * lines.len() as f32;
    let x = (p.pos.x + 30.0).min(W - 190.0);
    let y = (p.pos.y - height - 10.0).max(80.0);
    draw_rectangle(x, y, 180.0, height, Color::from_rgba(8, 18, 20, 235));
    draw_rectangle_lines(x, y, 180.0, height, 1.5, team_color(p.side));
    draw_text(p.name, x + 10.0, y + 19.0, 14.0, team_color(p.side));
    for (row, line) in lines.iter().enumerate() {
        draw_text(line, x + 10.0, y + 38.0 + row as f32 * 18.0, 14.0, WHITE);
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
    draw_rectangle(x - 176., 12., 352., 62., Color::from_rgba(12, 24, 27, 225));
    draw_rectangle_lines(
        x - 176.,
        12.,
        352.,
        62.,
        1.,
        Color::from_rgba(231, 245, 225, 70),
    );
    draw_text(
        "HOME",
        x - 150.,
        35.,
        11.,
        Color::from_rgba(145, 210, 255, 230),
    );
    draw_text(
        "AWAY",
        x + 96.,
        35.,
        11.,
        Color::from_rgba(255, 163, 165, 230),
    );
    let score = format!("{}  -  {}", game.score[0], game.score[1]);
    let fs = 17.0;
    let m = measure_text(&score, None, fs as u16, 1.);
    draw_text(&score, x - m.width * 0.5, 61., fs, WHITE);
    let time = if game.overtime {
        "OT".to_owned()
    } else {
        format!(
            "{:02}:{:02}",
            (game.time_left.max(0.) as u32) / 60,
            (game.time_left.max(0.) as u32) % 60
        )
    };
    let tm = measure_text(&time, None, 14, 1.);
    draw_text(
        &time,
        x - tm.width * 0.5,
        25.,
        14.,
        Color::from_rgba(239, 240, 212, 255),
    );

    let stage = format!("MATCH {}/{RUN_LENGTH}", game.stage);
    draw_text(
        &stage,
        x - 162.0,
        62.0,
        12.0,
        Color::from_rgba(255, 224, 140, 255),
    );

    let p = &game.players[game.selected];
    let px = 16.;
    let py = 90.;
    let panel = 84.0 + 17.0 * p.abilities.len() as f32;
    draw_rectangle(px, py, 205., panel, Color::from_rgba(12, 24, 27, 204));
    for (row, ability) in p.abilities.iter().enumerate() {
        let y = py + 84.0 + row as f32 * 17.0;
        draw_text(
            &ability_line(p, *ability),
            px + 11.0,
            y,
            13.0,
            quality_color(3),
        );
    }
    draw_text(
        &format!("{}  #{}", p.name, p.number),
        px + 11.,
        py + 23.,
        15.,
        WHITE,
    );
    draw_text(
        &format!(
            "SPD {:02.0}   DRB {:02.0}   PAS {:02.0}",
            p.stats.speed, p.stats.dribble, p.stats.pass
        ),
        px + 11.,
        py + 45.,
        11.,
        Color::from_rgba(206, 224, 210, 255),
    );
    draw_text(
        &format!(
            "SHT {:02.0}   TKL {:02.0}   STA {:02.0}",
            p.stats.shot,
            p.stats.tackle,
            p.stamina_now / 10.
        ),
        px + 11.,
        py + 65.,
        11.,
        Color::from_rgba(206, 224, 210, 255),
    );
    let formation = ["BALANCED", "WIDE", "ATTACKING"][game.formation];
    let mouse = cursor_on_pitch();
    let area = formation_button();
    draw_button_panel(area, mouse);
    draw_text(
        &format!("FORMATION  {}", formation),
        area.x + 10.0,
        area.y + 20.0,
        11.0,
        WHITE,
    );
    draw_text(
        "CLICK or Z / X",
        area.x + 10.0,
        area.y + 38.0,
        10.0,
        Color::from_rgba(176, 198, 189, 255),
    );

    let switch_mode = match game.quick_switch_mode {
        QuickSwitchMode::Ball => "BALL",
        QuickSwitchMode::Cursor => "CURSOR",
    };
    let area = switch_button();
    draw_button_panel(area, mouse);
    draw_text(
        &format!("E SWITCH  ·  {}  (V)", switch_mode),
        area.x + 10.0,
        area.y + 24.0,
        10.5,
        WHITE,
    );

    let bottom = H - 18.;
    draw_rectangle(0., bottom - 44., w, 52., Color::from_rgba(8, 20, 22, 170));
    draw_text(
        "WASD MOVE  ·  SHIFT SPRINT  ·  E SWITCH PLAYER  ·  V CHANGE SWITCH TARGET  ·  RIGHT CLICK DRIBBLE PAST, OR KNOCK IT AHEAD WHILE SPRINTING",
        18.,
        bottom - 22.,
        10.5,
        Color::from_rgba(231, 242, 222, 235),
    );
    draw_text(
        "HOLD LEFT CLICK TO SHOOT, DRAG SIDEWAYS TO CURL  ·  HOVER A TEAMMATE TO PASS, THEN PULL INTO SPACE FOR A THROUGH BALL  ·  RIGHT CLICK SLIDES  ·  Z / X FORMATION  ·  P PAUSE",
        18.,
        bottom - 5.,
        10.5,
        Color::from_rgba(231, 242, 222, 235),
    );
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
    let cursor = cursor_on_pitch();
    let Some((kick, carrier)) = planned_kick(game, cursor)
        .filter(|_| game.aim)
        .zip(game.ball.carrier)
    else {
        let p = &game.players[game.selected];
        let (dir, length, color) = if p.slide_timer > 0.0 {
            (p.slide_dir, 150.0, Color::from_rgba(255, 245, 188, 245))
        } else if p.dribble_timer > 0.0 {
            (p.dribble_dir, 135.0, Color::from_rgba(150, 238, 255, 245))
        } else {
            (
                nrm(cursor - p.pos),
                92.0,
                Color::from_rgba(240, 250, 238, 115),
            )
        };
        draw_arrow(p.pos, p.pos + dir * length, 2.5, 15.0, color);
        return;
    };
    let from = game.players[carrier].pos;
    let Some(i) = kick.receiver else {
        // From pale yellow to red as the shot charges.
        let charge = game.charge;
        let color = Color::new(1.0, 0.92 - 0.52 * charge, 0.52 - 0.24 * charge, 0.95);
        draw_path(from, kick.to, kick.bow, 3.0 + 3.0 * charge, color);
        let back = Color::from_rgba(10, 20, 22, 210);
        draw_rectangle(from.x - 32.0, from.y + 34.0, 64.0, 7.0, back);
        draw_rectangle(from.x - 32.0, from.y + 34.0, 64.0 * charge, 7.0, color);
        return;
    };
    let color = Color::from_rgba(123, 255, 184, 245);
    let center = game.players[i].pos;
    let end = if kick.through {
        // Where the ball goes, and the run the teammate will make to it.
        draw_circle_lines(kick.to.x, kick.to.y, 15.0, 2.5, color);
        for dash in (0..10).step_by(2) {
            let a = center.lerp(kick.to, dash as f32 / 10.0);
            let b = center.lerp(kick.to, (dash + 1) as f32 / 10.0);
            draw_line(a.x, a.y, b.x, b.y, 2.0, color);
        }
        kick.to - nrm(kick.to - from) * 15.0
    } else {
        center - nrm(center - from) * 34.0
    };
    draw_path(from, end, kick.bow, 4.0, color);

    let phase = get_time() as f32 * 4.5;
    for arc in 0..2 {
        let radius = 29.0 + arc as f32 * 5.0;
        let start = phase + arc as f32 * std::f32::consts::PI;
        let segments = 16;
        for segment in 0..segments {
            let a = start + std::f32::consts::PI * segment as f32 / segments as f32;
            let b = start + std::f32::consts::PI * (segment + 1) as f32 / segments as f32;
            draw_line(
                center.x + a.cos() * radius,
                center.y + a.sin() * radius,
                center.x + b.cos() * radius,
                center.y + b.sin() * radius,
                1.7,
                color,
            );
        }
    }
    let name = game.players[i].name.to_uppercase();
    let label = if kick.through {
        format!("SEND {name} RUNNING")
    } else {
        format!("PASS TO {name}")
    };
    let m = measure_text(&label, None, 14, 1.0);
    draw_rectangle(
        center.x - m.width * 0.5 - 9.0,
        center.y - 57.0,
        m.width + 18.0,
        24.0,
        Color::from_rgba(11, 34, 30, 230),
    );
    draw_text(
        &label,
        center.x - m.width * 0.5,
        center.y - 40.0,
        14.0,
        color,
    );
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
        let size = (20.0 * pop).clamp(14.0, 34.0);
        let measure = measure_text(&popup.text, None, size as u16, 1.0);
        let x = popup.pos.x - measure.width * 0.5;
        let mut y = popup.pos.y;
        for _ in 0..8 {
            let overlaps = occupied.iter().any(|(left, top, right, bottom)| {
                x < *right && x + measure.width > *left && y - size < *bottom && y > *top
            });
            if !overlaps {
                break;
            }
            y -= size * 0.92;
        }
        occupied.push((x, y - size, x + measure.width, y));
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
                x + measure.width + 2.0,
                y - size * 0.43,
                x + measure.width + 7.0,
                y - size * 0.43,
                2.0,
                accent,
            );
        }
    }
}

fn upgrade_glyph(stat: UpgradeStat) -> &'static str {
    match stat {
        UpgradeStat::Shot => "S",
        UpgradeStat::Dribble => "D",
        UpgradeStat::Pass => "P",
        UpgradeStat::Tackle => "T",
        UpgradeStat::Physique => "F",
        UpgradeStat::Speed => "V",
        UpgradeStat::Stamina => "E",
        UpgradeStat::Vision => "I",
        UpgradeStat::Composure => "C",
        UpgradeStat::Dive => "D",
        UpgradeStat::Hands => "H",
        UpgradeStat::Height => "H",
        UpgradeStat::Agility => "A",
        UpgradeStat::Reaction => "R",
    }
}

fn draw_toast(game: &Game, w: f32, h: f32) {
    if game.message_time <= 0. {
        return;
    }
    let fs = 17.;
    let m = measure_text(&game.message, None, fs as u16, 1.);
    let width = m.width + 32.;
    draw_rectangle(
        w * 0.5 - width * 0.5,
        h - 72.,
        width,
        38.,
        Color::from_rgba(12, 24, 27, 230),
    );
    draw_text(&game.message, w * 0.5 - m.width * 0.5, h - 47., fs, WHITE);
}

fn stats_summary(p: &Player) -> String {
    if p.keeper {
        format!(
            "DIV {:02.0} HND {:02.0} PAS {:02.0} TKL {:02.0}\nHGT {:02.0} AGI {:02.0} STA {:02.0}\nVIS {:02.0} IQ {:02.0} REA {:02.0}",
            p.stats.dive,
            p.stats.hands,
            p.stats.pass,
            p.stats.tackle,
            p.stats.height,
            p.stats.agility,
            p.stats.stamina,
            p.stats.vision,
            p.stats.iq,
            p.stats.reaction
        )
    } else {
        format!(
            "SHT {:02.0} DRB {:02.0} PAS {:02.0} TKL {:02.0}\nPHY {:02.0} SPD {:02.0} STA {:02.0}\nVIS {:02.0} IQ {:02.0} CMP {:02.0}",
            p.stats.shot,
            p.stats.dribble,
            p.stats.pass,
            p.stats.tackle,
            p.stats.physique,
            p.stats.speed,
            p.stats.stamina,
            p.stats.vision,
            p.stats.iq,
            p.stats.composure
        )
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
    let title = if game.win_pick {
        "MATCH WON!  PICK A TEAMMATE"
    } else {
        "GOAL!  PICK A TEAMMATE"
    };
    let fs = 33.0;
    let m = measure_text(title, None, fs as u16, 1.);
    draw_text(
        title,
        w * 0.5 - m.width * 0.5,
        h * 0.20,
        fs,
        Color::from_rgba(205, 255, 155, 255),
    );
    let help = if game.win_pick {
        "Winning a match gives better cards. Choose who gets one."
    } else {
        "Click a teammate card to choose who gets this upgrade."
    };
    let hm = measure_text(help, None, 17, 1.);
    draw_text(
        help,
        w * 0.5 - hm.width * 0.5,
        h * 0.20 + 35.,
        17.,
        Color::from_rgba(207, 222, 218, 255),
    );
    let mouse = cursor_on_pitch();
    for (i, p) in game.players.iter().take(5).enumerate() {
        let card = player_card(i);
        let Rect { x, y, w: cw, .. } = card;
        let hover = card.contains(mouse);
        draw_rectangle(
            x,
            y,
            cw,
            h * 0.36,
            if hover {
                Color::from_rgba(39, 65, 54, 255)
            } else {
                Color::from_rgba(22, 39, 40, 245)
            },
        );
        draw_rectangle_lines(
            x,
            y,
            cw,
            h * 0.36,
            2.,
            if hover {
                Color::from_rgba(255, 231, 139, 255)
            } else {
                Color::from_rgba(119, 153, 141, 160)
            },
        );
        draw_text(
            "CLICK",
            x + 14.,
            y + 27.,
            21.,
            Color::from_rgba(255, 228, 133, 255),
        );
        draw_player_portrait(p, vec2(x + cw * 0.5, y + 61.), 21.);
        let nm = if p.keeper { "GOALKEEPER" } else { p.name };
        let nmw = measure_text(nm, None, 13, 1.).width;
        draw_text(nm, x + cw * 0.5 - nmw * 0.5, y + 101., 13., WHITE);
        for (row, line) in stats_summary(p).lines().enumerate() {
            let lw = measure_text(line, None, 10, 1.).width;
            draw_text(
                line,
                x + cw * 0.5 - lw * 0.5,
                y + 133. + row as f32 * 20.,
                10.,
                Color::from_rgba(199, 220, 209, 255),
            );
        }
        for (row, ability) in p.abilities.iter().take(5).enumerate() {
            let line = ability_line(p, *ability);
            let lw = measure_text(&line, None, 13, 1.).width;
            draw_text(
                &line,
                x + cw * 0.5 - lw * 0.5,
                y + 206. + row as f32 * 16.,
                13.,
                quality_color(3),
            );
        }
    }
    let foot = "Upgrades stay with this player for the rest of the run.";
    let fw = measure_text(foot, None, 14, 1.).width;
    draw_text(
        foot,
        w * 0.5 - fw * 0.5,
        h * 0.78,
        14.,
        Color::from_rgba(176, 198, 189, 255),
    );
}

fn wrapped(text: &str, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + word.len() + 1 > limit {
            out.push(line);
            line = String::new();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

fn draw_upgrade_pick(game: &Game, w: f32, h: f32) {
    overlay();
    let target = game.pending_target.unwrap_or(0);
    let p = &game.players[target];
    let title = format!(
        "UPGRADE  ·  {}",
        if p.keeper { "GOALKEEPER" } else { p.name }
    );
    let fs = 33.0;
    let tm = measure_text(&title, None, fs as u16, 1.);
    draw_text(
        &title,
        w * 0.5 - tm.width * 0.5,
        h * 0.19,
        fs,
        Color::from_rgba(205, 255, 155, 255),
    );
    draw_text(
        "Choose one. Higher quality is rarer and changes more, sometimes at a price.",
        w * 0.5 - 262.,
        h * 0.19 + 34.,
        16.,
        Color::from_rgba(207, 222, 218, 255),
    );
    draw_player_portrait(p, vec2(w * 0.5, h * 0.28), 18.0);
    let mouse = cursor_on_pitch();
    for (i, card) in game.cards.iter().enumerate() {
        let area = upgrade_card(i);
        let Rect { x, y, w: cw, .. } = area;
        let hover = area.contains(mouse);
        draw_rectangle(
            x,
            y,
            cw,
            h * 0.35,
            if hover {
                Color::from_rgba(42, 68, 51, 255)
            } else {
                Color::from_rgba(22, 39, 40, 248)
            },
        );
        draw_rectangle_lines(
            x,
            y,
            cw,
            h * 0.35,
            if hover { 3.0 } else { 2.0 },
            quality_color(card.quality),
        );
        draw_text(
            &format!("QUALITY {}", card.quality),
            x + 20.,
            y + 34.,
            14.,
            quality_color(card.quality),
        );
        let icon_x = x + cw - 34.0;
        let icon_y = y + 29.0;
        let icon_color = upgrade_color(card.stat);
        draw_circle(icon_x, icon_y, 16.0, Color::from_rgba(13, 27, 29, 255));
        draw_circle_lines(icon_x, icon_y, 16.0, 2.2, icon_color);
        let glyph = upgrade_glyph(card.stat);
        let gm = measure_text(glyph, None, 16, 1.0);
        draw_text(
            glyph,
            icon_x - gm.width * 0.5,
            icon_y + 5.5,
            16.0,
            icon_color,
        );
        draw_text(card.title, x + 20., y + 81., 23., WHITE);
        let good = wrapped(card.detail, 31);
        let good = good
            .iter()
            .map(|line| (line, Color::from_rgba(201, 220, 208, 255)));
        let bad = wrapped(card.drawback, 31);
        let bad = bad
            .iter()
            .map(|line| (line, Color::from_rgba(255, 138, 128, 255)));
        for (li, (line, color)) in good.chain(bad).enumerate() {
            draw_text(line, x + 20., y + 119. + li as f32 * 23., 15., color);
        }
        let note = card
            .ability
            .and_then(evolution)
            .map_or("Stays with this player for the run".to_owned(), |e| {
                format!("Evolves: {}", e.task)
            });
        draw_text(
            &note,
            x + 20.,
            y + h * 0.35 - 20.,
            13.,
            Color::from_rgba(143, 177, 157, 255),
        );
    }
    let foot = if game.win_pick {
        "Click a card to choose it. Then the next match starts against a stronger team."
    } else {
        "Click a card to choose it. Then play resumes."
    };
    let fw = measure_text(foot, None, 14, 1.).width;
    draw_text(
        foot,
        w * 0.5 - fw * 0.5,
        h * 0.78,
        14.,
        Color::from_rgba(176, 198, 189, 255),
    );
}

fn draw_finish(game: &Game, w: f32, h: f32) {
    overlay();
    let won = game.winner == Some(Side::Home);
    let title = if won { "RUN COMPLETE" } else { "RUN OVER" };
    let color = if won {
        Color::from_rgba(205, 255, 155, 255)
    } else {
        Color::from_rgba(255, 164, 160, 255)
    };
    let fs = 44.0;
    let m = measure_text(title, None, fs as u16, 1.);
    draw_text(title, w * 0.5 - m.width * 0.5, h * 0.36, fs, color);
    let score = format!("{}  -  {}", game.score[0], game.score[1]);
    let sm = measure_text(&score, None, 36, 1.);
    draw_text(&score, w * 0.5 - sm.width * 0.5, h * 0.47, 36., WHITE);
    let prompt = if won {
        format!("You won all {RUN_LENGTH} matches. Ready for one more run?")
    } else {
        format!("Your run ended in match {} of {RUN_LENGTH}.", game.stage)
    };
    let pm = measure_text(&prompt, None, 18, 1.);
    draw_text(
        &prompt,
        w * 0.5 - pm.width * 0.5,
        h * 0.60,
        18.,
        Color::from_rgba(205, 221, 211, 255),
    );
    let mouse = cursor_on_pitch();
    let button_area = restart_button();
    let Rect { x, y, .. } = button_area;
    let hover = button_area.contains(mouse);
    draw_rectangle(
        x,
        y,
        280.0,
        48.0,
        if hover {
            Color::from_rgba(206, 255, 155, 255)
        } else {
            Color::from_rgba(147, 205, 112, 255)
        },
    );
    let button = "PLAY ANOTHER RUN";
    let bm = measure_text(button, None, 16, 1.0);
    draw_text(
        button,
        w * 0.5 - bm.width * 0.5,
        y + 30.0,
        16.0,
        Color::from_rgba(19, 35, 24, 255),
    );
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
    let size = 48.0 * pulse;
    let m = measure_text(title, None, size as u16, 1.0);
    draw_text(
        title,
        w * 0.5 - m.width * 0.5,
        h * 0.39,
        size,
        Color::from_rgba(255, 239, 164, 255),
    );
    let score = format!("{}  -  {}", game.score[0], game.score[1]);
    let sm = measure_text(&score, None, 27, 1.0);
    draw_text(&score, w * 0.5 - sm.width * 0.5, h * 0.50, 27.0, WHITE);
    let line = if ours {
        "THE TEAM IS CELEBRATING"
    } else {
        "NO UPGRADE FOR CONCEDING. GO AND GET IT BACK."
    };
    let lm = measure_text(line, None, 13, 1.0);
    draw_text(
        line,
        w * 0.5 - lm.width * 0.5,
        h * 0.57,
        13.0,
        Color::from_rgba(201, 220, 208, 255),
    );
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
        let label = &game.possession_note;
        let font = 13.0;
        let m = measure_text(label, None, font as u16, 1.0);
        let x = w * 0.5 - m.width * 0.5 - 10.0;
        let y = 84.0;
        draw_rectangle(
            x,
            y - 17.0,
            m.width + 20.0,
            25.0,
            Color::from_rgba(9, 27, 31, 235),
        );
        draw_text(
            label,
            x + 10.0,
            y,
            font,
            Color::from_rgba(196, 255, 222, 255),
        );
    }
    draw_ball(game.ball.pos);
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
        let title = "PAUSED";
        let m = measure_text(title, None, 42, 1.);
        draw_text(title, w * 0.5 - m.width * 0.5, h * 0.47, 42., WHITE);
        let sub = "Press P to return to the match";
        let sm = measure_text(sub, None, 16, 1.);
        draw_text(
            sub,
            w * 0.5 - sm.width * 0.5,
            h * 0.53,
            16.,
            Color::from_rgba(198, 218, 208, 255),
        );
    }
    match game.phase {
        Phase::Playing => {}
        Phase::GoalCelebration => draw_goal_celebration(game, w, h),
        Phase::ChoosePlayer => draw_player_pick(game, w, h),
        Phase::ChooseUpgrade => draw_upgrade_pick(game, w, h),
        Phase::Finished => draw_finish(game, w, h),
    }
}
