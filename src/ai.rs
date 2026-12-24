use super::*;
use macroquad::rand::gen_range;

pub(super) fn clamp_pitch(pos: Vec2, w: f32, h: f32, r: f32) -> Vec2 {
    vec2(
        pos.x.clamp(32. + r, w - 32. - r),
        pos.y.clamp(34. + r, h - 34. - r),
    )
}
pub(super) fn nrm(v: Vec2) -> Vec2 {
    if v.length_squared() > 0.001 {
        v.normalize()
    } else {
        vec2(1., 0.)
    }
}
pub(super) fn player_speed(p: &Player, w: f32) -> f32 {
    (106. + p.stats.speed * 14.) * (w / 1280.).clamp(0.72, 1.25)
}
pub(super) fn goal_x(side: Side, w: f32) -> f32 {
    if side == Side::Home { w - 32. } else { 32. }
}

fn field_target(
    index: usize,
    role: PlayerRole,
    ball: Vec2,
    w: f32,
    h: f32,
    formation: usize,
) -> Vec2 {
    let shapes = [
        [
            vec2(0.30, 0.50),
            vec2(0.41, 0.32),
            vec2(0.40, 0.68),
            vec2(0.23, 0.50),
        ],
        [
            vec2(0.28, 0.50),
            vec2(0.36, 0.22),
            vec2(0.36, 0.78),
            vec2(0.20, 0.50),
        ],
        [
            vec2(0.35, 0.50),
            vec2(0.49, 0.29),
            vec2(0.49, 0.71),
            vec2(0.23, 0.50),
        ],
    ];
    let base = shapes[formation % shapes.len()];
    let side = if index < 5 { Side::Home } else { Side::Away };
    let local = if index < 5 { index } else { index - 5 };
    let sign = if side == Side::Home { 1. } else { -1. };
    let shift = ((ball.x / w - 0.5) * sign * 0.15).clamp(-0.12, 0.12);
    let support = match role {
        PlayerRole::Striker => 0.055,
        PlayerRole::Playmaker => 0.015,
        PlayerRole::Winger => 0.035,
        PlayerRole::Anchor => -0.035,
        PlayerRole::Keeper => 0.0,
    };
    let x = if side == Side::Home {
        base[local].x + shift + support
    } else {
        1. - base[local].x - shift - support
    };
    let y = (base[local].y + ((ball.y / h - 0.5) * 0.25).clamp(-0.12, 0.12)).clamp(0.14, 0.86);
    vec2(w * x, h * y)
}

fn move_toward(p: &mut Player, target: Vec2, speed: f32, dt: f32) {
    let delta = target - p.pos;
    if delta.length() > 3. {
        p.vel = nrm(delta) * speed;
        p.facing = nrm(delta);
        p.pos += p.vel * dt;
    } else {
        p.vel = Vec2::ZERO;
    }
}

fn update_keeper(game: &mut Game, idx: usize, w: f32, h: f32, dt: f32) {
    let side = game.players[idx].side;
    // Match the rectangle drawn by render::draw_pitch and keep the whole keeper
    // body inside it. The old percentage-only clamp let keepers cross its edge.
    let left = 32.0;
    let box_width = (w - 64.0) * 0.14;
    let box_height = h * 0.43;
    let (legal_min_x, legal_max_x) = if side == Side::Home {
        (left + PLAYER_R, left + box_width - PLAYER_R)
    } else {
        (w - left - box_width + PLAYER_R, w - left - PLAYER_R)
    };
    let home_x = if side == Side::Home {
        legal_min_x + box_width * 0.30
    } else {
        legal_max_x - box_width * 0.30
    };
    let tracked_x = game.ball.pos.x.clamp(legal_min_x, legal_max_x);
    // Patrol laterally with the attack, but recover toward the goal line for a shot.
    let x = if game.ball.is_shot {
        home_x
    } else {
        home_x + (tracked_x - home_x) * 0.62
    }
    .clamp(legal_min_x, legal_max_x);
    let mut target_y = game.ball.pos.y;
    let toward_keeper = (side == Side::Home && game.ball.vel.x < -35.0)
        || (side == Side::Away && game.ball.vel.x > 35.0);
    if game.ball.is_shot && toward_keeper {
        let time_to_goal = ((home_x - game.ball.pos.x) / game.ball.vel.x).clamp(0.0, 0.70);
        let predicted_y = game.ball.pos.y + game.ball.vel.y * time_to_goal;
        target_y = predicted_y;
        let keeper = &mut game.players[idx];
        if time_to_goal < 0.52
            && keeper.dive_cooldown <= 0.0
            && (predicted_y - keeper.pos.y).abs() > 17.0
        {
            keeper.dive_dir = nrm(vec2(
                if side == Side::Home { -0.65 } else { 0.65 },
                predicted_y - keeper.pos.y,
            ));
            keeper.dive_timer = 0.30;
            keeper.dive_cooldown = 0.52;
        }
    }
    let legal_min_y = h * 0.5 - box_height * 0.5 + PLAYER_R;
    let legal_max_y = h * 0.5 + box_height * 0.5 - PLAYER_R;
    let target_y = target_y.clamp(legal_min_y, legal_max_y);
    let k = &mut game.players[idx];
    k.pos.x += (x - k.pos.x).clamp(-110.0 * dt, 110.0 * dt);
    let step = (60. + k.stats.agility * 9.5 + if k.dive_timer > 0.0 { 30.0 } else { 0. }) * dt;
    k.pos.y += (target_y - k.pos.y).clamp(-step, step);
    k.pos.x = k.pos.x.clamp(legal_min_x, legal_max_x);
    k.pos.y = k.pos.y.clamp(legal_min_y, legal_max_y);
    k.facing = if side == Side::Home {
        vec2(1., 0.)
    } else {
        vec2(-1., 0.)
    };
}

