use super::*;
use crate::ai::nrm;
use crate::upgrades::{upgrade_apply, upgrade_target};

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
        UpgradeStat::Iq => Color::from_rgba(193, 190, 255, 255),
        UpgradeStat::Composure => Color::from_rgba(255, 185, 218, 255),
        UpgradeStat::Dive => Color::from_rgba(125, 206, 244, 255),
        UpgradeStat::Hands => Color::from_rgba(158, 241, 180, 255),
        UpgradeStat::Height => Color::from_rgba(245, 204, 125, 255),
        UpgradeStat::Agility => Color::from_rgba(156, 235, 228, 255),
        UpgradeStat::Reaction => Color::from_rgba(247, 157, 173, 255),
    }
}

fn draw_upgrade_marks(p: &Player, center: Vec2, radius: f32, scale: f32) {
    for (i, mark) in p.upgrade_marks.iter().take(8).enumerate() {
        let angle = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * i as f32 / 8.0;
        let point = center + vec2(angle.cos(), angle.sin()) * (radius * 0.72);
        draw_circle(point.x, point.y, 3.2 * scale, upgrade_color(*mark));
        draw_circle_lines(point.x, point.y, 3.2 * scale, 0.8 * scale, WHITE);
    }
}

fn draw_player(p: &Player, idx: usize, selected: usize, carrier: Option<usize>, scale: f32) {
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
    let mouse = vec2(mouse_position().0, mouse_position().1);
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
    draw_circle(p.pos.x, y, r, color);
    // Draw legs over the body and extend the feet beyond its silhouette so they remain visible.
    let leg_color = Color::from_rgba(20, 29, 31, 255);
    let shoe_dir = if p.facing.x.abs() > 0.16 {
        p.facing.x.signum()
    } else if p.side == Side::Home {
        1.0
    } else {
        -1.0
    };
    let running = p.vel.length() > 12.0;
    let phase = time * if p.is_sprinting { 25.0 } else { 17.0 } + idx as f32 * 1.7;
    let dribbling = carrier == Some(idx) && p.dribble_cooldown > 0.55;
    for leg in [-1.0_f32, 1.0] {
        let hip = vec2(p.pos.x + leg * r * 0.25, y + r * 0.45);
        let stride = (phase + if leg > 0.0 { 0.0 } else { std::f32::consts::PI }).sin();
        let foot = if p.slide_timer > 0.0 {
            hip + vec2(shoe_dir * r * 0.28, r * 0.8)
        } else if p.kick_timer > 0.0 {
            hip + vec2(
                shoe_dir * r * 0.35,
                r * (0.65 + (1.0 - p.kick_timer / 0.42).clamp(0.0, 1.0) * 0.72),
            )
        } else if dribbling {
            hip + vec2(
                shoe_dir * r * (0.3 + (time * 18.0 + leg).sin().abs() * 0.25),
                r * (0.65 + (time * 18.0 + leg).sin().abs() * 0.42),
            )
        } else {
            hip + vec2(
                shoe_dir * r * 0.28,
                r * (0.82 + stride * if running { 0.55 } else { 0.06 }),
            )
        };
        draw_line(
            hip.x,
            hip.y,
            foot.x,
            foot.y,
            8.0 * scale,
            Color::from_rgba(235, 224, 193, 255),
        );
        draw_line(hip.x, hip.y, foot.x, foot.y, 5.4 * scale, leg_color);
        draw_ellipse(
            foot.x,
            foot.y,
            7.0 * scale,
            4.8 * scale,
            0.0,
            Color::from_rgba(244, 239, 217, 255),
        );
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
    let fs = (14. * scale).clamp(10., 14.);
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
    draw_upgrade_marks(p, vec2(p.pos.x, y), r, scale);
    if p.dive_timer > 0.0 {
        let direction = nrm(p.dive_dir);
        let start = vec2(p.pos.x, y) + direction * (r + 4.0);
        let end = start + direction * (28.0 * scale);
        draw_line(start.x, start.y, end.x, end.y, 3.0 * scale, WHITE);
        let side = vec2(-direction.y, direction.x) * 5.0 * scale;
        draw_triangle(
            end,
            end - direction * 11.0 * scale + side,
            end - direction * 11.0 * scale - side,
            WHITE,
        );
    }
    if p.slide_timer > 0.0 {
        let direction = nrm(p.slide_dir);
        let start = vec2(p.pos.x, y) + direction * (r + 2.0);
        let end = start + direction * (24.0 * scale);
        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            2.5 * scale,
            Color::from_rgba(255, 245, 188, 245),
        );
        let side = vec2(-direction.y, direction.x) * 4.0 * scale;
        draw_triangle(
            end,
            end - direction * 9.0 * scale + side,
            end - direction * 9.0 * scale - side,
            Color::from_rgba(255, 245, 188, 245),
        );
    }
    if carrier == Some(idx) {
        let dot = vec2(p.pos.x, y) + p.facing * (r + 5.);
        draw_circle(dot.x, dot.y, 5., WHITE);
        draw_circle_lines(dot.x, dot.y, 5., 1.5, DARKGRAY);
    }
}

