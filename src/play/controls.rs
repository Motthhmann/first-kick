use crate::ai::{clamp_pitch, nrm};
use crate::dribble::{self, Move, knock_on};
use crate::duel::slide_tackle;
use crate::luck::gen_range;
use crate::passing::{
    HIGH, aerial_speed, pass_safety, pass_speed, shot_speed, through_speed, travel_time,
};
use crate::render::{formation_button, switch_button};
use crate::squad::FORMATIONS;
use crate::*;

pub(crate) fn movement_input() -> (Vec2, bool) {
    let axis = |minus, plus| is_key_down(plus) as i32 as f32 - is_key_down(minus) as i32 as f32;
    (
        vec2(axis(KeyCode::A, KeyCode::D), axis(KeyCode::W, KeyCode::S)),
        is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
    )
}

// Match time runs at 0.66 speed, so a full charge takes 0.8 real seconds.
const CHARGE_TIME: f32 = 0.53;
const TACKLE_CHARGE_TIME: f32 = 0.45;

// A teammate this close to the cursor gets the ball to their feet.
const FEET_RANGE: f32 = PLAYER_R * 2.4;

// Pointing at the goal means a shot. The space in front of it is for passes.
fn aims_at_goal(cursor: Vec2) -> bool {
    cursor.x > W - 32.0 - 55.0 && (cursor.y - H * 0.5).abs() < H * 0.15 + 30.0
}

/// With Bank Shot, pointing at a wall further up the pitch shoots off it.
pub(crate) fn aims_at_wall(p: &Player, cursor: Vec2) -> bool {
    let ahead = (cursor.x - p.pos.x) * p.side.sign() > 40.0;
    p.has(Ability::BankShot) && ahead && (cursor.y < 48.0 || cursor.y > H - 48.0)
}

// Who a pass to the cursor is for: the teammate under it, or else whoever gets
// there first. The current choice needs to be clearly beaten, so it never flickers.
fn receiver_for(game: &Game, carrier: usize, cursor: Vec2) -> Option<(usize, bool)> {
    // The keeper counts like anybody else.
    let open = |i: &usize| *i != carrier;
    let distance = |i: usize| game.players[i].pos.distance(cursor);
    // Pointing at the end of a run means the one who is making it.
    let runner = (0..4).filter(open).find(|i| {
        let run = game.runs[*i].map(|r| r.to.distance(cursor));
        run.is_some_and(|gap| gap < FEET_RANGE)
    });
    if let Some(i) = runner.filter(|i| distance(*i) >= FEET_RANGE) {
        return Some((i, true));
    }
    let near = (0..5)
        .filter(open)
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))?;
    if distance(near) < FEET_RANGE {
        return Some((near, false));
    }
    let arrival = |i: usize| {
        let current = game.receiver == Some(i);
        travel_time(&game.players[i], cursor) - if current { 0.25 } else { 0.0 }
    };
    (0..5)
        .filter(open)
        .min_by(|a, b| arrival(*a).total_cmp(&arrival(*b)))
        .map(|i| (i, true))
}

/// The kick that letting go now would make. Also drives the preview.
pub(crate) fn planned_kick(game: &Game, cursor: Vec2) -> Option<Kick> {
    let carrier = game.ball.carrier.filter(|c| *c == game.selected)?;
    kick_toward(game, carrier, cursor)
}