fn lane_clearance(players: &[Player], from: usize, to: usize) -> f32 {
    lane_clearance_to_pos(
        players,
        players[from].side,
        players[from].pos,
        players[to].pos,
    )
}

fn lane_clearance_to_pos(players: &[Player], side: Side, a: Vec2, b: Vec2) -> f32 {
    let segment = b - a;
    let length_sq = segment.length_squared().max(1.0);
    players
        .iter()
        .filter(|p| p.side != side && !p.keeper)
        .map(|p| {
            let t = ((p.pos - a).dot(segment) / length_sq).clamp(0.0, 1.0);
            p.pos.distance(a + segment * t)
        })
        .fold(300.0_f32, f32::min)
}

fn is_cross_option(game: &Game, from: usize, to: usize, w: f32, h: f32) -> bool {
    let side = game.players[from].side;
    let sign = if side == Side::Home { 1.0 } else { -1.0 };
    let passer = game.players[from].pos;
    let receiver = game.players[to].pos;
    let forward_progress = (receiver.x - passer.x) * sign;
    let in_attack_half = (passer.x - w * 0.5) * sign > -w * 0.08;
    let wide = (passer.y - h * 0.5).abs() > h * 0.22;
    let central_target = (receiver.y - h * 0.5).abs() < h * 0.25;
    wide && in_attack_half && central_target && forward_progress > 45.0
}

fn best_ai_pass(game: &Game, from: usize) -> Option<(usize, f32)> {
    let side = game.players[from].side;
    let forward_sign = if side == Side::Home { 1.0 } else { -1.0 };
    let mut best = None;
    for (i, receiver) in game.players.iter().enumerate() {
        if i == from || receiver.side != side || receiver.keeper {
            continue;
        }
        let delta = receiver.pos - game.players[from].pos;
        let distance = delta.length();
        if !(70.0..=510.0).contains(&distance) {
            continue;
        }
        let progress = delta.x * forward_sign;
        let nearest_defender = game
            .players
            .iter()
            .enumerate()
            .filter(|(_, p)| p.side != side && !p.keeper)
            .map(|(_, p)| p.pos.distance(receiver.pos))
            .fold(300.0_f32, f32::min);
        let flight = distance / (300.0 + game.players[from].stats.pass * 18.0).max(1.0);
        let lead = receiver.pos + receiver.vel * flight.clamp(0.0, 0.34) * 0.58;
        let openness = game
            .players
            .iter()
            .filter(|p| p.side != side && !p.keeper)
            .map(|p| p.pos.distance(lead))
            .fold(300.0_f32, f32::min);
        let lane = lane_clearance(&game.players, from, i);
        let pressure = game
            .players
            .iter()
            .enumerate()
            .filter(|(_, p)| p.side != side && !p.keeper)
            .map(|(_, p)| p.pos.distance(game.players[from].pos))
            .fold(500.0_f32, f32::min);
        let passer = &game.players[from];
        let vision = passer.stats.vision + passer.stats.iq * 0.65;
        let forward_run = receiver.vel.x * forward_sign > 16.0;
        let diagonal_switch =
            (receiver.pos.y - passer.pos.y).abs() > screen_height() * 0.28 && progress > -35.0;
        let wide_cross = is_cross_option(game, from, i, screen_width(), screen_height());
        let score = progress * 0.14
            + openness.min(210.0) * 0.24
            + lane.min(110.0) * 0.62
            + if forward_run {
                18.0 + receiver.stats.speed * 1.2
            } else {
                0.0
            }
            + if diagonal_switch && pressure < 175.0 {
                20.0 + vision * 0.45
            } else {
                0.0
            }
            + if wide_cross {
                70.0 + receiver.stats.shot * 1.1 + receiver.stats.vision * 0.6
            } else {
                0.0
            }
            + if pressure < 105.0 { 7.0 } else { 0.0 }
            + vision * 0.55
            - distance * 0.105
            - if lane < 26.0 {
                40.0
            } else if lane < 42.0 {
                16.0
            } else {
                0.0
            }
            - if nearest_defender < 34.0 { 12.0 } else { 0.0 };
        if best.is_none_or(|(_, prior)| score > prior) {
            best = Some((i, score));
        }
    }
    best
}