fn draw_player_portrait(p: &Player, center: Vec2, radius: f32, scale: f32) {
    let outline = team_color(p.side);
    draw_line(
        center.x - radius * 0.34,
        center.y + radius * 0.48,
        center.x - radius * 0.42,
        center.y + radius * 0.90,
        2.5 * scale,
        Color::from_rgba(22, 31, 31, 245),
    );
    draw_line(
        center.x + radius * 0.34,
        center.y + radius * 0.48,
        center.x + radius * 0.42,
        center.y + radius * 0.90,
        2.5 * scale,
        Color::from_rgba(22, 31, 31, 245),
    );
    draw_circle(center.x, center.y, radius, role_color(p.role, p.side));
    draw_circle_lines(center.x, center.y, radius, 2.5 * scale, outline);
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
    draw_upgrade_marks(p, center, radius, scale);
}

fn draw_hud(game: &Game, w: f32, scale: f32) {
    let x = w * 0.5;
    draw_rectangle(
        x - 176. * scale,
        12. * scale,
        352. * scale,
        62. * scale,
        Color::from_rgba(12, 24, 27, 225),
    );
    draw_rectangle_lines(
        x - 176. * scale,
        12. * scale,
        352. * scale,
        62. * scale,
        1.,
        Color::from_rgba(231, 245, 225, 70),
    );
    draw_text(
        "HOME",
        x - 150. * scale,
        35. * scale,
        11. * scale,
        Color::from_rgba(145, 210, 255, 230),
    );
    draw_text(
        "AWAY",
        x + 96. * scale,
        35. * scale,
        11. * scale,
        Color::from_rgba(255, 163, 165, 230),
    );
    let score = format!("{}  -  {}", game.score[0], game.score[1]);
    let fs = (17. * scale).clamp(13., 18.);
    let m = measure_text(&score, None, fs as u16, 1.);
    draw_text(&score, x - m.width * 0.5, 61. * scale, fs, WHITE);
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
        25. * scale,
        14. * scale,
        Color::from_rgba(239, 240, 212, 255),
    );

    let p = &game.players[game.selected];
    let px = 16. * scale;
    let py = 90. * scale;
    draw_rectangle(
        px,
        py,
        205. * scale,
        84. * scale,
        Color::from_rgba(12, 24, 27, 204),
    );
    draw_text(
        &format!("{}  #{}", p.name, p.number),
        px + 11. * scale,
        py + 23. * scale,
        15. * scale,
        WHITE,
    );
    draw_text(
        &format!(
            "SPD {:02.0}   DRB {:02.0}   PAS {:02.0}",
            p.stats.speed, p.stats.dribble, p.stats.pass
        ),
        px + 11. * scale,
        py + 45. * scale,
        11. * scale,
        Color::from_rgba(206, 224, 210, 255),
    );
    draw_text(
        &format!(
            "SHT {:02.0}   TKL {:02.0}   STA {:02.0}",
            p.stats.shot,
            p.stats.tackle,
            p.stamina_now / 10.
        ),
        px + 11. * scale,
        py + 65. * scale,
        11. * scale,
        Color::from_rgba(206, 224, 210, 255),
    );
    let formation = ["BALANCED", "WIDE", "ATTACKING"][game.formation];
    let mouse = vec2(mouse_position().0, mouse_position().1);
    let form_hover = contains_point(w - 190. * scale, py, 174. * scale, 48. * scale, mouse);
    draw_rectangle(
        w - 190. * scale,
        py,
        174. * scale,
        48. * scale,
        if form_hover {
            Color::from_rgba(37, 63, 46, 238)
        } else {
            Color::from_rgba(12, 24, 27, 204)
        },
    );
    draw_rectangle_lines(
        w - 190. * scale,
        py,
        174. * scale,
        48. * scale,
        if form_hover { 2.0 } else { 1.0 },
        if form_hover {
            Color::from_rgba(196, 255, 156, 235)
        } else {
            Color::from_rgba(231, 245, 225, 70)
        },
    );
    draw_text(
        &format!("FORMATION  {}", formation),
        w - 180. * scale,
        py + 20. * scale,
        11. * scale,
        WHITE,
    );
    draw_text(
        "CLICK or Z / X",
        w - 180. * scale,
        py + 38. * scale,
        10. * scale,
        Color::from_rgba(176, 198, 189, 255),
    );

    let switch_mode = match game.quick_switch_mode {
        QuickSwitchMode::Ball => "BALL",
        QuickSwitchMode::Cursor => "CURSOR",
    };
    let switch_hover = contains_point(
        w - 190.0 * scale,
        py + 54.0 * scale,
        174.0 * scale,
        38.0 * scale,
        mouse,
    );
    draw_rectangle(
        w - 190.0 * scale,
        py + 54.0 * scale,
        174.0 * scale,
        38.0 * scale,
        if switch_hover {
            Color::from_rgba(37, 63, 46, 238)
        } else {
            Color::from_rgba(12, 24, 27, 204)
        },
    );
    draw_rectangle_lines(
        w - 190.0 * scale,
        py + 54.0 * scale,
        174.0 * scale,
        38.0 * scale,
        if switch_hover { 2.0 } else { 1.0 },
        if switch_hover {
            Color::from_rgba(196, 255, 156, 235)
        } else {
            Color::from_rgba(231, 245, 225, 70)
        },
    );
    draw_text(
        &format!("E SWITCH  ·  {}  (V)", switch_mode),
        w - 180.0 * scale,
        py + 78.0 * scale,
        10.5 * scale,
        WHITE,
    );

    let bottom = screen_height() - 18. * scale;
    draw_rectangle(
        0.,
        bottom - 44. * scale,
        w,
        52. * scale,
        Color::from_rgba(8, 20, 22, 170),
    );
    draw_text(
        "WASD MOVE  ·  SHIFT SPRINT  ·  E SWITCH PLAYER  ·  V CHANGE SWITCH TARGET  ·  RIGHT CLICK DRIBBLE / RUN",
        18. * scale,
        bottom - 22. * scale,
        10.5 * scale,
        Color::from_rgba(231, 242, 222, 235),
    );
    draw_text(
        "PULL BACK FROM BALL TO SHOOT OR HOVER A TEAMMATE TO PASS  ·  RIGHT-CLICK SLIDE  ·  Z / X FORMATION  ·  P PAUSE",
        18. * scale,
        bottom - 5. * scale,
        10.5 * scale,
        Color::from_rgba(231, 242, 222, 235),
    );
}

