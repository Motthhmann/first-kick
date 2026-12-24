use super::*;
use crate::ai::{clamp_pitch, nrm, slide_tackle};
use crate::render::{formation_button, switch_button};
use macroquad::rand::gen_range;

pub(super) fn movement_input() -> (Vec2, bool) {
    let axis = |minus, plus| is_key_down(plus) as i32 as f32 - is_key_down(minus) as i32 as f32;
    (
        vec2(axis(KeyCode::A, KeyCode::D), axis(KeyCode::W, KeyCode::S)),
        is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
    )
}

pub(super) fn release_aim(game: &mut Game, cursor: Vec2) {
    let Some(carrier) = game.ball.carrier else {
        return;
    };
    if game.players[carrier].side != Side::Home {
        return;
    }
    let receiver = game
        .hovered_receiver
        .filter(|i| *i != carrier && game.players[*i].side == Side::Home);
    // Pool-cue control: pull the cursor behind the ball; the shot travels in
    // the opposite direction. Teammate hover still selects a pass recipient.
    let pull = game.drag_start - cursor;
    let direction = receiver
        .map(|i| nrm(game.players[i].pos - game.aim_origin))
        .unwrap_or_else(|| {
            if pull.length_squared() > 16.0 {
                nrm(pull)
            } else {
                game.players[carrier].facing
            }
        });
    let draw_distance = cursor.distance(game.drag_start);
    let power = (draw_distance / 300.0).clamp(0.0, 1.0);
    let p = &game.players[carrier];
    let player_pos = p.pos;
    let player_side = p.side;
    let shot_curve = p.shot_curve;
    let pass_curve = p.pass_curve;
    let shot_power = p.shot_power;
    let pass_speed = p.pass_speed;
    let shot_stat = p.stats.shot;
    let pass_stat = p.stats.pass;
    let composed_pace = p.composed_pace();
    let shot = receiver.is_none();
    let pace = if shot {
        340.0 + power * 300.0 + shot_stat * 15.0 + shot_power * 105.0 + composed_pace
    } else {
        225.0 + power * 190.0 + pass_stat * 15.0 + pass_speed * 100.0
    };
    let side = player_side;
    let curve = if shot { shot_curve } else { pass_curve };
    game.ball.pos = player_pos + direction * (PLAYER_R + BALL_R + 2.0);
    game.ball.vel = direction * pace;
    game.ball.carrier = None;
    game.ball.is_shot = shot;
    game.ball.keeper_checked = false;
    game.ball.last_side = side;
    game.ball.curve = curve;
    game.ball.aim_target = receiver;
    game.players[carrier].kick_timer = 0.28;
    game.aim = false;
    if let Some(receiver) = receiver {
        game.selected = receiver.min(3);
        let words = ["HERE YOU GO!", "1-2!", "ON THE RUN!", "THREADING IT!"];
        game.phrase(
            words[gen_range(0, words.len())],
            Some(carrier),
            player_pos,
            WHITE,
        );
        game.spark_burst(player_pos, Color::from_rgba(151, 235, 255, 240), 5);
    } else {
        let words = ["HAVE A GO!", "TOP BINS!", "LET IT FLY!", "WHAT A HIT!"];
        game.phrase(
            words[gen_range(0, words.len())],
            Some(carrier),
            player_pos,
            Color::from_rgba(255, 237, 166, 255),
        );
        game.spark_burst(player_pos, Color::from_rgba(255, 224, 118, 240), 7);
    }
    game.hovered_receiver = None;
}

fn switch_player(game: &mut Game, cursor: Vec2) {
    let target = match game.quick_switch_mode {
        QuickSwitchMode::Ball => game.ball.pos,
        QuickSwitchMode::Cursor => cursor,
    };
    if let Some(i) = (0..4).min_by(|a, b| {
        game.players[*a]
            .pos
            .distance(target)
            .total_cmp(&game.players[*b].pos.distance(target))
    }) {
        game.selected = i;
    }
}

