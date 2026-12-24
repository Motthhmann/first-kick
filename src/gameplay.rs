use super::*;
use crate::ai::{clamp_pitch, nrm, player_speed, update_ai};
use macroquad::rand::gen_range;

fn score_goal(game: &mut Game, side: Side) {
    game.score[side.idx()] += 1;
    game.kick_side = side.other();
    game.ball.carrier = None;
    game.ball.vel = Vec2::ZERO;
    game.aim = false;
    let words = ["GOOOAL!", "TOP CORNER!", "GET IN!", "ABSOLUTE SCENES!"];
    game.phrase(
        words[gen_range(0, words.len())],
        None,
        game.ball.pos,
        Color::from_rgba(255, 238, 154, 255),
    );
    game.spark_burst(game.ball.pos, Color::from_rgba(255, 229, 111, 255), 28);
    if game.score[side.idx()] >= 3 || game.overtime {
        game.next_phase = Phase::Finished;
        game.winner = Some(side);
    } else {
        game.next_phase = Phase::ChoosePlayer;
        game.pending_target = None;
    }
    game.phase = Phase::GoalCelebration;
    game.celebration_timer = 3.8;
    let cheers = [
        "GET IN!",
        "WHAT A HIT!",
        "WE LOVE THIS GAME!",
        "THAT'S THE ONE!",
        "YEAH, BABY!",
    ];
    for i in 0..10 {
        if game.players[i].side != side {
            continue;
        }
        let phrase = cheers[gen_range(0, cheers.len())];
        game.add_phrase(
            phrase,
            Some(i),
            game.players[i].pos,
            Color::from_rgba(255, 241, 174, 255),
            PhraseRarity::Common,
            i as f32 * 0.16,
        );
    }
}

fn update_effects(game: &mut Game, dt: f32) {
    for popup in &mut game.popups {
        if let Some(i) = popup.player {
            if let Some(p) = game.players.get(i) {
                let lane = (i % 4) as f32 - 1.5;
                popup.pos = p.pos + vec2(lane * 10.0, -30.0 - (i % 3) as f32 * 4.0);
            }
        }
        if popup.delay > 0.0 {
            popup.delay = (popup.delay - dt).max(0.0);
            continue;
        }
        popup.life -= dt;
        popup.pos.y -= 24.0 * dt;
    }
    game.popups.retain(|p| p.life > 0.0);
    for particle in &mut game.particles {
        particle.life -= dt;
        particle.pos += particle.vel * dt;
        particle.vel *= (1.0 - 1.7 * dt).clamp(0.0, 1.0);
    }
    game.particles.retain(|p| p.life > 0.0);
    for p in &mut game.players {
        p.flash_timer = (p.flash_timer - dt).max(0.0);
        p.hit_scale = (p.hit_scale - dt * 1.8).max(0.0);
        p.dribble_cooldown = (p.dribble_cooldown - dt).max(0.0);
        p.kick_timer = (p.kick_timer - dt).max(0.0);
        p.dive_timer = (p.dive_timer - dt).max(0.0);
        p.dive_cooldown = (p.dive_cooldown - dt).max(0.0);
        p.dribble_chain_timer = (p.dribble_chain_timer - dt).max(0.0);
        p.talk_cooldown = (p.talk_cooldown - dt).max(0.0);
    }
    game.possession_grace = (game.possession_grace - dt).max(0.0);
    game.possession_note_timer = (game.possession_note_timer - dt).max(0.0);
    if game.possession_grace <= 0.0 {
        game.grace_carrier = None;
    }
}