// Pick a support point from live space instead of marching every teammate to
// a fixed slot. Role and formation are preferences; an open lane can override them.
fn support_run_target(game: &Game, i: usize, carrier: usize, w: f32, h: f32, base: Vec2) -> Vec2 {
    let player = &game.players[i];
    let side = player.side;
    let sign = if side == Side::Home { 1.0 } else { -1.0 };
    let ball = game.players[carrier].pos;
    let center_y = h * 0.5;
    let player_lane = if player.pos.y < center_y {
        h * 0.18
    } else {
        h * 0.82
    };
    let (lead, ideal_gap, lane_y) = match player.role {
        PlayerRole::Striker => (205.0, 190.0, ball.y * 0.35 + base.y * 0.65),
        PlayerRole::Playmaker => (-20.0, 145.0, ball.y * 0.46 + base.y * 0.54),
        PlayerRole::Winger => (128.0, 205.0, player_lane),
        PlayerRole::Anchor => (-112.0, 158.0, center_y * 0.58 + base.y * 0.42),
        PlayerRole::Keeper => (0.0, 0.0, center_y),
    };
    let mut anchor = vec2(
        (ball.x + sign * lead).clamp(w * 0.10, w * 0.90),
        lane_y.clamp(h * 0.14, h * 0.86),
    );
    let wide_ball = (ball.y - center_y).abs() > h * 0.22;
    let ball_flank = (ball.y - center_y).signum();
    let advanced = (ball.x - w * 0.5) * sign > -w * 0.08;
    let goal = goal_x(side, w);
    if advanced && wide_ball {
        match player.role {
            PlayerRole::Striker => {
                anchor = vec2(
                    goal - sign * (w * 0.105).max(82.0),
                    center_y + ball_flank * h * 0.075,
                );
            }
            PlayerRole::Winger if (player.pos.y - center_y).signum() != ball_flank => {
                // The far-side winger attacks the far post while the ball-side
                // winger stretches the defense with an overlap.
                anchor = vec2(
                    goal - sign * (w * 0.12).max(90.0),
                    center_y - ball_flank * h * 0.10,
                );
            }
            _ => {}
        }
    }
    let mut best = anchor;
    let mut best_score = f32::MIN;
    for dx in [-72.0, 0.0, 82.0, 172.0, 252.0] {
        for dy in [-92.0, -48.0, 0.0, 48.0, 92.0] {
            let candidate = clamp_pitch(anchor + vec2(sign * dx, dy), w, h, PLAYER_R);
            let opponent_space = game
                .players
                .iter()
                .filter(|p| p.side != side && !p.keeper)
                .map(|p| p.pos.distance(candidate))
                .fold(280.0_f32, f32::min);
            let teammate_space = game
                .players
                .iter()
                .enumerate()
                .filter(|(j, p)| *j != i && p.side == side && !p.keeper)
                .map(|(_, p)| p.pos.distance(candidate))
                .fold(260.0_f32, f32::min);
            let progress = (candidate.x - ball.x) * sign;
            let distance_from_ball = candidate.distance(ball);
            let lane_open = lane_clearance_to_pos(&game.players, side, ball, candidate);
            let role_distance_cost = (distance_from_ball - ideal_gap).abs();
            let lane_cost = (candidate.y - lane_y).abs();
            let score = opponent_space.min(210.0) * (0.42 + player.stats.vision * 0.006)
                + teammate_space.min(185.0) * 0.22
                + lane_open.min(100.0) * (0.30 + player.stats.iq * 0.008)
                + progress
                    * if matches!(player.role, PlayerRole::Striker | PlayerRole::Winger) {
                        0.16
                    } else {
                        0.045
                    }
                - role_distance_cost * 0.23
                - lane_cost
                    * if player.role == PlayerRole::Winger && !(advanced && wide_ball) {
                        0.08
                    } else {
                        0.19
                    }
                + progress
                    * if matches!(player.role, PlayerRole::Striker | PlayerRole::Winger) {
                        0.17
                    } else {
                        0.0
                    };
            if score > best_score {
                best_score = score;
                best = candidate;
            }
        }
    }
    // Keep the tactical shape recognizable while letting the role bend toward space.
    base.lerp(best, if advanced { 0.84 } else { 0.78 })
}

