use super::*;
use crate::ai::{clamp_pitch, nrm};
use crate::duel::{burst_dribble, knock_on, slide_tackle};
use crate::passing::{pass_safety, pass_speed, through_speed};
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

// How far the cursor may be pulled from a teammate and still aim their pass.
const PASS_LEASH: f32 = 280.0;

/// The kick that letting go now would make. Also drives the preview.
pub(super) fn planned_kick(game: &Game, cursor: Vec2) -> Option<Kick> {
    let carrier = game
        .ball
        .carrier
        .filter(|c| game.players[*c].side == Side::Home)?;
    let p = &game.players[carrier];
    if let Some(receiver) = game.hovered_receiver.filter(|i| *i != carrier) {
        let r = &game.players[receiver];
        // On the teammate it goes to feet; pulled away from them, into that space.
        let through = cursor.distance(r.pos) > PLAYER_R * 2.5;
        let to = if through {
            clamp_pitch(cursor, PLAYER_R)
        } else {
            r.pos + r.vel * 0.25
        };
        let speed = if through {
            through_speed(p, r, to)
        } else {
            pass_speed(p, p.pos.distance(to), 240.0)
        };
        // Curl it around anyone in the way when that is clearly safer.
        let safety = |bow: f32| pass_safety(game, carrier, receiver, to, bow, speed);
        let curl = p.max_curl(false);
        let mut bow = 0.0;
        for option in [-curl, curl] {
            if safety(option) > safety(bow) + 0.1 {
                bow = option;
            }
        }
        return Some(Kick {
            to,
            speed,
            bow,
            shot: false,
            full_power: false,
            receiver: Some(receiver),
            through,
        });
    }
    let direction = nrm(cursor - p.pos);
    let limit = p.max_curl(true);
    let drift = direction.angle_between(nrm(game.aim_anchor - p.pos));
    // Small mouse movements are aiming, not curl.
    let bow = if drift.abs() < 0.09 {
        0.0
    } else {
        drift.clamp(-limit, limit)
    };
    let speed = 340.0
        + game.charge * 300.0
        + p.stats.shot * 15.0
        + p.shot_power * 105.0
        + p.composed_pace();
    Some(Kick {
        bow,
        full_power: game.charge > 0.95,
        ..Kick::shot(cursor, speed)
    })
}

/// Pass to the chosen teammate, or shoot toward the cursor.
pub(super) fn release_aim(game: &mut Game, cursor: Vec2) {
    let (Some(kick), Some(carrier)) = (planned_kick(game, cursor), game.ball.carrier) else {
        return;
    };
    let pos = game.players[carrier].pos;
    let (receiver, through) = (kick.receiver, kick.through);
    game.hovered_receiver = None;
    game.kick(carrier, kick);
    if let Some(receiver) = receiver {
        if receiver < 4 {
            game.selected = receiver;
        }
        let words = if through {
            ["RUN ONTO IT!", "THREADING IT!", "IN BEHIND!"]
        } else {
            ["HERE YOU GO!", "1-2!", "TO FEET!"]
        };
        game.phrase(words[gen_range(0, words.len())], Some(carrier), pos, WHITE);
        game.spark_burst(pos, Color::from_rgba(151, 235, 255, 240), 5);
    } else {
        let words = ["HAVE A GO!", "TOP BINS!", "LET IT FLY!", "WHAT A HIT!"];
        let color = Color::from_rgba(255, 237, 166, 255);
        game.phrase(words[gen_range(0, words.len())], Some(carrier), pos, color);
        game.spark_burst(pos, Color::from_rgba(255, 224, 118, 240), 7);
    }
}

fn teammate_at(game: &Game, cursor: Vec2) -> Option<usize> {
    let distance = |i: usize| game.players[i].pos.distance(cursor);
    // A keeper can be picked out for a pass once they have left their box.
    (0..5)
        .filter(|i| !game.players[*i].protected() && distance(*i) < PLAYER_R * 2.0)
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
            game.aim_anchor = cursor;
        } else if let Some(i) = teammate_at(game, cursor).filter(|i| *i < 4) {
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
        }
        if game.hover_time >= 0.18 && candidate.is_some() {
            game.hovered_receiver = candidate;
        }
        let too_far = |i: &usize| game.players[*i].pos.distance(cursor) > PASS_LEASH;
        if game.hovered_receiver.as_ref().is_some_and(too_far) {
            game.hovered_receiver = None;
        }
        // Swinging a long way round is choosing a new target, not curling.
        if let Some(c) = home_carrier {
            let from = game.players[c].pos;
            let swing = nrm(cursor - from).angle_between(nrm(game.aim_anchor - from));
            if swing.abs() > 1.05 {
                game.aim_anchor = cursor;
            }
        }
    } else if game.aim {
        game.aim = false;
        // A quick click on a teammate selects them, and letting go on the
        // player with the ball cancels the shot. Anything else is a kick.
        match teammate_at(game, cursor) {
            Some(i) if game.hovered_receiver.is_none() || Some(i) == home_carrier => {
                if i < 4 {
                    game.selected = i;
                }
                game.hovered_receiver = None;
            }
            _ => release_aim(game, cursor),
        }
    }

    if is_mouse_button_pressed(MouseButton::Right) {
        let i = game.selected;
        if game.ball.carrier == Some(i) {
            let direction = nrm(cursor - game.players[i].pos);
            if game.players[i].is_sprinting {
                if knock_on(game, i, direction) {
                    game.phrase("CATCH ME!", Some(i), game.players[i].pos, WHITE);
                } else {
                    game.toast("Not ready to knock it on yet.");
                }
            } else if burst_dribble(game, i, direction) {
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