fn draw_aim(game: &Game, scale: f32) {
    let (mx, my) = mouse_position();
    let cursor = vec2(mx, my);
    let selected = &game.players[game.selected];
    let (start, target, receiver, color, active) = if game.aim {
        let receiver = game.hovered_receiver;
        let pull = game.drag_start - cursor;
        (
            game.aim_origin,
            receiver.map(|i| game.players[i].pos).unwrap_or_else(|| {
                let direction = if pull.length_squared() > 16.0 {
                    nrm(pull)
                } else {
                    nrm(game.players[game.ball.carrier.unwrap_or(game.selected)].facing)
                };
                game.aim_origin + direction * pull.length().max(65.0)
            }),
            receiver,
            if receiver.is_some() {
                Color::from_rgba(123, 255, 184, 245)
            } else {
                Color::from_rgba(255, 224, 118, 240)
            },
            true,
        )
    } else if selected.slide_timer > 0.0 {
        (
            selected.pos,
            selected.pos + selected.slide_dir * 150.0,
            None,
            Color::from_rgba(255, 245, 188, 245),
            true,
        )
    } else if selected.dribble_timer > 0.0 {
        (
            selected.pos,
            selected.pos + selected.dribble_dir * 135.0,
            None,
            Color::from_rgba(150, 238, 255, 245),
            true,
        )
    } else {
        (
            selected.pos,
            cursor,
            None,
            Color::from_rgba(240, 250, 238, 115),
            false,
        )
    };
    let delta = target - start;
    let dir = nrm(delta);
    let end = start
        + dir
            * if active {
                (delta.length() * 0.8).clamp(52., 300.)
            } else {
                92.0 * scale
            };
    draw_line(
        start.x,
        start.y,
        end.x,
        end.y,
        if active { 4.0 } else { 2.5 } * scale,
        color,
    );
    let side = vec2(-dir.y, dir.x) * if active { 9.0 } else { 7.0 } * scale;
    draw_triangle(
        end,
        end - dir * 19. * scale + side,
        end - dir * 19. * scale - side,
        color,
    );
    if !active {
        draw_circle(end.x, end.y, 3.0 * scale, color);
        return;
    }
    if !game.aim {
        return;
    }
    let power = (cursor.distance(game.drag_start) / 300.).clamp(0., 1.);
    draw_rectangle(
        start.x - 32. * scale,
        start.y + 22. * scale,
        64. * scale,
        6. * scale,
        Color::from_rgba(10, 20, 22, 210),
    );
    draw_rectangle(
        start.x - 32. * scale,
        start.y + 22. * scale,
        64. * scale * power,
        6. * scale,
        color,
    );
    if let Some(i) = receiver {
        let center = game.players[i].pos;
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
                    1.7 * scale,
                    color,
                );
            }
        }
        let label = format!("PASS  →  {}", game.players[i].name.to_uppercase());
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
    } else {
        draw_text(
            "SHOT",
            end.x + 8.0,
            end.y - 8.0,
            13.0 * scale,
            Color::from_rgba(255, 243, 197, 255),
        );
    }
}