fn nearest_opponent_to(game: &Game, side: Side, point: Vec2) -> f32 {
    game.players
        .iter()
        .filter(|p| p.side != side && !p.keeper)
        .map(|p| p.pos.distance(point))
        .fold(500.0_f32, f32::min)
}

fn ai_kick(game: &mut Game, i: usize, direction: Vec2, shot: bool, target: Option<usize>, w: f32) {
    let p = &game.players[i];
    let side = p.side;
    let from = p.pos;
    let speed = if p.keeper && !shot {
        215.0 + p.stats.pass * 11.0 + p.pass_speed * 45.0
    } else if shot {
        470.0 + p.stats.shot * 24.0
    } else {
        275.0 + p.stats.pass * 22.0 + p.pass_speed * 120.0
    };
    let curve = if shot { p.shot_curve } else { p.pass_curve };
    let lead_target = target.map(|receiver| {
        let receiver_pos = game.players[receiver].pos;
        let flight_time = from.distance(receiver_pos) / speed.max(1.0);
        receiver_pos + game.players[receiver].vel * flight_time.clamp(0.08, 0.48) * 0.72
    });
    let kick_direction = lead_target
        .map(|point| nrm(point - from))
        .unwrap_or(direction);
    game.ball.pos = from + kick_direction * (PLAYER_R + BALL_R + 2.0);
    game.ball.vel = kick_direction * speed * (w / 1280.0).clamp(0.75, 1.2);
    game.ball.carrier = None;
    game.ball.last_side = side;
    game.ball.is_shot = shot;
    game.ball.keeper_checked = false;
    game.ball.curve = curve;
    game.ball.aim_target = target;
}

fn begin_slide(game: &mut Game, i: usize, target: Vec2) {
    if game.players[i].slide_cooldown > 0.0 || game.players[i].slide_timer > 0.0 {
        return;
    }
    let player = &mut game.players[i];
    player.slide_dir = nrm(target - player.pos);
    player.slide_timer = 0.30;
    player.slide_cooldown = 1.65;
}

pub(super) fn slide_tackle(game: &mut Game) {
    let i = game.selected;
    let target = game
        .ball
        .carrier
        .map(|c| game.players[c].pos)
        .unwrap_or(game.ball.pos);
    if game
        .ball
        .carrier
        .is_some_and(|c| game.players[c].side == Side::Home)
    {
        game.toast("No need to slide with the ball. Right-click to dribble.");
        return;
    }
    if game.players[i].slide_cooldown > 0.0 {
        return;
    }
    begin_slide(game, i, target);
}

