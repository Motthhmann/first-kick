use super::*;
use crate::ai::{clamp_pitch, nrm};
use crate::duel::{burst_dribble, slide_tackle};
use crate::render::{formation_button, switch_button};
use macroquad::rand::gen_range;

pub(super) fn movement_input() -> (Vec2, bool) {
    let axis = |minus, plus| is_key_down(plus) as i32 as f32 - is_key_down(minus) as i32 as f32;
    (
        vec2(axis(KeyCode::A, KeyCode::D), axis(KeyCode::W, KeyCode::S)),
        is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
    )
}

// Match time runs at 0.66 speed, so a full charge takes 0.8 real seconds.
const CHARGE_TIME: f32 = 0.53;

/// Pass to the hovered teammate, or shoot toward the cursor with the charged power.
pub(super) fn release_aim(game: &mut Game, cursor: Vec2) {
    let Some(carrier) = game
        .ball
        .carrier
        .filter(|c| game.players[*c].side == Side::Home)
    else {
        return;
    };
    let receiver = game.hovered_receiver.take().filter(|i| *i != carrier);
    let p = &game.players[carrier];
    let pos = p.pos;
    if let Some(receiver) = receiver {
        let path = game.players[receiver].pos - pos;
        let power = (path.length() / 300.0).min(1.0);
        let pace = 225.0 + power * 190.0 + p.stats.pass * 15.0 + p.pass_speed * 100.0;
        game.kick(carrier, nrm(path) * pace, false, Some(receiver));
        game.selected = receiver.min(3);
        let words = ["HERE YOU GO!", "1-2!", "ON THE RUN!", "THREADING IT!"];
        game.phrase(words[gen_range(0, words.len())], Some(carrier), pos, WHITE);
        game.spark_burst(pos, Color::from_rgba(151, 235, 255, 240), 5);
    } else {
        let direction = nrm(cursor - pos);
        let pace = 340.0
            + game.charge * 300.0
            + p.stats.shot * 15.0
            + p.shot_power * 105.0
            + p.composed_pace();
        game.kick(carrier, direction * pace, true, None);
        let words = ["HAVE A GO!", "TOP BINS!", "LET IT FLY!", "WHAT A HIT!"];
        let color = Color::from_rgba(255, 237, 166, 255);
        game.phrase(words[gen_range(0, words.len())], Some(carrier), pos, color);
        game.spark_burst(pos, Color::from_rgba(255, 224, 118, 240), 7);
    }
}

fn teammate_at(game: &Game, cursor: Vec2) -> Option<usize> {
    let distance = |i: usize| game.players[i].pos.distance(cursor);
    (0..4)
        .filter(|i| distance(*i) < PLAYER_R * 2.0)
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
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

pub(super) fn handle_inputs(game: &mut Game, dt: f32) {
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

    let home_carrier = game
        .ball
        .carrier
        .filter(|i| game.players[*i].side == Side::Home);
    if home_carrier.is_none() {
        game.aim = false;
    }
    if is_mouse_button_pressed(MouseButton::Left) {
        if formation_button().contains(cursor) {
            game.formation = (game.formation + 1) % 3;
        } else if switch_button().contains(cursor) {
            game.quick_switch_mode = match game.quick_switch_mode {
                QuickSwitchMode::Ball => QuickSwitchMode::Cursor,
                QuickSwitchMode::Cursor => QuickSwitchMode::Ball,
            };
        } else if home_carrier.is_some() {
            game.aim = true;
            game.charge = 0.0;
            game.hover_time = 0.0;
            game.hover_candidate = None;
            game.hovered_receiver = None;
        } else if let Some(i) = teammate_at(game, cursor) {
            game.selected = i;
        }
    }
    if game.aim && is_mouse_button_down(MouseButton::Left) {
        game.charge = (game.charge + dt / CHARGE_TIME).min(1.0);
        let candidate = teammate_at(game, cursor).filter(|i| Some(*i) != home_carrier);
        if candidate == game.hover_candidate {
            game.hover_time += dt;
        } else {
            game.hover_candidate = candidate;
            game.hover_time = 0.0;
            game.hovered_receiver = None;
        }
        if game.hover_time >= 0.18 {
            game.hovered_receiver = candidate;
        }
    } else if game.aim {
        game.aim = false;
        // A quick click on a teammate selects them, and letting go on the
        // player with the ball cancels the shot. Anything else is a kick.
        match teammate_at(game, cursor) {
            Some(i) if game.hovered_receiver.is_none() => game.selected = i,
            _ => release_aim(game, cursor),
        }
    }

    if is_mouse_button_pressed(MouseButton::Right) {
        let i = game.selected;
        if game.ball.carrier == Some(i) {
            let direction = nrm(cursor - game.players[i].pos);
            if burst_dribble(game, i, direction) {
                let player = &mut game.players[i];
                if player.dribble_chain_timer > 0.0 {
                    player.dribble_chain = player.dribble_chain.saturating_add(1);
                } else {
                    player.dribble_chain = 1;
                }
                player.dribble_chain_timer = 6.5;
                let pos = player.pos;
                let chain = player.dribble_chain;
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
            } else if game.players[i].dribble_cooldown > 0.0 {
                game.toast("Dribble is recharging.");
            } else {
                game.toast("Too tired to burst. Slow down to recover.");
            }
        } else if game.ball.carrier.is_none()
            || game
                .ball
                .carrier
                .is_some_and(|c| game.players[c].side == Side::Away)
        {
            slide_tackle(game);
        } else {
            game.players[i].move_target = Some(clamp_pitch(cursor, PLAYER_R));
        }
    }
}