/// What this player would do with the ball, given where the cursor is.
pub(crate) fn kick_toward(game: &Game, carrier: usize, cursor: Vec2) -> Option<Kick> {
    let p = &game.players[carrier];
    // A double made of light plays it straight back.
    let mates = (0..5).filter(|i| *i != carrier);
    let mate = mates.map(|i| game.players[i].pos.distance(cursor));
    let closest = mate.fold(FEET_RANGE, f32::min);
    if let Some(light) = dragons::light_at(game, p.side, cursor, closest) {
        return Some(dragons::pass_to_light(game, light));
    }
    let target = receiver_for(game, carrier, cursor);
    // Right on the goal line there is nobody to pass to.
    let to_feet = target.is_some_and(|(_, through)| !through) && cursor.x < W - 70.0;
    if let Some((receiver, through)) = target
        .filter(|_| to_feet || !p.may_shoot() || !(aims_at_goal(cursor) || aims_at_wall(p, cursor)))
    {
        let r = &game.players[receiver];
        if game.lofted {
            // Lead a moving teammate by the time the ball is in the air.
            let distance = p.pos.distance(cursor);
            let time = distance / aerial_speed(p, distance);
            let to = if through {
                cursor
            } else {
                r.pos + r.vel * time
            };
            let to = clamp_pitch(to, PLAYER_R);
            return Some(Kick {
                receiver: Some(receiver),
                through,
                aerial: true,
                ..Kick::along(to, aerial_speed(p, p.pos.distance(to)))
            });
        }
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
        // With the upgrade, curl it around anyone in the way.
        let safety = |bow: f32| pass_safety(game, carrier, receiver, to, bow, speed);
        let curl = p.max_curl(false);
        let mut bow = 0.0;
        for option in [-curl, curl] {
            if safety(option) > safety(bow) + 0.1 {
                bow = option;
            }
        }
        return Some(Kick {
            bow,
            receiver: Some(receiver),
            through,
            ..Kick::along(to, speed)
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
    Some(Kick {
        bow,
        full_power: game.charge > 0.95,
        // The key that lifts a pass lifts a shot too.
        rise: if game.lofted { HIGH } else { 0.0 },
        ..Kick::shot(cursor, shot_speed(p, game.charge))
    })
}

/// Pass to the chosen teammate, or shoot toward the cursor.
pub(crate) fn release_aim(game: &mut Game, cursor: Vec2) {
    let (Some(kick), Some(carrier)) = (planned_kick(game, cursor), game.ball.carrier) else {
        return;
    };
    let pos = game.players[carrier].pos;
    let (receiver, through, shot) = (kick.receiver, kick.through, kick.shot);
    game.receiver = None;
    // Control moves to the receiver with the ball.
    if let Some(receiver) = receiver.filter(|r| game.playable(*r)) {
        game.selected = receiver;
    }
    let short = pos.distance(kick.to) < 340.0 && !kick.aerial;
    game.strike(carrier, kick);
    // Whoever let it go does not stand and watch: they offer the return.
    if let Some(receiver) = receiver.filter(|_| short) {
        crate::mind::give_and_go(game, carrier, receiver);
    }
    if receiver.is_some() || !shot {
        let words = if receiver.is_none() {
            ["AND BACK!", "OFF THE LIGHT!", "1-2!"]
        } else if through {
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
    (0..5)
        .filter(|i| game.playable(*i) && distance(*i) < PLAYER_R * 2.0)
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
}

/// Who E would change to: the player nearest to the ball, or to the cursor. It is
/// always somebody else, so pressing it does something even for the closest one.
pub(crate) fn next_player(game: &Game, cursor: Vec2) -> Option<usize> {
    let ball = &game.ball;
    if ball.carrier == Some(game.selected) {
        return None;
    }
    let ours = |i: usize| game.playable(i) && i != game.selected;
    let target = match game.quick_switch_mode {
        QuickSwitchMode::Cursor => cursor,
        QuickSwitchMode::Ball => {
            // A teammate with the ball, or about to get it, is as close as it gets.
            if let Some(holder) = ball.carrier.or(ball.aim_target).filter(|i| ours(*i)) {
                return Some(holder);
            }
            ball.pos
        }
    };
    let distance = |i: usize| game.players[i].pos.distance(target);
    (0..5)
        .filter(|i| ours(*i) && game.players[*i].stun_timer <= 0.0)
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
}

fn switch_player(game: &mut Game, cursor: Vec2) {
    if let Some(i) = next_player(game, cursor) {
        game.selected = i;
        game.call = None;
        game.tackle_charge = None;
        game.cue(Cue::Switch);
    }
}

pub(crate) fn handle_inputs(game: &mut Game, dt: f32) {
    if game.paused || game.phase != Phase::Playing {
        return;
    }
    let count = FORMATIONS.len();
    for (key, step) in [(KeyCode::X, 1), (KeyCode::Z, count - 1)] {
        if is_key_pressed(key) {
            game.formations[0] = (game.formations[0] + step) % count;
            game.toast(&format!(
                "{} formation",
                FORMATIONS[game.formations[0]].name
            ));
        }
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
    // Everybody waits for the countdown, but the teams need no introduction twice.
    if let Some(count) = game.countdown.as_mut().filter(|c| c.left > 0.0) {
        if is_key_pressed(KeyCode::Space) {
            count.left = count.left.min(count.beat * 3.0);
        }
        return;
    }
    if is_key_pressed(KeyCode::E) {
        switch_player(game, cursor);
    }
    if is_key_pressed(KeyCode::Q) || is_mouse_button_pressed(MouseButton::Middle) {
        send_runner(game, cursor);
    }
    if is_key_pressed(KeyCode::F) {
        press_the_key(game);
    }

    game.lofted = is_key_down(KeyCode::Space);
    if game.mouse_busy {
        game.mouse_busy = is_mouse_button_down(MouseButton::Left);
        return;
    }
    let mine = game.ball.carrier == Some(game.selected);
    if !mine {
        game.aim = false;
        game.receiver = None;
    }
    // Holding the button under a high ball means heading it.
    let up = game.ball.flying().is_some() && is_mouse_button_down(MouseButton::Left);
    game.heading = up.then_some(cursor);
    if is_mouse_button_pressed(MouseButton::Left) {
        if formation_button().contains(cursor) {
            game.formations[0] = (game.formations[0] + 1) % count;
        } else if switch_button().contains(cursor) {
            game.quick_switch_mode = match game.quick_switch_mode {
                QuickSwitchMode::Ball => QuickSwitchMode::Cursor,
                QuickSwitchMode::Cursor => QuickSwitchMode::Ball,
            };
        } else if mine {
            start_aiming(game, cursor);
        } else if let Some(i) = teammate_at(game, cursor).filter(|i| *i != game.selected) {
            game.selected = i;
            game.call = None;
        } else if teammate_has_ball(game) {
            call_for_pass(game, cursor);
        }
    } else if mine && !game.aim && is_mouse_button_down(MouseButton::Left) && game.hold_time < 0.1 {
        // Already holding the button as the ball arrives: a first-time kick.
        start_aiming(game, cursor);
    }
    if game.aim && is_mouse_button_down(MouseButton::Left) {
        // A robot leg takes longer to wind up.
        let heavy = if game.players[game.selected].has(Ability::RoboLeg) {
            1.35
        } else {
            1.0
        };
        let quick = if game.players[game.selected].has(Ability::ToePoke) {
            0.5
        } else {
            1.0
        };
        game.charge = (game.charge + dt / (CHARGE_TIME * heavy * quick)).min(1.0);
        game.receiver = planned_kick(game, cursor).and_then(|k| k.receiver);
        // Swinging a long way round is choosing a new target, not curling.
        let from = game.players[game.selected].pos;
        let swing = nrm(cursor - from).angle_between(nrm(game.aim_anchor - from));
        if swing.abs() > 1.05 {
            game.aim_anchor = cursor;
        }
    } else if game.aim {
        game.aim = false;
        // Letting go on the player with the ball cancels the kick.
        if game.players[game.selected].pos.distance(cursor) > PLAYER_R * 1.3 {
            release_aim(game, cursor);
        }
    }

    let i = game.selected;
    let defending = !mine && !teammate_has_ball(game);
    if !defending {
        game.tackle_charge = None;
    }
    if is_mouse_button_pressed(MouseButton::Right) {
        if mine {
            skill_move(game, i, nrm(cursor - game.players[i].pos));
        } else if defending {
            game.tackle_charge = Some(0.0);
        } else {
            game.players[i].move_target = Some(clamp_pitch(cursor, PLAYER_R));
        }
    }
    if let Some(charge) = game.tackle_charge {
        if is_mouse_button_down(MouseButton::Right) {
            game.tackle_charge = Some((charge + dt / TACKLE_CHARGE_TIME).min(1.0));
        } else {
            game.tackle_charge = None;
            slide_tackle(game, charge, cursor);
        }
    }
}

/// Uses the ability of whoever is selected, or says why not.
pub(crate) fn press_the_key(game: &mut Game) {
    let i = game.selected;
    // Whoever runs goes that way. Otherwise, and for what is put somewhere, the mouse says
    // where.
    let p = &mut game.players[i];
    if p.vel.length() <= 40.0 || p.power.is_some_and(powers::Power::is_aimed) {
        let way = cursor_on_pitch() - p.pos;
        p.facing = way.try_normalize().unwrap_or(p.facing);
    }
    if powers::activate(game, i) {
        return;
    }
    let p = &game.players[i];
    let text = match p.power {
        None => format!("{} has no active ability", p.name),
        Some(power) if p.power_wait > 0.0 => {
            let (name, left) = (powers::title(power), p.power_wait.ceil());
            format!("{name} is ready in {left:.0}")
        }
        Some(_) if p.stun_timer > 0.0 || p.iced > 0.0 => "Not while they are down".to_owned(),
        Some(powers::Power::Launch) => "Only with the ball".to_owned(),
        Some(_) => "Nobody close enough".to_owned(),
    };
    game.toast(&text);
    game.cue(Cue::Deny);
}

// How long a teammate keeps going for a spot they were sent to.
const RUN_LIFE: f32 = 6.0;

/// Sends the teammate who gets there first to a spot, before anybody passes. Another
/// ping sends the next one, and a ping on a spot already taken calls that run off.
pub(crate) fn send_runner(game: &mut Game, cursor: Vec2) {
    let holder = game.ball.carrier.map(|c| game.players[c].side);
    if holder.unwrap_or(game.ball.last_side) == Side::Away {
        game.toast("Win the ball before you send anyone forward");
        game.cue(Cue::Deny);
        return;
    }
    let to = clamp_pitch(cursor, PLAYER_R);
    let same = |run: &Option<Run>| run.is_some_and(|r| r.to.distance(to) < FEET_RANGE);
    if let Some(run) = game.runs[..4].iter_mut().find(|r| same(r)) {
        *run = None;
        game.cue(Cue::Back);
        return;
    }
    let free = |i: &usize| {
        *i != game.selected
            && game.ball.carrier != Some(*i)
            && game.ball.aim_target != Some(*i)
            && game.players[*i].stun_timer <= 0.0
    };
    // Whoever has not been sent anywhere yet goes first.
    let cost = |i: usize| {
        let sent = game.runs[i].is_some_and(|r| r.kind == RunKind::Sent);
        let busy = if sent { 100.0 } else { 0.0 };
        travel_time(&game.players[i], to) + busy
    };
    let Some(i) = (0..4)
        .filter(free)
        .min_by(|a, b| cost(*a).total_cmp(&cost(*b)))
    else {
        game.cue(Cue::Deny);
        return;
    };
    game.runs[i] = Some(Run {
        to,
        life: RUN_LIFE,
        waited: 0.0,
        kind: RunKind::Sent,
    });
    let words = ["ON MY WAY!", "GOING!", "PLAY ME IN!", "I SEE IT!"];
    let pos = game.players[i].pos;
    game.phrase(words[gen_range(0, words.len())], Some(i), pos, WHITE);
    game.cue(Cue::Ping);
}

fn start_aiming(game: &mut Game, cursor: Vec2) {
    game.aim = true;
    game.charge = 0.0;
    game.receiver = None;
    game.aim_anchor = cursor;
}

/// A teammate has the ball, or a pass is on its way to one.
pub(crate) fn teammate_has_ball(game: &Game) -> bool {
    let holder = game.ball.carrier.or(game.ball.aim_target);
    holder.is_some_and(|c| c != game.selected && game.players[c].side == Side::Home)
}

fn call_for_pass(game: &mut Game, cursor: Vec2) {
    let point = clamp_pitch(cursor, PLAYER_R);
    let me = &mut game.players[game.selected];
    // With a movement key held they get it on the run instead.
    let steering = movement_input().0 != Vec2::ZERO;
    me.move_target = (!steering).then_some(point);
    let pos = me.pos;
    game.call = Some(Call {
        point,
        life: CALL_LIFE,
    });
    game.phrase("PASS IT!", Some(game.selected), pos, WHITE);
}

fn skill_move(game: &mut Game, i: usize, direction: Vec2) {
    let pos = game.players[i].pos;
    if game.players[i].is_sprinting {
        if knock_on(game, i, direction) {
            game.phrase("CATCH ME!", Some(i), pos, WHITE);
        } else {
            game.toast("Not ready to knock it on yet");
            game.cue(Cue::Deny);
        }
        return;
    }
    if !dribble::start(game, i, direction) {
        game.toast(if game.players[i].dribble_cooldown > 0.0 {
            "Skill move is recharging"
        } else {
            "Too tired for a skill move, slow down to recover"
        });
        game.cue(Cue::Deny);
        return;
    }
    let player = &mut game.players[i];
    if player.dribble_chain_timer > 0.0 {
        player.dribble_chain = player.dribble_chain.saturating_add(1);
    } else {
        player.dribble_chain = 1;
    }
    player.dribble_chain_timer = 6.5;
    if player.dribble_chain >= 3 {
        player.dribble_chain = 0;
        player.dribble_chain_timer = 0.0;
        let gold = Color::from_rgba(255, 227, 130, 255);
        game.specialty_phrase("ANKARA MESSI!", Some(i), pos, gold);
        game.spark_burst(pos, Color::from_rgba(255, 220, 95, 255), 18);
        return;
    }
    let words = match player.dribble_move {
        Move::Burst => "ZIP!",
        Move::Roulette => "ROULETTE!",
        Move::Zigzag => "IN AND OUT!",
    };
    game.phrase(words, Some(i), pos, WHITE);
}