fn resolve_slides(game: &mut Game, dt: f32) {
    for i in 0..10 {
        game.players[i].slide_cooldown = (game.players[i].slide_cooldown - dt).max(0.0);
        if game.players[i].slide_timer <= 0.0 {
            continue;
        }
        game.players[i].slide_timer = (game.players[i].slide_timer - dt).max(0.0);
        let dir = game.players[i].slide_dir;
        game.players[i].facing = dir;
        game.players[i].vel = dir * 390.0;
        let slide_velocity = game.players[i].vel;
        game.players[i].pos += slide_velocity * dt;
        if gen_range(0.0, 1.0) < dt * 32.0 {
            game.particles.push(Particle {
                pos: game.players[i].pos,
                vel: vec2(gen_range(-28.0, 28.0), gen_range(-32.0, 8.0)),
                life: 0.42,
                duration: 0.42,
                color: Color::from_rgba(224, 207, 150, 190),
                radius: gen_range(2.0, 5.0),
            });
        }
        let carrier = game
            .ball
            .carrier
            .filter(|c| game.players[*c].side != game.players[i].side && !game.players[*c].keeper);
        if let Some(c) = carrier {
            let reach = PLAYER_R * 2.35 + game.players[i].stats.tackle * 0.9;
            if game.players[i].pos.distance(game.players[c].pos) < reach {
                if game.grace_carrier == Some(c) && game.possession_grace > 0.0 {
                    game.players[i].slide_timer = 0.0;
                    game.phrase(
                        "SAFE TOUCH!",
                        Some(c),
                        game.players[c].pos,
                        Color::from_rgba(183, 238, 255, 255),
                    );
                    break;
                }
                let skill = game.players[i].stats.tackle + game.players[i].stats.physique * 0.35;
                let resistance =
                    game.players[c].stats.dribble + game.players[c].stats.physique * 0.3;
                let chance = (0.47 + (skill - resistance) * 0.03).clamp(0.25, 0.74);
                let victim_pos = game.players[c].pos;
                let tackler_side = game.players[i].side;
                if gen_range(0.0, 1.0) < chance {
                    game.set_possession(i);
                    game.ball.is_shot = false;
                    game.ball.vel = Vec2::ZERO;
                    game.ball.last_side = tackler_side;
                    game.players[c].flash_timer = 0.25;
                    game.players[c].hit_scale = 0.34;
                    game.spark_burst(victim_pos, Color::from_rgba(255, 245, 170, 255), 10);
                    let words = ["YEOWCH!", "NICKED!", "SIT DOWN!", "CLEAN!", "BALL'S OURS!"];
                    let word = words[gen_range(0, words.len())];
                    if gen_range(0, 100) < 4 {
                        game.rare_phrase(
                            "SENT HIM TO THE SHOPS!",
                            Some(i),
                            game.players[i].pos,
                            Color::from_rgba(194, 235, 255, 255),
                        );
                    } else {
                        game.phrase(word, Some(i), game.players[i].pos, WHITE);
                    }
                    game.players[i].slide_timer = 0.0;
                    break;
                } else {
                    game.players[c].vel += dir * 95.0;
                    game.players[i].slide_timer = 0.0;
                    game.phrase(
                        "OOF, CLOSE!",
                        Some(i),
                        game.players[i].pos,
                        Color::from_rgba(255, 226, 154, 255),
                    );
                    break;
                }
            }
        } else if game.ball.carrier.is_none() && game.players[i].pos.distance(game.ball.pos) < 25.0
        {
            game.set_possession(i);
            game.ball.vel = Vec2::ZERO;
            game.ball.is_shot = false;
            game.ball.last_side = game.players[i].side;
            game.players[i].slide_timer = 0.0;
            game.phrase("MINE!", Some(i), game.players[i].pos, WHITE);
            break;
        }
    }
}