pub(super) fn handle_inputs(game: &mut Game, w: f32, h: f32, dt: f32) {
    if is_key_pressed(KeyCode::P) && game.phase == Phase::Playing {
        game.paused = !game.paused;
    }
    if game.paused || game.phase != Phase::Playing {
        return;
    }
    if is_key_pressed(KeyCode::X) {
        game.formation = (game.formation + 1) % 3;
        let label = ["Balanced", "Wide", "Attacking"][game.formation];
        game.toast(&format!("{} formation", label));
    }
    if is_key_pressed(KeyCode::Z) {
        game.formation = (game.formation + 2) % 3;
        let label = ["Balanced", "Wide", "Attacking"][game.formation];
        game.toast(&format!("{} formation", label));
    }
    let cursor = cursor_on_pitch();
    if is_key_pressed(KeyCode::V) {
        game.quick_switch_mode = match game.quick_switch_mode {
            QuickSwitchMode::Ball => QuickSwitchMode::Cursor,
            QuickSwitchMode::Cursor => QuickSwitchMode::Ball,
        };
        game.toast(match game.quick_switch_mode {
            QuickSwitchMode::Ball => "Quick switch: nearest the ball",
            QuickSwitchMode::Cursor => "Quick switch: nearest the cursor",
        });
    }
    if is_key_pressed(KeyCode::E) {
        switch_player(game, cursor);
    }

    if is_mouse_button_pressed(MouseButton::Left) {
        if formation_button().contains(cursor) {
            game.formation = (game.formation + 1) % 3;
        } else if switch_button().contains(cursor) {
            game.quick_switch_mode = match game.quick_switch_mode {
                QuickSwitchMode::Ball => QuickSwitchMode::Cursor,
                QuickSwitchMode::Cursor => QuickSwitchMode::Ball,
            };
        } else if game
            .ball
            .carrier
            .is_some_and(|i| game.players[i].side == Side::Home)
            && cursor.distance(game.ball.pos) < PLAYER_R * 2.2
        {
            game.aim = true;
            game.drag_start = cursor;
            game.aim_origin = game.ball.pos;
            game.hover_time = 0.0;
            game.hover_candidate = None;
            game.hovered_receiver = None;
        } else if let Some(clicked) =
            (0..4).find(|i| game.players[*i].pos.distance(cursor) < PLAYER_R * 1.55)
        {
            game.selected = clicked;
            game.aim = false;
        } else if game
            .ball
            .carrier
            .is_some_and(|i| game.players[i].side == Side::Home)
        {
            game.aim = true;
            game.drag_start = cursor;
            game.aim_origin = game.ball.pos;
            game.hover_time = 0.0;
            game.hover_candidate = None;
            game.hovered_receiver = None;
        } else {
            let clicked = (0..4).min_by(|a, b| {
                game.players[*a]
                    .pos
                    .distance(cursor)
                    .total_cmp(&game.players[*b].pos.distance(cursor))
            });
            if let Some(i) =
                clicked.filter(|i| game.players[*i].pos.distance(cursor) < PLAYER_R * 1.9)
            {
                game.selected = i;
            }
        }
    }
    if is_mouse_button_down(MouseButton::Left) && game.aim {
        game.aim_origin = game.ball.pos;
        let candidate = (0..4)
            .filter(|i| Some(*i) != game.ball.carrier)
            .filter(|i| game.players[*i].pos.distance(cursor) < PLAYER_R * 2.0)
            .min_by(|a, b| {
                game.players[*a]
                    .pos
                    .distance(cursor)
                    .total_cmp(&game.players[*b].pos.distance(cursor))
            });
        if candidate == game.hover_candidate {
            if candidate.is_some() {
                game.hover_time += dt;
            }
        } else {
            game.hover_candidate = candidate;
            game.hover_time = 0.0;
            game.hovered_receiver = None;
        }
        if game.hover_time >= 0.18 {
            game.hovered_receiver = candidate;
        }
    }
    if is_mouse_button_released(MouseButton::Left) && game.aim {
        game.aim = false;
        if cursor.distance(game.drag_start) > 10.0 {
            release_aim(game, cursor);
        }
    }

    if is_mouse_button_pressed(MouseButton::Right) {
        let i = game.selected;
        if game.ball.carrier == Some(i) {
            if game.players[i].dribble_cooldown <= 0.0 {
                let player = &mut game.players[i];
                if player.dribble_chain_timer > 0.0 {
                    player.dribble_chain = player.dribble_chain.saturating_add(1);
                } else {
                    player.dribble_chain = 1;
                }
                player.dribble_chain_timer = 6.5;
                player.dribble_timer = 0.34;
                player.dribble_cooldown = 0.82;
                player.dribble_dir = nrm(cursor - player.pos);
                let pos = player.pos;
                let chain = player.dribble_chain;
                game.spark_burst(pos, Color::from_rgba(175, 242, 255, 230), 7);
                if chain >= 3 {
                    game.specialty_phrase(
                        "ANKARA MESSI!",
                        Some(i),
                        pos,
                        Color::from_rgba(255, 227, 130, 255),
                    );
                    game.spark_burst(pos, Color::from_rgba(255, 220, 95, 255), 18);
                    game.players[i].dribble_chain = 0;
                    game.players[i].dribble_chain_timer = 0.0;
                } else if gen_range(0, 100) < 5 {
                    game.rare_phrase(
                        "SENT THEM FOR A HOT DOG!",
                        Some(i),
                        pos,
                        Color::from_rgba(194, 235, 255, 255),
                    );
                } else {
                    game.phrase("ZIP!", Some(i), pos, WHITE);
                }
            } else {
                game.toast("Dribble is recharging.");
            }
        } else if game.ball.carrier.is_none()
            || game
                .ball
                .carrier
                .is_some_and(|c| game.players[c].side == Side::Away)
        {
            slide_tackle(game);
        } else {
            game.players[i].move_target = Some(clamp_pitch(cursor, w, h, PLAYER_R));
        }
    }
}