fn draw_effects(game: &Game, scale: f32) {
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
        let pop = (1.0 + (1.0 - progress * 3.0).clamp(0.0, 1.0) * 0.25) * scale * rarity_scale;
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
        UpgradeStat::Iq => "Q",
        UpgradeStat::Composure => "C",
        UpgradeStat::Dive => "D",
        UpgradeStat::Hands => "H",
        UpgradeStat::Height => "H",
        UpgradeStat::Agility => "A",
        UpgradeStat::Reaction => "R",
    }
}

fn draw_toast(game: &Game, w: f32, h: f32, scale: f32) {
    if game.message_time <= 0. {
        return;
    }
    let fs = 17. * scale;
    let m = measure_text(&game.message, None, fs as u16, 1.);
    let width = m.width + 32. * scale;
    draw_rectangle(
        w * 0.5 - width * 0.5,
        h - 72. * scale,
        width,
        38. * scale,
        Color::from_rgba(12, 24, 27, 230),
    );
    draw_text(
        &game.message,
        w * 0.5 - m.width * 0.5,
        h - 47. * scale,
        fs,
        WHITE,
    );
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
        0.,
        0.,
        screen_width(),
        screen_height(),
        Color::from_rgba(6, 14, 17, 218),
    );
}

pub(super) fn contains_point(x: f32, y: f32, w: f32, h: f32, point: Vec2) -> bool {
    point.x >= x && point.x <= x + w && point.y >= y && point.y <= y + h
}