pub(super) fn update_ai(game: &mut Game, w: f32, h: f32, dt: f32, selected: usize) {
    let carrier = game.ball.carrier;
    for p in &mut game.players {
        p.decision_timer = (p.decision_timer - dt).max(0.0);
        p.dribble_timer = (p.dribble_timer - dt).max(0.0);
        p.sprint_burst_timer = (p.sprint_burst_timer - dt).max(0.0);
        p.sprint_cooldown = (p.sprint_cooldown - dt).max(0.0);
        p.is_sprinting = false;
    }
    let loose_target = clamp_pitch(game.ball.pos + game.ball.vel * 0.30, w, h, PLAYER_R);

    for i in 0..10 {
        if game.players[i].keeper
            || (game.players[i].side == Side::Home && i == selected)
            || game.players[i].slide_timer > 0.0
        {
            continue;
        }
        let side = game.players[i].side;
        let role = game.players[i].role;
        let own_goal = vec2(goal_x(side.other(), w), h * 0.5);
        let base = field_target(i, role, game.ball.pos, w, h, game.formation);
        let target = if let Some(c) = carrier {
            let owner_side = game.players[c].side;
            if owner_side == side {
                if c == i {
                    let goal = vec2(goal_x(side, w), h * 0.5);
                    let pressure = game
                        .players
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| e.side != side && !e.keeper)
                        .map(|(_, e)| e.pos.distance(game.players[i].pos))
                        .fold(500.0_f32, f32::min);
                    if game.players[i].decision_timer <= 0.0 {
                        game.players[i].decision_timer = gen_range(0.28, 0.43);
                        let goal_distance = game.players[i].pos.distance(goal);
                        let pass = best_ai_pass(game, i);
                        let keeper_idx = if side == Side::Home { 9 } else { 4 };
                        let keeper_y = game.players[keeper_idx].pos.y;
                        let shot_y = if keeper_y < h * 0.5 {
                            h * 0.59
                        } else {
                            h * 0.41
                        } + gen_range(-h * 0.018, h * 0.018);
                        let shot_lane = lane_clearance_to_pos(
                            &game.players,
                            side,
                            game.players[i].pos,
                            vec2(goal.x, shot_y),
                        );
                        if goal_distance < w * 0.29
                            && (shot_lane > 22.0 || goal_distance < w * 0.19)
                            && (pressure > 66.0 || goal_distance < w * 0.20)
                        {
                            let pos = game.players[i].pos;
                            ai_kick(game, i, nrm(vec2(goal.x, shot_y) - pos), true, None, w);
                            let phrases = ["HAVE A GO!", "TOP BINS!", "LET IT FLY!", "WHY NOT?!"];
                            game.phrase(
                                phrases[gen_range(0, phrases.len())],
                                Some(i),
                                pos,
                                Color::from_rgba(255, 237, 166, 255),
                            );
                            continue;
                        }
                        if let Some((receiver, value)) = pass {
                            let lane = lane_clearance(&game.players, i, receiver);
                            let forward_run = (game.players[receiver].pos.x
                                - game.players[i].pos.x)
                                * if side == Side::Home { 1.0 } else { -1.0 }
                                > 28.0;
                            let should_pass = value > 54.0
                                && lane > 23.0
                                && (pressure > 66.0
                                    || value > 69.0
                                    || (forward_run && lane > 38.0));
                            if should_pass {
                                let receiver_pos = game.players[receiver].pos;
                                let pos = game.players[i].pos;
                                let crossing = is_cross_option(game, i, receiver, w, h);
                                ai_kick(game, i, nrm(receiver_pos - pos), false, Some(receiver), w);
                                if crossing {
                                    let phrases = ["BACK POST!", "ACROSS THE FACE!", "IN IT GOES!"];
                                    game.phrase(
                                        phrases[gen_range(0, phrases.len())],
                                        Some(i),
                                        pos,
                                        Color::from_rgba(255, 239, 170, 255),
                                    );
                                } else {
                                    let phrases =
                                        ["HERE YOU GO!", "1-2!", "ON THE RUN!", "THREADING IT!"];
                                    game.phrase(
                                        phrases[gen_range(0, phrases.len())],
                                        Some(i),
                                        pos,
                                        WHITE,
                                    );
                                }
                                continue;
                            }
                        }
                    }
                    let forward = if side == Side::Home { 1.0 } else { -1.0 };
                    let mut best_target = game.players[i].pos + vec2(forward * 165.0, 0.0);
                    let mut best_space = -1.0;
                    let carrier_pos = game.players[i].pos;
                    for offset in [-0.58_f32, -0.28, 0.0, 0.28, 0.58] {
                        let dir = nrm(vec2(forward, offset));
                        let point = clamp_pitch(carrier_pos + dir * 175.0, w, h, PLAYER_R);
                        let space = game
                            .players
                            .iter()
                            .enumerate()
                            .filter(|(_, e)| e.side != side && !e.keeper)
                            .map(|(_, e)| e.pos.distance(point))
                            .fold(300.0_f32, f32::min);
                        let forward_gain = (point.x - carrier_pos.x) * forward;
                        let run_score = space.min(220.0) + forward_gain * 0.42;
                        if run_score > best_space {
                            best_space = run_score;
                            best_target = point;
                        }
                    }
                    best_target
                } else {
                    let target = support_run_target(game, i, c, w, h, base);
                    let space = nearest_opponent_to(game, side, target);
                    if space > 145.0
                        && game.players[i].talk_cooldown <= 0.0
                        && gen_range(0.0, 1.0) < dt * 0.16
                    {
                        game.players[i].talk_cooldown = 4.5;
                        let words = [
                            "I'M OPEN!",
                            "OVER HERE!",
                            "GIMME THAT!",
                            "ON THE RUN!",
                            "IN BEHIND!",
                        ];
                        game.phrase(
                            words[gen_range(0, words.len())],
                            Some(i),
                            game.players[i].pos,
                            WHITE,
                        );
                    }
                    target
                }
            } else {
                let pressers: Vec<usize> = (0..10)
                    .filter(|j| {
                        game.players[*j].side == side
                            && !game.players[*j].keeper
                            && !(side == Side::Home && *j == selected)
                    })
                    .collect();
                let presser = pressers.iter().copied().min_by(|a, b| {
                    game.players[*a]
                        .pos
                        .distance(game.players[c].pos)
                        .total_cmp(&game.players[*b].pos.distance(game.players[c].pos))
                });
                if presser == Some(i) {
                    let front_foot =
                        game.players[c].pos + nrm(own_goal - game.players[c].pos) * 18.0;
                    clamp_pitch(front_foot, w, h, PLAYER_R)
                } else {
                    let local = if i < 5 { i } else { i - 5 };
                    let toward_goal = nrm(own_goal - game.players[c].pos);
                    let depth = match local {
                        0 => 126.0,
                        1 | 2 => 96.0,
                        _ => 138.0,
                    };
                    let lane = match local {
                        1 => -72.0,
                        2 => 72.0,
                        _ => (base.y - h * 0.5) * 0.20,
                    };
                    let cover = game.players[c].pos + toward_goal * depth + vec2(0.0, lane);
                    if game.players[i].talk_cooldown <= 0.0
                        && game.players[i].pos.distance(cover) > 100.0
                        && role == PlayerRole::Anchor
                    {
                        game.players[i].talk_cooldown = 4.0;
                        game.phrase(
                            "COVER!",
                            Some(i),
                            game.players[i].pos,
                            Color::from_rgba(220, 242, 255, 255),
                        );
                    }
                    let second_press = pressers
                        .iter()
                        .copied()
                        .filter(|j| Some(*j) != presser)
                        .min_by(|a, b| {
                            game.players[*a]
                                .pos
                                .distance(game.players[c].pos)
                                .total_cmp(&game.players[*b].pos.distance(game.players[c].pos))
                        });
                    if second_press == Some(i) {
                        let outlet = game
                            .players
                            .iter()
                            .enumerate()
                            .filter(|(j, p)| p.side != side && !p.keeper && *j != c)
                            .min_by(|(_, a), (_, b)| {
                                a.pos
                                    .distance(game.players[c].pos)
                                    .total_cmp(&b.pos.distance(game.players[c].pos))
                            });
                        let shade = outlet.map(|(_, p)| p.pos).unwrap_or(game.players[c].pos);
                        let lane_point = game.players[c].pos.lerp(shade, 0.48);
                        base.lerp(lane_point, 0.52)
                    } else {
                        base.lerp(
                            cover,
                            if role == PlayerRole::Anchor {
                                0.82
                            } else {
                                0.64
                            },
                        )
                    }
                }
            }
        } else {
            let closest = (0..10)
                .filter(|j| game.players[*j].side == side && !game.players[*j].keeper)
                .min_by(|a, b| {
                    game.players[*a]
                        .pos
                        .distance(loose_target)
                        .total_cmp(&game.players[*b].pos.distance(loose_target))
                });
            let pass_target = game
                .ball
                .aim_target
                .filter(|_| !game.ball.is_shot && side != game.ball.last_side);
            if let Some(receiver) = pass_target {
                let interceptor = (0..10)
                    .filter(|j| game.players[*j].side == side && !game.players[*j].keeper)
                    .min_by(|a, b| {
                        game.players[*a]
                            .pos
                            .distance(game.players[receiver].pos)
                            .total_cmp(&game.players[*b].pos.distance(game.players[receiver].pos))
                    });
                if interceptor == Some(i) {
                    let ball_speed = game.ball.vel.length().max(1.0);
                    let time = (game.ball.pos.distance(game.players[receiver].pos) / ball_speed)
                        .clamp(0.08, 0.46);
                    let intercept =
                        clamp_pitch(game.ball.pos + game.ball.vel * time, w, h, PLAYER_R);
                    base.lerp(intercept, 0.82)
                } else {
                    let cover = game.players[receiver].pos
                        + nrm(own_goal - game.players[receiver].pos) * 62.0;
                    base.lerp(cover, 0.60)
                }
            } else if closest == Some(i) {
                loose_target
            } else {
                let cover = loose_target
                    + nrm(own_goal - loose_target)
                        * if role == PlayerRole::Anchor {
                            120.0
                        } else {
                            45.0
                        };
                base.lerp(
                    cover,
                    if role == PlayerRole::Anchor {
                        0.46
                    } else {
                        0.18
                    },
                )
            }
        };

        let carrying = carrier == Some(i);
        let target_distance = game.players[i].pos.distance(target);
        let pressure = game
            .players
            .iter()
            .enumerate()
            .filter(|(_, e)| e.side != side && !e.keeper)
            .map(|(_, e)| e.pos.distance(game.players[i].pos))
            .fold(500.0_f32, f32::min);
        let forward_run = carrier.is_some_and(|c| game.players[c].side == side)
            && !carrying
            && matches!(role, PlayerRole::Striker | PlayerRole::Winger);
        let recovering = carrier.is_some_and(|c| game.players[c].side != side)
            && (target.x - game.players[i].pos.x) * if side == Side::Home { -1.0 } else { 1.0 }
                > 30.0;
        if recovering && game.players[i].talk_cooldown <= 0.0 && gen_range(0.0, 1.0) < dt * 0.12 {
            game.players[i].talk_cooldown = 4.8;
            let words = ["TRACKING BACK!", "I'VE GOT COVER!", "DROP IN!"];
            game.phrase(
                words[gen_range(0, words.len())],
                Some(i),
                game.players[i].pos,
                Color::from_rgba(220, 242, 255, 255),
            );
        }
        let open_run = nearest_opponent_to(game, side, target) > 102.0
            && (target.x - game.players[i].pos.x) * if side == Side::Home { 1.0 } else { -1.0 }
                > 35.0;
        let chasing_loose = carrier.is_none()
            && closest_ball_chaser(game, i, loose_target)
            && target_distance > 80.0;
        let sprint_opportunity = recovering
            || chasing_loose
            || (forward_run && target_distance > 105.0 && open_run)
            || (carrying && target_distance > 82.0 && (pressure > 82.0 || open_run));
        if game.players[i].sprint_burst_timer <= 0.0
            && game.players[i].sprint_cooldown <= 0.0
            && game.players[i].stamina_now > 22.0
            && target_distance > 82.0
            && sprint_opportunity
        {
            let iq = game.players[i].stats.iq;
            game.players[i].sprint_burst_timer = gen_range(0.42, 0.70) + iq * 0.012;
            game.players[i].sprint_cooldown = gen_range(1.10, 1.72) - iq * 0.025;
        }
        let sprinting =
            game.players[i].sprint_burst_timer > 0.0 && game.players[i].stamina_now > 2.0;
        game.players[i].is_sprinting = sprinting;
        if sprinting {
            game.players[i].stamina_now = (game.players[i].stamina_now - 24.0 * dt).max(0.0);
        } else {
            game.players[i].stamina_now = (game.players[i].stamina_now + 12.0 * dt).min(100.0);
        }
        let base_speed = player_speed(&game.players[i], w)
            * if carrying {
                if sprinting { 1.20 } else { 0.93 }
            } else if sprinting {
                1.38
            } else {
                1.0
            };
        move_toward(
            &mut game.players[i],
            clamp_pitch(target, w, h, PLAYER_R),
            base_speed,
            dt,
        );
    }

    update_keeper(game, 4, w, h, dt);
    update_keeper(game, 9, w, h, dt);
    for c in [4, 9] {
        if game.ball.carrier == Some(c) && game.players[c].decision_timer <= 0.0 {
            game.players[c].decision_timer = 0.52;
            if let Some((receiver, score)) = best_ai_pass(game, c) {
                if score > 25.0 {
                    let direction = nrm(game.players[receiver].pos - game.players[c].pos);
                    ai_kick(game, c, direction, false, Some(receiver), w);
                    game.players[c].kick_timer = 0.30;
                    game.phrase("PLAYING OUT!", Some(c), game.players[c].pos, WHITE);
                }
            }
        }
    }

    if let Some(c) = game.ball.carrier.filter(|c| !game.players[*c].keeper) {
        let side = game.players[c].side;
        let pressers: Vec<usize> = (0..10)
            .filter(|i| {
                game.players[*i].side != side
                    && !game.players[*i].keeper
                    && !(game.players[*i].side == Side::Home && *i == selected)
            })
            .collect();
        if let Some(i) = pressers.into_iter().min_by(|a, b| {
            game.players[*a]
                .pos
                .distance(game.players[c].pos)
                .total_cmp(&game.players[*b].pos.distance(game.players[c].pos))
        }) {
            if game.possession_grace <= 0.0
                && game.players[i].slide_cooldown <= 0.0
                && game.players[i].pos.distance(game.players[c].pos) < 62.0
            {
                begin_slide(game, i, game.players[c].pos);
            }
        }
    }
    resolve_slides(game, dt);
    resolve_player_collisions(&mut game.players, w, h);
}

fn closest_ball_chaser(game: &Game, player: usize, target: Vec2) -> bool {
    let side = game.players[player].side;
    (0..10)
        .filter(|i| game.players[*i].side == side && !game.players[*i].keeper)
        .min_by(|a, b| {
            game.players[*a]
                .pos
                .distance(target)
                .total_cmp(&game.players[*b].pos.distance(target))
        })
        == Some(player)
}

fn resolve_player_collisions(players: &mut [Player], w: f32, h: f32) {
    for _ in 0..2 {
        for a in 0..players.len() {
            for b in (a + 1)..players.len() {
                let delta = players[b].pos - players[a].pos;
                let distance = delta.length();
                let min_distance = if players[a].keeper || players[b].keeper {
                    PLAYER_R * 1.75
                } else {
                    PLAYER_R * 2.12
                };
                if distance > 0.01 && distance < min_distance {
                    let push = nrm(delta) * (min_distance - distance) * 0.5;
                    if !players[a].keeper {
                        players[a].pos -= push;
                    }
                    if !players[b].keeper {
                        players[b].pos += push;
                    }
                }
            }
        }
    }
    for p in players.iter_mut() {
        p.pos = clamp_pitch(p.pos, w, h, PLAYER_R * 0.92);
    }
}