fn swept_circle_contact(start: Vec2, end: Vec2, center: Vec2, radius: f32) -> Option<(f32, Vec2)> {
    let path = end - start;
    let length_sq = path.length_squared();
    let t = if length_sq > 0.001 {
        ((center - start).dot(path) / length_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let closest = start + path * t;
    (closest.distance(center) <= radius).then_some((t, closest))
}

pub(super) fn update_game(game: &mut Game, dt: f32, w: f32, h: f32) {
    if game.paused {
        return;
    }
    update_effects(game, dt);
    if game.phase == Phase::GoalCelebration {
        game.celebration_timer -= dt;
        if game.celebration_timer <= 0.0 {
            game.phase = game.next_phase;
        }
        return;
    }
    if game.phase != Phase::Playing {
        return;
    }
    game.time_left -= dt;
    if game.time_left <= 0. && !game.overtime {
        if game.score[0] == game.score[1] {
            game.overtime = true;
            game.toast("Sudden death! Next goal wins.");
        } else {
            game.phase = Phase::Finished;
            game.winner = Some(if game.score[0] > game.score[1] {
                Side::Home
            } else {
                Side::Away
            });
            return;
        }
    }
    game.message_time = (game.message_time - dt).max(0.);
    let selected = game.selected;
    let mut movement = Vec2::ZERO;
    if is_key_down(KeyCode::W) {
        movement.y -= 1.;
    }
    if is_key_down(KeyCode::S) {
        movement.y += 1.;
    }
    if is_key_down(KeyCode::A) {
        movement.x -= 1.;
    }
    if is_key_down(KeyCode::D) {
        movement.x += 1.;
    }
    if movement.length_squared() <= 0.01 {
        if let Some(target) = game.players[selected].move_target {
            if game.players[selected].pos.distance(target) < 9.0 {
                game.players[selected].move_target = None;
            } else {
                movement = nrm(target - game.players[selected].pos);
            }
        }
    } else {
        game.players[selected].move_target = None;
    }
    let sprint = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
    let player = &mut game.players[selected];
    player.is_sprinting = sprint && movement.length_squared() > 0.01 && player.stamina_now > 2.0;
    if player.slide_timer <= 0.0 && player.dribble_timer > 0.0 {
        player.vel = player.dribble_dir * (player_speed(player, w) * 1.75);
        player.facing = player.dribble_dir;
        player.pos = clamp_pitch(player.pos + player.vel * dt, w, h, PLAYER_R);
    } else if player.slide_timer <= 0.0 && movement.length_squared() > 0.01 {
        movement = nrm(movement);
        let can_sprint = player.is_sprinting;
        player.vel = movement * player_speed(player, w) * if can_sprint { 1.5 } else { 1. };
        player.facing = movement;
        player.pos = clamp_pitch(player.pos + player.vel * dt, w, h, PLAYER_R);
        if can_sprint {
            player.stamina_now = (player.stamina_now - 29. * dt).max(0.);
        } else {
            player.stamina_now = (player.stamina_now + 10. * dt).min(100.);
        }
    } else if player.slide_timer <= 0.0 {
        player.vel = Vec2::ZERO;
        player.stamina_now = (player.stamina_now + 13. * dt).min(100.);
    }

    update_ai(game, w, h, dt, selected);

    if let Some(carrier) = game.ball.carrier {
        let p = &game.players[carrier];
        let direction = if p.vel.length_squared() > 1. {
            nrm(p.vel)
        } else {
            p.facing
        };
        game.ball.pos = p.pos + nrm(direction) * (PLAYER_R + BALL_R - p.control * 0.25);
        game.ball.vel = p.vel;
    } else {
        let previous_ball_pos = game.ball.pos;
        game.ball.pos += game.ball.vel * dt;
        if game.ball.curve.abs() > 0.001 && game.ball.vel.length_squared() > 20. {
            let perp = vec2(-game.ball.vel.y, game.ball.vel.x).normalize_or_zero();
            game.ball.vel += perp * game.ball.curve * 360. * dt;
        }
        game.ball.vel *= (1. - 0.65 * dt).clamp(0., 1.);
        game.ball.curve *= (1. - 1.25 * dt).clamp(0., 1.);
        if game.ball.pos.y < 36. + BALL_R || game.ball.pos.y > h - 36. - BALL_R {
            game.ball.vel.y *= -0.72;
            game.ball.pos.y = game.ball.pos.y.clamp(36. + BALL_R, h - 36. - BALL_R);
        }
        if game.ball.is_shot && !game.ball.keeper_checked {
            let keeper_idx = if game.ball.last_side == Side::Home {
                9
            } else {
                4
            };
            let keeper_side = game.players[keeper_idx].side;
            let keeper_pos = game.players[keeper_idx].pos;
            let toward_goal = (keeper_side == Side::Home && game.ball.vel.x < -1.0)
                || (keeper_side == Side::Away && game.ball.vel.x > 1.0);
            let crossed_keeper = if keeper_side == Side::Home {
                previous_ball_pos.x >= keeper_pos.x && game.ball.pos.x <= keeper_pos.x
            } else {
                previous_ball_pos.x <= keeper_pos.x && game.ball.pos.x >= keeper_pos.x
            };
            let already_goal_side = if keeper_side == Side::Home {
                previous_ball_pos.x < keeper_pos.x
            } else {
                previous_ball_pos.x > keeper_pos.x
            };
            if toward_goal && (crossed_keeper || already_goal_side) {
                game.ball.keeper_checked = true;
                let impact_y = if crossed_keeper {
                    let dx = game.ball.pos.x - previous_ball_pos.x;
                    let t = if dx.abs() < 0.001 {
                        0.0
                    } else {
                        ((keeper_pos.x - previous_ball_pos.x) / dx).clamp(0.0, 1.0)
                    };
                    previous_ball_pos.y + (game.ball.pos.y - previous_ball_pos.y) * t
                } else {
                    game.ball.pos.y
                };
                let diving = game.players[keeper_idx].dive_timer > 0.0;
                let reach_y = 10.0
                    + game.players[keeper_idx].stats.height * 0.62
                    + game.players[keeper_idx].stats.dive * 0.56
                    + game.players[keeper_idx].stats.hands * 0.16
                    + if diving { 9.0 } else { 0.0 };
                let reach_x = 18.0
                    + game.players[keeper_idx].stats.agility * 0.52
                    + if diving { 8.0 } else { 0.0 };
                let inside_mouth = impact_y > h * 0.34 && impact_y < h * 0.66;
                let dx = (game.ball.pos.x - keeper_pos.x).abs();
                let dy = (impact_y - keeper_pos.y).abs();
                if inside_mouth
                    && dx < reach_x
                    && dy < reach_y
                    && gen_range(0.0, 1.0)
                        < (0.26
                            + game.players[keeper_idx].stats.reaction * 0.018
                            + game.players[keeper_idx].stats.hands * 0.009
                            + game.players[keeper_idx].stats.dive * 0.008
                            - game.ball.vel.length() / 5_000.0
                            + (1.0 - dy / reach_y.max(1.0)) * 0.10)
                            .clamp(0.14, 0.52)
                {
                    let speed = game.ball.vel.length();
                    game.players[keeper_idx].flash_timer = 0.30;
                    game.players[keeper_idx].hit_scale = if diving { 0.46 } else { 0.32 };
                    game.spark_burst(keeper_pos, Color::from_rgba(255, 255, 238, 255), 10);
                    game.phrase("DENIED!", Some(keeper_idx), keeper_pos, WHITE);
                    game.ball.is_shot = false;
                    game.ball.curve = 0.0;
                    game.ball.aim_target = None;
                    if gen_range(0.0, 1.0)
                        < (0.06 + game.players[keeper_idx].stats.hands * 0.018).clamp(0.08, 0.25)
                    {
                        game.set_possession(keeper_idx);
                        game.ball.vel = Vec2::ZERO;
                        game.toast("The keeper holds it!");
                    } else {
                        game.ball.vel = vec2(
                            if keeper_side == Side::Home { 1.0 } else { -1.0 },
                            (impact_y - keeper_pos.y).signum() * 0.24,
                        ) * (speed * 0.54);
                        game.toast("Saved by the keeper!");
                    }
                }
            }
        }
        // Check the entire ball path this frame. Endpoint-only overlap misses
        // tackles and first touches whenever a quick pass crosses a player.
        let mut contact: Option<(usize, f32, Vec2)> = None;
        for i in 0..10 {
            if game.players[i].keeper {
                continue;
            }
            let reach = PLAYER_R + BALL_R + 2.0 + game.players[i].control.min(5.0);
            let Some((t, point)) =
                swept_circle_contact(previous_ball_pos, game.ball.pos, game.players[i].pos, reach)
            else {
                continue;
            };
            let intended = game.ball.aim_target == Some(i);
            let replace = contact.is_none_or(|(prior, prior_t, _)| {
                t < prior_t - 0.025 || (intended && game.ball.aim_target == Some(prior))
            });
            if replace {
                contact = Some((i, t, point));
            }
        }
        if let Some((i, _, point)) = contact {
            let speed = game.ball.vel.length();
            if game.ball.is_shot && speed > 250.0 {
                // A fast shot is blocked and spills loose; a slow shot can be
                // smothered. This keeps defenders relevant without ghosting.
                let normal = nrm(point - game.players[i].pos);
                let incoming = game.ball.vel;
                let rebound = incoming - normal * (2.0 * incoming.dot(normal));
                game.ball.pos = point + normal * (BALL_R + 2.0);
                game.ball.vel = rebound * 0.48;
                game.ball.is_shot = false;
                game.ball.keeper_checked = true;
                game.ball.curve = 0.0;
                game.ball.aim_target = None;
                game.players[i].flash_timer = 0.12;
                game.spark_burst(point, Color::from_rgba(240, 250, 255, 230), 5);
            } else {
                game.ball.pos = point;
                game.set_possession(i);
                game.ball.curve = 0.0;
            }
        }

        let left_line = 32.0;
        let right_line = w - 32.0;
        let goal_half_width = h * 0.15;
        let crossed_left = previous_ball_pos.x > left_line && game.ball.pos.x <= left_line;
        let crossed_right = previous_ball_pos.x < right_line && game.ball.pos.x >= right_line;
        let goal_y = if crossed_left || crossed_right {
            let line = if crossed_left { left_line } else { right_line };
            let dx = game.ball.pos.x - previous_ball_pos.x;
            let t = if dx.abs() > 0.001 {
                ((line - previous_ball_pos.x) / dx).clamp(0.0, 1.0)
            } else {
                1.0
            };
            previous_ball_pos.y + (game.ball.pos.y - previous_ball_pos.y) * t
        } else {
            game.ball.pos.y
        };
        let in_goal_mouth = (goal_y - h * 0.5).abs() < goal_half_width - BALL_R * 0.35;
        if game.ball.carrier.is_none() && in_goal_mouth && crossed_left {
            game.ball.pos = vec2(left_line - 12.0, goal_y);
            score_goal(game, Side::Away);
            return;
        }
        if game.ball.carrier.is_none() && in_goal_mouth && crossed_right {
            game.ball.pos = vec2(right_line + 12.0, goal_y);
            score_goal(game, Side::Home);
            return;
        }

        let mouth = (game.ball.pos.y - h * 0.5).abs() < goal_half_width - BALL_R * 0.35;
        if game.ball.pos.x < left_line + BALL_R && !mouth {
            game.ball.vel.x = game.ball.vel.x.abs() * 0.72;
            game.ball.pos.x = left_line + BALL_R;
        }
        if game.ball.pos.x > right_line - BALL_R && !mouth {
            game.ball.vel.x = -game.ball.vel.x.abs() * 0.72;
            game.ball.pos.x = right_line - BALL_R;
        }
        game.ball.pos.x = game.ball.pos.x.clamp(20.0, w - 20.0);
    }
}