fn draw_player_pick(game: &Game, w: f32, h: f32, scale: f32) {
    overlay();
    let title = "GOAL!  PICK A TEAMMATE";
    let fs = (33. * scale).clamp(24., 36.);
    let m = measure_text(title, None, fs as u16, 1.);
    draw_text(
        title,
        w * 0.5 - m.width * 0.5,
        h * 0.20,
        fs,
        Color::from_rgba(205, 255, 155, 255),
    );
    let help = "Click a teammate card to choose who gets this upgrade.";
    let hm = measure_text(help, None, 17, 1.);
    draw_text(
        help,
        w * 0.5 - hm.width * 0.5,
        h * 0.20 + 35. * scale,
        17. * scale,
        Color::from_rgba(207, 222, 218, 255),
    );
    let cw = (w * 0.145).clamp(150., 215.);
    let gap = 18. * scale;
    let start = w * 0.5 - (cw * 5. + gap * 4.) * 0.5;
    let mouse = vec2(mouse_position().0, mouse_position().1);
    for i in 0..5 {
        let p = &game.players[i];
        let x = start + i as f32 * (cw + gap);
        let y = h * 0.34;
        let hover = contains_point(x, y, cw, h * 0.36, mouse);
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
            x + 14. * scale,
            y + 27. * scale,
            21. * scale,
            Color::from_rgba(255, 228, 133, 255),
        );
        draw_player_portrait(p, vec2(x + cw * 0.5, y + 61. * scale), 21. * scale, scale);
        let nm = if p.keeper { "GOALKEEPER" } else { p.name };
        let nmw = measure_text(nm, None, 13, 1.).width;
        draw_text(
            nm,
            x + cw * 0.5 - nmw * 0.5,
            y + 101. * scale,
            13. * scale,
            WHITE,
        );
        for (row, line) in stats_summary(p).lines().enumerate() {
            let lw = measure_text(line, None, 10, 1.).width;
            draw_text(
                line,
                x + cw * 0.5 - lw * 0.5,
                y + 133. * scale + row as f32 * 20. * scale,
                10. * scale,
                Color::from_rgba(199, 220, 209, 255),
            );
        }
        draw_text(
            "player stats",
            x + 12. * scale,
            y + h * 0.36 - 16. * scale,
            10. * scale,
            Color::from_rgba(132, 157, 149, 255),
        );
    }
    let foot = "Upgrades stay with this player for the rest of the run.";
    let fw = measure_text(foot, None, 14, 1.).width;
    draw_text(
        foot,
        w * 0.5 - fw * 0.5,
        h * 0.78,
        14. * scale,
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

fn draw_upgrade_pick(game: &Game, w: f32, h: f32, scale: f32) {
    overlay();
    let target = game.pending_target.unwrap_or(0);
    let p = &game.players[target];
    let title = format!(
        "UPGRADE  ·  {}",
        if p.keeper { "GOALKEEPER" } else { p.name }
    );
    let fs = (33. * scale).clamp(24., 36.);
    let tm = measure_text(&title, None, fs as u16, 1.);
    draw_text(
        &title,
        w * 0.5 - tm.width * 0.5,
        h * 0.19,
        fs,
        Color::from_rgba(205, 255, 155, 255),
    );
    draw_text(
        "Choose one. Each card raises a stat and adds a special effect.",
        w * 0.5 - 238. * scale,
        h * 0.19 + 34. * scale,
        16. * scale,
        Color::from_rgba(207, 222, 218, 255),
    );
    draw_player_portrait(p, vec2(w * 0.5, h * 0.28), 18.0 * scale, scale);
    let cw = (w * 0.25).clamp(220., 310.);
    let gap = 20. * scale;
    let start = w * 0.5 - (cw * 3. + gap * 2.) * 0.5;
    let mouse = vec2(mouse_position().0, mouse_position().1);
    for (i, card) in game.cards.iter().enumerate() {
        let x = start + i as f32 * (cw + gap);
        let y = h * 0.35;
        let hover = contains_point(x, y, cw, h * 0.35, mouse);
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
            if hover {
                Color::from_rgba(207, 255, 155, 255)
            } else {
                Color::from_rgba(146, 201, 154, 190)
            },
        );
        draw_text(
            "PICK THIS",
            x + 20. * scale,
            y + 34. * scale,
            14. * scale,
            Color::from_rgba(255, 228, 133, 255),
        );
        let icon_x = x + cw - 34.0 * scale;
        let icon_y = y + 29.0 * scale;
        let icon_color = upgrade_color(card.stat);
        draw_circle(
            icon_x,
            icon_y,
            16.0 * scale,
            Color::from_rgba(13, 27, 29, 255),
        );
        draw_circle_lines(icon_x, icon_y, 16.0 * scale, 2.2 * scale, icon_color);
        let glyph = upgrade_glyph(card.stat);
        let gm = measure_text(glyph, None, 16, 1.0);
        draw_text(
            glyph,
            icon_x - gm.width * 0.5,
            icon_y + 5.5 * scale,
            16.0 * scale,
            icon_color,
        );
        draw_text(
            card.title,
            x + 20. * scale,
            y + 81. * scale,
            23. * scale,
            WHITE,
        );
        for (li, line) in wrapped(card.detail, 31).iter().enumerate() {
            draw_text(
                line,
                x + 20. * scale,
                y + 119. * scale + li as f32 * 23. * scale,
                15. * scale,
                Color::from_rgba(201, 220, 208, 255),
            );
        }
        draw_text(
            "PERMANENT PLAYER UPGRADE",
            x + 20. * scale,
            y + h * 0.35 - 20. * scale,
            10. * scale,
            Color::from_rgba(143, 177, 157, 255),
        );
    }
    let foot = "Click an upgrade card to choose it. Then play resumes.";
    let fw = measure_text(foot, None, 14, 1.).width;
    draw_text(
        foot,
        w * 0.5 - fw * 0.5,
        h * 0.78,
        14. * scale,
        Color::from_rgba(176, 198, 189, 255),
    );
}

