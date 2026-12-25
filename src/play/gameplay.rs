use crate::ai::{clamp_pitch, in_corner, nrm, player_speed, steer, update_ai};
use crate::dribble;
use crate::keeper::{arm_reach, in_own_box};
use crate::passing::{DRAG, LANDING_SPEED, home_in, intercept};
use crate::*;
use macroquad::rand::gen_range;

// Close the match and return the phase that comes next.
fn finish_match(game: &mut Game, winner: Side) -> Phase {
    game.finished = Some(game.stats);
    game.winner = Some(winner);
    game.win_pick = winner == Side::Home && game.stage < RUN_LENGTH;
    record::close_match(game);
    Phase::FullTime
}

fn score_goal(game: &mut Game, side: Side) {
    game.score[side.idx()] += 1;
    let own_goal = game.ball.last_side != side;
    let team = &mut game.stats.teams[side.idx()];
    team.goals += 1;
    team.central_goals += (!own_goal && diagnostics::is_central(game.ball.kick_pos)) as u32;
    team.on_target += (!own_goal && game.ball.is_shot) as u32;
    credit_goal(game, side, own_goal);
    if let Some(kicker) = game.ball.kicker.filter(|_| !own_goal) {
        if game.ball.wobble {
            abilities::add_feat(game, kicker, Ability::Knuckleball);
        }
        if game.ball.slow_motion {
            abilities::add_feat(game, kicker, Ability::BulletTime);
        }
        if game.ball.full_power {
            abilities::add_feat(game, kicker, Ability::RoboLeg);
        }
    }
    game.kick_side = side.other();
    game.ball.carrier = None;
    game.ball.vel = Vec2::ZERO;
    game.aim = false;
    game.popups.clear();
    game.possession_note_timer = 0.0;
    let words = ["GOOOAL!", "TOP CORNER!", "GET IN!", "ABSOLUTE SCENES!"];
    game.phrase(
        words[gen_range(0, words.len())],
        None,
        game.ball.pos,
        Color::from_rgba(255, 238, 154, 255),
    );
    game.spark_burst(game.ball.pos, Color::from_rgba(255, 229, 111, 255), 28);
    if game.score[side.idx()] >= settings::GOALS[game.settings.goals].1 || game.overtime {
        game.next_phase = finish_match(game, side);
    } else if side == Side::Home {
        game.next_phase = Phase::ChoosePlayer;
    } else {
        // Conceding earns no card: straight back to kick-off.
        game.next_phase = Phase::Playing;
    }
    game.phase = Phase::GoalCelebration;
    game.celebration_timer = celebration::LENGTH;
    game.cue(Cue::Net);
    game.cue(if side == Side::Home {
        Cue::Cheer
    } else {
        Cue::Groan
    });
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

// Put a goal down to its scorer, whoever set it up, and the keeper it went past.
fn credit_goal(game: &mut Game, side: Side, own_goal: bool) {
    let keeper = if side == Side::Home { 9 } else { 4 };
    game.players[keeper].record.conceded += 1;
    game.last_goal = None;
    let Some(kicker) = game.ball.kicker else {
        return;
    };
    let scorer = &mut game.players[kicker].record;
    if own_goal {
        scorer.own_goals += 1;
        return;
    }
    scorer.goals += 1;
    scorer.on_target += 1;
    // A pass that rolled in was never counted as a shot.
    scorer.shots = scorer.shots.max(scorer.on_target);
    let setup = game.last_pass.as_ref().filter(|p| p.to == kicker);
    let assist = setup.map(|p| p.from);
    if let Some(from) = assist {
        game.players[from].record.assists += 1;
    }
    game.last_goal = Some((kicker, assist));
}

fn update_effects(game: &mut Game, dt: f32) {
    for popup in &mut game.popups {
        if let Some(i) = popup.player
            && let Some(p) = game.players.get(i)
        {
            let lane = (i % 4) as f32 - 1.5;
            popup.pos = p.pos + vec2(lane * 10.0, -52.0 - (i % 3) as f32 * 4.0);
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
        p.stun_timer = (p.stun_timer - dt).max(0.0);
        p.free_sprint = (p.free_sprint - dt).max(0.0);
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

fn move_selected(game: &mut Game, selected: usize, mut movement: Vec2, mut sprint: bool, dt: f32) {
    if game.players[selected].dribble_timer > 0.0 && game.ball.carrier == Some(selected) {
        dribble::advance(game, selected, dt);
        return;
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
    let coming_to_me = game.ball.carrier.is_none() && game.ball.aim_target == Some(selected);
    let asked = coming_to_me && game.ball.called;
    let steering = !asked && movement.length_squared() > 0.01 && game.auto_run != Some(movement);
    if steering {
        game.auto_run = None;
    }
    if coming_to_me && !steering {
        // Run onto a pass by yourself until the player steers.
        let meet = intercept(game, selected).0;
        let way = meet - game.players[selected].pos;
        movement = if way.length() > 6.0 {
            nrm(way)
        } else {
            Vec2::ZERO
        };
        sprint |= way.length() > 45.0;
    }
    let carrying = game.ball.carrier == Some(selected);
    let player = &mut game.players[selected];
    if player.stun_timer > 0.0 {
        steer(player, Vec2::ZERO, 1900.0, dt);
        return;
    }
    let free = player.free_sprint > 0.0;
    player.is_sprinting =
        movement.length_squared() > 0.01 && (free || (sprint && player.stamina_now > 2.0));
    let charging = if game.tackle_charge.is_some() {
        0.8
    } else {
        1.0
    };
    if player.slide_timer <= 0.0 && movement.length_squared() > 0.01 {
        movement = nrm(movement);
        let can_sprint = player.is_sprinting;
        let pace = charging * if can_sprint { 1.45 } else { 1. };
        steer(player, movement * player_speed(player) * pace, 1900.0, dt);
        if can_sprint && !free {
            let cost = 29. * player.sprint_cost(carrying);
            player.stamina_now = (player.stamina_now - cost * dt).max(0.);
        } else {
            player.stamina_now =
                (player.stamina_now + 10. * (1.0 + player.recovery) * dt).min(100.);
        }
    } else if player.slide_timer <= 0.0 {
        steer(player, Vec2::ZERO, 1900.0, dt);
        player.stamina_now = (player.stamina_now + 13. * (1.0 + player.recovery) * dt).min(100.);
    }
}

pub(crate) fn update_game(game: &mut Game, movement: Vec2, sprint: bool, dt: f32) {
    if game.paused {
        return;
    }
    update_effects(game, dt);
    if game.phase == Phase::GoalCelebration {
        celebration::update(game, dt);
        if game.celebration_timer <= 0.0 {
            game.phase = game.next_phase;
            match game.phase {
                Phase::Playing => game.reset_kickoff(game.kick_side),
                Phase::FullTime => game.cue(Cue::FullTime),
                _ => {}
            }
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
            game.cue(Cue::Overtime);
            game.toast("Level at full time: next goal wins");
        } else {
            let winner = if game.score[0] > game.score[1] {
                Side::Home
            } else {
                Side::Away
            };
            game.phase = finish_match(game, winner);
            game.cue(Cue::FullTime);
            return;
        }
    }
    game.message_time = (game.message_time - dt).max(0.);
    if let Some(c) = game.ball.carrier {
        game.hold_time += dt;
        let p = &game.players[c];
        game.corner_time = if in_corner(p.side, p.pos) {
            game.corner_time + dt
        } else {
            0.0
        };
    }
    diagnostics::sample(game, dt);
    let controlled = (!game.autoplay).then_some(game.selected);
    game.last_movement = movement;
    if let Some(selected) = controlled {
        // Frozen Moment: the player with the ball keeps their own full speed.
        let p = &game.players[selected];
        let unfrozen = game.ball.carrier == Some(selected) && p.has(Ability::FrozenMoment);
        let own_dt = if unfrozen { dt / game.match_speed } else { dt };
        move_selected(game, selected, movement, sprint, own_dt);
    }
    update_ai(game, dt, controlled);

    if let Some(carrier) = game.ball.carrier {
        let p = &game.players[carrier];
        let direction = Vec2::from_angle(dribble::ball_turn(p)).rotate(p.facing);
        game.ball.pos = p.pos + direction * (PLAYER_R + BALL_R - p.control * 0.25);
        game.ball.vel = p.vel;
    } else {
        move_ball(game, dt);
    }
}

fn move_ball(game: &mut Game, dt: f32) {
    let previous = game.ball.pos;
    home_in(game, dt);
    let ball = &mut game.ball;
    ball.age += dt;
    if let Some(target) = ball.bend_to {
        // Turning at this rate follows a circle that passes through the target.
        let to_target = target - ball.pos;
        let direction = ball.vel.normalize_or_zero();
        let distance = to_target.length();
        if distance < 24.0 || direction.dot(to_target) <= 0.0 {
            ball.bend_to = None;
        } else {
            let sine = direction.perp_dot(to_target) / distance;
            let turn = 2.0 * ball.vel.length() * sine / distance * dt;
            ball.vel = Vec2::from_angle(turn).rotate(ball.vel);
        }
    }
    if ball.wobble {
        // Swings from side to side, less and less, and ends where it was aimed.
        let to_aim = ball.aim - ball.pos;
        let distance = to_aim.length();
        if distance > 24.0 && ball.vel.dot(to_aim) > 0.0 {
            let swing = 0.55 * (ball.age * 13.0 + ball.kick_pos.x).sin();
            let heading = Vec2::from_angle(swing * (distance / 170.0).min(1.0));
            ball.vel = heading.rotate(nrm(to_aim)) * ball.vel.length();
        }
    }
    ball.pos += ball.vel * dt;
    let slowed = (1.0 - DRAG * dt).clamp(0.0, 1.0);
    match ball.flying() {
        Some(share) if share >= 1.0 => {
            ball.flight = 0.0;
            ball.vel *= LANDING_SPEED;
        }
        Some(_) => {}
        None => ball.vel *= slowed,
    }
    let bounce = if ball.banks { 1.0 } else { 0.72 };
    let mut thud = false;
    if ball.pos.y < 36. + BALL_R || ball.pos.y > H - 36. - BALL_R {
        thud = ball.vel.y.abs() > 90.0;
        ball.vel.y *= -bounce;
        ball.bend_to = None;
        ball.pos.y = ball.pos.y.clamp(36. + BALL_R, H - 36. - BALL_R);
    }
    if thud {
        game.cue(Cue::Wall);
    }
    if let Some(fake) = &mut game.fake_ball {
        fake.pos += fake.vel * dt;
        fake.vel *= slowed;
        if fake.pos != clamp_pitch(fake.pos, 0.0) || !game.ball.is_shot {
            game.fake_ball = None;
        }
    }
    touch_players(game, previous);
    if game.ball.carrier.is_none() {
        cross_goal_line(game, previous, bounce);
    }
}

// Check the entire ball path this frame. Endpoint-only overlap misses first
// touches and saves whenever a quick ball crosses a player.
fn touch_players(game: &mut Game, previous: Vec2) {
    let mut contact: Option<(usize, f32, Vec2)> = None;
    // A goal kick cannot be cut out before it leaves the box.
    let kicker = game.ball.kicker.map(|k| &game.players[k]);
    let kicked_by = kicker.map(|k| k.side);
    let restart = !game.ball.is_shot
        && kicker.is_some_and(|k| {
            k.keeper && in_own_box(k.side, game.ball.kick_pos) && in_own_box(k.side, previous)
        });
    for (i, p) in game.players.iter().enumerate() {
        // A kicker cannot touch the ball again until it has left their feet.
        if p.kick_timer > 0.0 || (p.stun_timer > 0.0 && !p.keeper) {
            continue;
        }
        // A railgun shot does not stop for anyone but the keeper, until it is spent.
        if game.ball.piercing && game.ball.vel.length() > 250.0 && !p.keeper {
            continue;
        }
        // A high pass is out of reach until it comes down. Keepers reach higher.
        let low = if p.keeper { 0.75 } else { 0.90 };
        let over = game.ball.flying().is_some_and(|share| share < low);
        if over || (restart && Some(p.side) != kicked_by) {
            continue;
        }
        let extra = if p.keeper && game.ball.is_shot && !game.ball.keeper_checked {
            arm_reach(p)
        } else {
            p.control.min(5.0)
        };
        let reads_it =
            p.has(Ability::Interceptor) && !game.ball.is_shot && game.ball.last_side != p.side;
        let extra = extra + if reads_it { 14.0 } else { 0.0 };
        let reach = PLAYER_R + BALL_R + 2.0 + extra;
        let Some((t, point)) = swept_circle_contact(previous, game.ball.pos, p.pos, reach) else {
            continue;
        };
        let intended = game.ball.aim_target == Some(i);
        // Whoever is closest wins a dropping ball.
        let gap = |j: usize| game.players[j].pos.distance(point);
        let replace = contact.is_none_or(|(prior, prior_t, _)| {
            if game.ball.flight > 0.0 {
                return gap(i) < gap(prior);
            }
            t < prior_t - 0.025 || (intended && game.ball.aim_target != Some(prior))
        });
        if replace {
            contact = Some((i, t, point));
        }
    }
    let Some((i, _, point)) = contact else {
        return;
    };
    if game.players[i].keeper {
        keeper::touch_ball(game, i, point);
    } else if game.ball.is_shot && game.ball.vel.length() > 250.0 {
        // A fast shot is blocked and spills loose; a slow one can be smothered.
        let normal = nrm(point - game.players[i].pos);
        let incoming = game.ball.vel;
        let rebound = incoming - normal * (2.0 * incoming.dot(normal));
        game.ball.pos = point + normal * (BALL_R + 2.0);
        game.ball.vel = rebound * 0.48;
        game.ball.is_shot = false;
        game.ball.bend_to = None;
        game.ball.wobble = false;
        game.ball.aim_target = None;
        game.players[i].flash_timer = 0.12;
        game.cue(Cue::Block);
        game.spark_burst(point, Color::from_rgba(240, 250, 255, 230), 5);
    } else {
        game.ball.pos = point;
        game.set_possession(i);
    }
}

fn cross_goal_line(game: &mut Game, previous: Vec2, bounce: f32) {
    let (left, right) = (32.0, W - 32.0);
    let half = H * 0.15 - BALL_R * 0.35;
    let ball = &mut game.ball;
    // A shot from point-blank range starts beyond the line, so also count a
    // ball that is already past it and still travelling out.
    let crossed_left = ball.pos.x <= left && (previous.x > left || ball.vel.x < 0.0);
    let crossed_right = ball.pos.x >= right && (previous.x < right || ball.vel.x > 0.0);
    if crossed_left || crossed_right {
        let line = if crossed_left { left } else { right };
        let dx = ball.pos.x - previous.x;
        let t = if dx.abs() > 0.001 {
            ((line - previous.x) / dx).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let y = previous.y + (ball.pos.y - previous.y) * t;
        if (y - H * 0.5).abs() < half {
            let (depth, scorer) = if crossed_left {
                (-12.0, Side::Away)
            } else {
                (12.0, Side::Home)
            };
            ball.pos = vec2(line + depth, y);
            let keeper = if scorer == Side::Home { 9 } else { 4 };
            if !abilities::claw_away(game, keeper) {
                score_goal(game, scorer);
            }
            return;
        }
    }
    if (ball.pos.y - H * 0.5).abs() >= half {
        let hit = ball.pos.x < left + BALL_R || ball.pos.x > right - BALL_R;
        if hit && ball.vel.length() > 90.0 {
            // The post rings out, the boards behind it only thud.
            let post = (ball.pos.y - H * 0.5).abs() < half + BALL_R + 6.0;
            let spot = ball.pos;
            game.cue(if post { Cue::Post } else { Cue::Wall });
            if post {
                let white = Color::from_rgba(242, 250, 234, 255);
                game.spark_burst(spot, white, 8);
                game.phrase("OFF THE POST!", None, spot, white);
            }
        }
        let ball = &mut game.ball;
        if ball.pos.x < left + BALL_R {
            ball.vel.x = ball.vel.x.abs() * bounce;
            ball.pos.x = left + BALL_R;
            ball.bend_to = None;
        } else if ball.pos.x > right - BALL_R {
            ball.vel.x = -ball.vel.x.abs() * bounce;
            ball.pos.x = right - BALL_R;
            ball.bend_to = None;
        }
    }
    let ball = &mut game.ball;
    ball.pos.x = ball.pos.x.clamp(20.0, W - 20.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::{planned_kick, release_aim};

    const DT: f32 = 0.66 / 60.0;

    // Striker on the ball at `pos`, every other outfield player parked out of the way.
    fn striker_at(pos: Vec2) -> Game {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        for i in (1..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(80.0 + i as f32 * 45.0, 60.0);
        }
        game.players[0].pos = pos;
        game.ball.pos = pos;
        game
    }

    fn shoot(game: &mut Game, direction: Vec2) {
        let to = game.players[0].pos + direction * 200.0;
        game.kick(0, Kick::shot(to, 660.0));
    }

    fn run(game: &mut Game, movement: Vec2, frames: usize) {
        for _ in 0..frames {
            update_game(game, movement, true, DT);
        }
    }

    #[test]
    fn a_shot_leaves_the_shooter() {
        for control in [0.0, 8.0] {
            for movement in [Vec2::ZERO, vec2(1.0, 0.0)] {
                for degrees in -40..=40 {
                    let mut game = striker_at(vec2(640.0, 450.0));
                    game.players[0].control = control;
                    shoot(&mut game, Vec2::from_angle((degrees as f32).to_radians()));
                    run(&mut game, movement, 12);
                    assert!(game.ball.is_shot && game.ball.vel.x > 0.0, "{degrees} deg");
                }
            }
        }
    }

    #[test]
    fn a_point_blank_shot_scores_and_leads_to_the_upgrade_cards() {
        for x in [1150.0, 1217.0, 1218.0, 1230.0] {
            let mut game = striker_at(vec2(x, 400.0));
            game.players[9].pos = vec2(1200.0, 290.0);
            shoot(&mut game, vec2(1.0, 0.0));
            run(&mut game, Vec2::ZERO, 60);
            assert_eq!(game.score, [1, 0], "from x={x}");
            assert!(game.phase == Phase::GoalCelebration);
            run(&mut game, Vec2::ZERO, 400);
            assert!(game.phase == Phase::ChoosePlayer);
        }
    }

    const GOAL: Vec2 = vec2(1245.0, 400.0);

    #[test]
    fn clicking_the_goal_shoots_and_clicking_anywhere_else_passes_there() {
        let mut game = striker_at(vec2(500.0, 400.0));
        game.players[2].pos = vec2(520.0, 600.0);
        game.players[1].pos = vec2(1130.0, 410.0);
        let kick = |game: &Game, x: f32, y: f32| planned_kick(game, vec2(x, y)).unwrap();
        assert!(kick(&game, GOAL.x, GOAL.y).shot);
        // On a teammate it goes to their feet, even right in front of goal.
        let feet = kick(&game, 1132.0, 412.0);
        assert!(feet.receiver == Some(1) && !feet.through);
        // Anywhere else it goes to that spot, for whoever gets there first.
        let space = kick(&game, 700.0, 560.0);
        assert!(space.receiver == Some(2) && space.through);
        assert_eq!(space.to, vec2(700.0, 560.0));
        // Only the selected player can kick.
        game.selected = 3;
        assert!(planned_kick(&game, GOAL).is_none());
    }

    #[test]
    fn the_receiver_runs_onto_a_pass_while_the_old_movement_key_is_still_down() {
        for keys in [Vec2::ZERO, vec2(-1.0, 0.0)] {
            let mut game = striker_at(vec2(500.0, 400.0));
            game.players[2].pos = vec2(520.0, 600.0);
            run(&mut game, keys, 1);
            release_aim(&mut game, vec2(720.0, 560.0));
            assert!(game.ball.through && game.selected == 2);
            for _ in 0..180 {
                if game.ball.carrier.is_none() {
                    run(&mut game, keys, 1);
                }
            }
            assert_eq!(game.ball.carrier, Some(2));
            assert!(game.players[2].pos.x > 600.0);
        }
    }

    #[test]
    fn steering_after_a_pass_takes_over_from_the_automatic_run() {
        let mut game = striker_at(vec2(500.0, 400.0));
        game.players[2].pos = vec2(520.0, 600.0);
        release_aim(&mut game, vec2(720.0, 560.0));
        run(&mut game, vec2(0.0, 1.0), 30);
        assert!(game.players[2].pos.y > 640.0);
    }

    #[test]
    fn a_teammate_answers_a_call_for_the_ball() {
        let mut game = striker_at(vec2(500.0, 400.0));
        game.players[1].pos = vec2(560.0, 200.0);
        game.selected = 1;
        let point = vec2(760.0, 220.0);
        game.players[1].move_target = Some(point);
        game.call = Some(Call {
            point,
            life: CALL_LIFE,
        });
        for _ in 0..250 {
            if game.ball.carrier != Some(1) {
                run(&mut game, Vec2::ZERO, 1);
            }
        }
        assert_eq!(game.ball.carrier, Some(1));
        assert!(game.call.is_none() && game.players[1].pos.x > 640.0);
    }

    #[test]
    fn dragging_the_mouse_curls_a_shot_only_with_the_upgrade() {
        for upgrade in [0.0, 20.0] {
            let mut game = striker_at(vec2(800.0, 400.0));
            game.players[0].shot_curve = upgrade;
            game.charge = 0.7;
            game.aim_anchor = vec2(1240.0, 250.0);
            release_aim(&mut game, GOAL);
            assert_eq!(game.ball.curled, upgrade > 0.0);
            // It starts toward where the mouse was first.
            assert_eq!(game.ball.vel.y < -20.0, upgrade > 0.0);
        }
    }

    #[test]
    fn a_high_pass_goes_over_a_defender_who_blocks_a_ground_pass() {
        // The same ball, high and along the ground, with a defender on the line.
        for (from, arrives) in [(vec2(620.0, 130.0), true), (vec2(620.0, 130.0), false)] {
            let mut game = striker_at(from + vec2(0.0, 270.0));
            game.selected = 2;
            game.players[2].pos = from;
            game.players[2].stats.pass = 8.0;
            game.lofted = arrives;
            game.players[8].pos = from + vec2(0.0, 110.0);
            game.ball.carrier = Some(2);
            let to = game.players[0].pos;
            release_aim(&mut game, to);
            for _ in 0..200 {
                if game.ball.carrier.is_none() {
                    run(&mut game, Vec2::ZERO, 1);
                }
            }
            assert_eq!(game.ball.carrier == Some(0), arrives, "from {from}");
        }
    }

    #[test]
    fn better_players_get_more_homing() {
        // A shot aimed just wide, and a pass aimed beside a teammate.
        let drift = |stat: f32, shot: bool| {
            let mut game = striker_at(vec2(800.0, 400.0));
            game.autoplay = true;
            game.players[0].stats.shot = stat;
            game.players[0].stats.pass = stat;
            game.players[1].pos = vec2(1000.0, 400.0);
            let mut kick = Kick::shot(vec2(1248.0, 560.0), 600.0);
            if !shot {
                kick = Kick {
                    to: vec2(1000.0, 460.0),
                    speed: 400.0,
                    shot: false,
                    receiver: Some(1),
                    ..kick
                };
            }
            game.kick(0, kick);
            let before = game.ball.vel;
            for _ in 0..20 {
                home_in(&mut game, DT);
                game.ball.pos += game.ball.vel * DT;
            }
            before.angle_between(game.ball.vel).abs()
        };
        for shot in [true, false] {
            assert!(drift(9.0, shot) > drift(3.0, shot) + 0.01);
        }
    }

    #[test]
    fn only_your_own_goals_earn_a_card() {
        let mut game = striker_at(vec2(640.0, 400.0));
        score_goal(&mut game, Side::Away);
        run(&mut game, Vec2::ZERO, 400);
        assert!(game.phase == Phase::Playing && game.score == [0, 1]);
        assert!(game.players[game.ball.carrier.unwrap()].side == Side::Home);
    }

    #[test]
    fn a_railgun_shot_goes_through_people_but_can_be_picked_up_once_it_stops() {
        let mut game = striker_at(vec2(500.0, 120.0));
        game.players[0].abilities.push(Ability::Railgun);
        game.players[8].pos = vec2(640.0, 120.0);
        let shot = Kick::shot(vec2(1000.0, 120.0), 700.0);
        game.kick(
            0,
            Kick {
                full_power: true,
                ..shot
            },
        );
        run(&mut game, Vec2::ZERO, 20);
        assert!(game.ball.pos.x > 640.0, "stopped at {}", game.ball.pos.x);
        // Left lying about, somebody comes and gets it.
        let ball = game.ball.pos;
        game.ball.vel = Vec2::ZERO;
        game.players[1].pos = ball + vec2(60.0, 0.0);
        for _ in 0..200 {
            run(&mut game, Vec2::ZERO, 1);
            if game.ball.carrier.is_some() {
                return;
            }
        }
        panic!("nobody could pick the ball up");
    }

    #[test]
    fn a_match_ends_at_full_time_and_counts_toward_the_run() {
        for (side, stage, pick) in [
            (Side::Home, 1, true),
            (Side::Home, RUN_LENGTH, false),
            (Side::Away, 1, false),
        ] {
            let mut game = striker_at(vec2(640.0, 400.0));
            game.score = [2, 2];
            game.stage = stage;
            score_goal(&mut game, side);
            run(&mut game, Vec2::ZERO, 400);
            assert!(game.phase == Phase::FullTime && game.finished.is_some());
            // Only a win with matches left leads to another card.
            assert_eq!(game.win_pick, pick);
            assert_eq!(game.results.len(), 1);
            let won = (side == Side::Home) as u32;
            assert!(
                game.players[..5]
                    .iter()
                    .all(|p| p.run.matches == 1 && p.run.wins == won)
            );
        }
    }

    #[test]
    fn goals_and_assists_go_to_the_players_who_made_them() {
        let mut game = striker_at(vec2(1000.0, 400.0));
        game.players[9].pos = vec2(1200.0, 200.0);
        game.players[1].pos = vec2(800.0, 300.0);
        // The playmaker finds the striker, who scores.
        game.ball.carrier = Some(1);
        game.kick(
            1,
            Kick {
                shot: false,
                receiver: Some(0),
                ..Kick::shot(vec2(1000.0, 400.0), 500.0)
            },
        );
        game.set_possession(0);
        shoot(&mut game, vec2(1.0, 0.0));
        game.ball.pos = vec2(1190.0, 400.0);
        run(&mut game, Vec2::ZERO, 20);
        assert_eq!(game.score, [1, 0]);
        let (scorer, maker) = (game.players[0].record, game.players[1].record);
        assert!(scorer.goals == 1 && scorer.shots == 1 && scorer.on_target == 1);
        assert!(maker.assists == 1 && maker.key_passes == 1 && maker.passes_done == 1);
        assert_eq!(game.players[9].record.conceded, 1);
        assert_eq!(game.last_goal, Some((0, Some(1))));
        // An own goal is nobody's goal.
        game.ball.kicker = Some(3);
        game.ball.last_side = Side::Home;
        score_goal(&mut game, Side::Away);
        assert!(game.players[3].record.own_goals == 1 && game.last_goal.is_none());
    }

    #[test]
    fn the_whole_pitch_fits_any_window() {
        for (w, h) in [
            (1280.0, 800.0),
            (400.0, 700.0),
            (1920.0, 1080.0),
            (500.0, 250.0),
        ] {
            let (scale, offset) = fit_pitch(w, h);
            assert!(offset.x >= -0.01 && offset.y >= -0.01);
            assert!((offset.x * 2.0 + W * scale - w).abs() < 0.01);
            assert!((offset.y * 2.0 + H * scale - h).abs() < 0.01);
        }
    }
}