fn draw_finish(game: &Game, w: f32, h: f32, scale: f32) {
    overlay();
    let won = game.winner == Some(Side::Home);
    let title = if won { "RUN COMPLETE" } else { "RUN OVER" };
    let color = if won {
        Color::from_rgba(205, 255, 155, 255)
    } else {
        Color::from_rgba(255, 164, 160, 255)
    };
    let fs = (44. * scale).clamp(32., 50.);
    let m = measure_text(title, None, fs as u16, 1.);
    draw_text(title, w * 0.5 - m.width * 0.5, h * 0.36, fs, color);
    let score = format!("{}  -  {}", game.score[0], game.score[1]);
    let sm = measure_text(&score, None, 36, 1.);
    draw_text(
        &score,
        w * 0.5 - sm.width * 0.5,
        h * 0.47,
        36. * scale,
        WHITE,
    );
    let prompt = "The run is over. Ready for one more?";
    let pm = measure_text(prompt, None, 18, 1.);
    draw_text(
        prompt,
        w * 0.5 - pm.width * 0.5,
        h * 0.60,
        18. * scale,
        Color::from_rgba(205, 221, 211, 255),
    );
    let x = w * 0.5 - 140.0 * scale;
    let y = h * 0.67;
    let mouse = vec2(mouse_position().0, mouse_position().1);
    let hover = contains_point(x, y, 280.0 * scale, 48.0 * scale, mouse);
    draw_rectangle(
        x,
        y,
        280.0 * scale,
        48.0 * scale,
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
        y + 30.0 * scale,
        16.0 * scale,
        Color::from_rgba(19, 35, 24, 255),
    );
}

fn draw_goal_celebration(game: &Game, w: f32, h: f32, scale: f32) {
    overlay();
    let scorer = game.kick_side.other();
    let title = ["GOOOOAL!", "ABSOLUTE SCENES!", "THE NET IS STILL SHAKING!"]
        [(game.score[scorer.idx()] as usize - 1) % 3];
    let pulse = 1.0 + (get_time() as f32 * 7.0).sin().abs() * 0.07;
    let size = 48.0 * scale * pulse;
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
    draw_text(
        &score,
        w * 0.5 - sm.width * 0.5,
        h * 0.50,
        27.0 * scale,
        WHITE,
    );
    let line = "THE TEAM IS CELEBRATING";
    let lm = measure_text(line, None, 13, 1.0);
    draw_text(
        line,
        w * 0.5 - lm.width * 0.5,
        h * 0.57,
        13.0 * scale,
        Color::from_rgba(201, 220, 208, 255),
    );
}

pub(super) fn handle_phase_click(game: &mut Game, w: f32, h: f32) -> bool {
    if !is_mouse_button_pressed(MouseButton::Left) {
        return false;
    }
    let cursor = vec2(mouse_position().0, mouse_position().1);
    match game.phase {
        Phase::ChoosePlayer => {
            let scale = (w / 1280.0).clamp(0.72, 1.15);
            let cw = (w * 0.145).clamp(150.0, 215.0);
            let gap = 18.0 * scale;
            let start = w * 0.5 - (cw * 5.0 + gap * 4.0) * 0.5;
            for i in 0..5 {
                let x = start + i as f32 * (cw + gap);
                if contains_point(x, h * 0.34, cw, h * 0.36, cursor) {
                    upgrade_target(game, i + 1);
                    return true;
                }
            }
        }
        Phase::GoalCelebration => {}
        Phase::ChooseUpgrade => {
            let scale = (w / 1280.0).clamp(0.72, 1.15);
            let cw = (w * 0.25).clamp(220.0, 310.0);
            let gap = 20.0 * scale;
            let start = w * 0.5 - (cw * 3.0 + gap * 2.0) * 0.5;
            for i in 0..game.cards.len() {
                let x = start + i as f32 * (cw + gap);
                if contains_point(x, h * 0.35, cw, h * 0.35, cursor) {
                    let upgrade = game.cards[i];
                    if let Some(target) = game.pending_target {
                        upgrade_apply(&mut game.players[target], upgrade);
                        game.selected = target.min(3);
                        let side = game.kick_side;
                        let name = game.players[target].name;
                        game.phase = Phase::Playing;
                        game.reset_kickoff(w, h, side);
                        game.toast(&format!("{} learned {}!", name, upgrade.title));
                    }
                    return true;
                }
            }
        }
        Phase::Finished => {
            let scale = (w / 1280.0).clamp(0.72, 1.15);
            if contains_point(
                w * 0.5 - 140.0 * scale,
                h * 0.67,
                280.0 * scale,
                48.0 * scale,
                cursor,
            ) {
                *game = Game::new(w, h);
                game.reset_kickoff(w, h, Side::Home);
                return true;
            }
        }
        Phase::Playing => {}
    }
    false
}

pub(super) fn draw_game(game: &Game) {
    let w = screen_width();
    let h = screen_height();
    let scale = (w / 1280.).clamp(0.72, 1.15);
    draw_pitch(w, h);
    draw_text(
        super::version::GAME_VERSION,
        18.0,
        25.0,
        13.0,
        Color::from_rgba(217, 236, 217, 220),
    );
    for (i, p) in game.players.iter().enumerate() {
        draw_player(p, i, game.selected, game.ball.carrier, scale);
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
                2.5 * scale,
                color,
            );
        }
    }
    if game.possession_note_timer > 0.0 {
        let label = &game.possession_note;
        let font = 13.0 * scale;
        let m = measure_text(label, None, font as u16, 1.0);
        let x = w * 0.5 - m.width * 0.5 - 10.0 * scale;
        let y = 84.0 * scale;
        draw_rectangle(
            x,
            y - 17.0 * scale,
            m.width + 20.0 * scale,
            25.0 * scale,
            Color::from_rgba(9, 27, 31, 235),
        );
        draw_text(
            label,
            x + 10.0 * scale,
            y,
            font,
            Color::from_rgba(196, 255, 222, 255),
        );
    }
    draw_circle(
        game.ball.pos.x + 1.,
        game.ball.pos.y + 2.,
        BALL_R + 1.,
        Color::from_rgba(7, 22, 18, 95),
    );
    draw_circle(
        game.ball.pos.x,
        game.ball.pos.y,
        BALL_R,
        Color::from_rgba(246, 248, 230, 255),
    );
    draw_circle_lines(
        game.ball.pos.x,
        game.ball.pos.y,
        BALL_R,
        1.4,
        Color::from_rgba(39, 56, 52, 255),
    );
    draw_circle(
        game.ball.pos.x + 1.,
        game.ball.pos.y - 1.,
        2.8,
        Color::from_rgba(44, 60, 56, 255),
    );
    draw_hud(game, w, scale);
    draw_aim(game, scale);
    draw_toast(game, w, h, scale);
    if game.phase != Phase::GoalCelebration {
        draw_effects(game, scale);
    }
    if game.paused {
        overlay();
        let title = "PAUSED";
        let m = measure_text(title, None, 42, 1.);
        draw_text(title, w * 0.5 - m.width * 0.5, h * 0.47, 42. * scale, WHITE);
        let sub = "Press P to return to the match";
        let sm = measure_text(sub, None, 16, 1.);
        draw_text(
            sub,
            w * 0.5 - sm.width * 0.5,
            h * 0.53,
            16. * scale,
            Color::from_rgba(198, 218, 208, 255),
        );
    }
    match game.phase {
        Phase::Playing => {}
        Phase::GoalCelebration => draw_goal_celebration(game, w, h, scale),
        Phase::ChoosePlayer => draw_player_pick(game, w, h, scale),
        Phase::ChooseUpgrade => draw_upgrade_pick(game, w, h, scale),
        Phase::Finished => draw_finish(game, w, h, scale),
    }
}
