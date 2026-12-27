//! What the two dragons do, and the tricks of light that go with them: doubles made of
//! light that play one-twos, claws that grab people, shots that bend like light through a
//! prism, and a cannonball that nobody stops without some magic of their own.
use crate::ai::{GOAL_HALF, clamp_pitch, lane_clearance, nrm, own_goal, player_speed};
use crate::gameplay::swept_circle_contact;
use crate::luck::gen_range;
use crate::*;

/// Something to look at that does nothing any more.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Sight {
    Prism,
    /// A ring that grows to this radius.
    Shock(f32),
    /// From a player to a point.
    Rope(usize),
    /// A claw that closes on this player, the left one or the right one.
    Claw(usize, f32),
}

pub(crate) struct Seen {
    pub(crate) sight: Sight,
    pub(crate) pos: Vec2,
    pub(crate) turn: f32,
    pub(crate) age: f32,
    pub(crate) life: f32,
}

pub(crate) fn show(game: &mut Game, sight: Sight, pos: Vec2, turn: f32, life: f32) {
    game.seen.push(Seen {
        sight,
        pos,
        turn,
        age: 0.0,
        life,
    });
}

/// A double made of light. It plays the ball back to whoever passed to it, and gets in the
/// way of the other team.
pub(crate) struct Light {
    pub(crate) owner: usize,
    pub(crate) pos: Vec2,
    pub(crate) vel: Vec2,
    pub(crate) life: f32,
    pub(crate) age: f32,
}

const LIGHT_LIFE: f32 = 6.5;
const LIGHT_WAIT: f32 = 4.5;
const LIGHT_SPEED: f32 = 225.0;
const MOST_LIGHTS: usize = 2;

pub(crate) fn light(game: &mut Game, owner: usize, pos: Vec2) {
    let mine = game.lights.iter().filter(|l| l.owner == owner).count();
    if mine > MOST_LIGHTS
        && let Some(oldest) = game.lights.iter().position(|l| l.owner == owner)
    {
        game.lights.remove(oldest);
    }
    game.lights.push(Light {
        owner,
        pos: clamp_pitch(pos, PLAYER_R),
        vel: Vec2::ZERO,
        life: LIGHT_LIFE,
        age: 0.0,
    });
}

pub(crate) fn update(game: &mut Game, dt: f32) {
    for seen in &mut game.seen {
        seen.age += dt;
        if let Sight::Claw(target, _) = seen.sight {
            seen.pos = game.players[target].pos;
        }
    }
    game.seen.retain(|s| s.age < s.life);
    for i in 0..game.players.len() {
        if !game.players[i].has(Ability::DragonOfLight) {
            continue;
        }
        let wait = &mut game.players[i].light_wait;
        *wait = (*wait - dt).max(0.0);
        let mine = game.lights.iter().filter(|l| l.owner == i).count();
        if *wait <= 0.0 && mine < MOST_LIGHTS {
            *wait = LIGHT_WAIT;
            let pos = game.players[i].pos;
            light(game, i, pos);
        }
    }
    move_lights(game, dt);
    meteor_shower(game);
}

fn move_lights(game: &mut Game, dt: f32) {
    let carrier = game.ball.carrier.or(game.ball.aim_target);
    let mut lights = std::mem::take(&mut game.lights);
    for (n, l) in lights.iter_mut().enumerate() {
        l.age += dt;
        l.life -= dt;
        let side = game.players[l.owner].side;
        let hand = if n % 2 == 0 { 1.0 } else { -1.0 };
        let to = match carrier.map(|c| &game.players[c]) {
            // Ahead of the ball and to the side, to be played off.
            Some(c) if c.side == side => c.pos + vec2(side.sign() * 105.0, hand * 95.0),
            // Between the ball and the goal, one of them right on it.
            Some(c) => {
                let back = nrm(own_goal(side) - c.pos);
                c.pos + back * (30.0 + 60.0 * (n % 2) as f32) + back.perp() * hand * 16.0
            }
            None => game.ball.pos,
        };
        let to = clamp_pitch(to, PLAYER_R);
        let way = to - l.pos;
        let wanted = way.clamp_length_max(1.0) * LIGHT_SPEED * (way.length() / 30.0).min(1.0);
        l.vel += (wanted - l.vel) * (9.0 * dt).min(1.0);
        l.pos += l.vel * dt;
    }
    lights.retain(|l| l.life > 0.0);
    game.lights = lights;
}

/// The light of this side that is closest to a point, if one is that close.
pub(crate) fn light_at(game: &Game, side: Side, point: Vec2, range: f32) -> Option<usize> {
    let gap = |n: &usize| game.lights[*n].pos.distance(point);
    (0..game.lights.len())
        .filter(|n| game.players[game.lights[*n].owner].side == side && gap(n) < range)
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))
}

/// A pass that is meant for a light.
pub(crate) fn pass_to_light(game: &Game, light: usize) -> Kick {
    let l = &game.lights[light];
    Kick {
        to_light: true,
        ..Kick::along(l.pos + l.vel * 0.15, 560.0)
    }
}

/// How much the lights of the other side get in the way of whoever has the ball.
pub(crate) fn crowding(game: &Game, carrier: usize) -> f32 {
    let p = &game.players[carrier];
    let near = game
        .lights
        .iter()
        .filter(|l| game.players[l.owner].side != p.side && l.pos.distance(p.pos) < 80.0);
    near.count() as f32 * 20.0
}

/// A light meets the ball: it plays its own team's passes on, and cuts out the others.
pub(crate) fn lights_touch(game: &mut Game, previous: Vec2) {
    let ball = &game.ball;
    let low = ball.flying().is_none_or(|share| share > 0.9);
    if ball.carrier.is_some() || ball.is_shot || ball.frozen > 0.0 || !low || ball.age < 0.05 {
        return;
    }
    let reach = PLAYER_R + BALL_R + 3.0;
    let met = (0..game.lights.len()).find(|n| {
        let l = &game.lights[*n];
        let ours = game.players[l.owner].side == ball.last_side;
        // It lets passes through that are for somebody else.
        (ball.to_light || !ours) && swept_circle_contact(previous, ball.pos, l.pos, reach).is_some()
    });
    let Some(n) = met else {
        return;
    };
    let (owner, pos) = (game.lights[n].owner, game.lights[n].pos);
    let side = game.players[owner].side;
    let ours = ball.last_side == side;
    let passer = ball
        .kicker
        .filter(|k| ours && game.players[*k].stun_timer <= 0.0);
    let to = passer.unwrap_or(owner);
    let r = &game.players[to];
    // Into the path of whoever is running.
    let going = match game.runs[to] {
        Some(run) => (run.to - r.pos).clamp_length_max(player_speed(r) * 0.55),
        None => r.vel * 0.45,
    };
    let at = clamp_pitch(r.pos + going, PLAYER_R * 1.5);
    let way = nrm(at - pos);
    let speed = 380.0 + 0.65 * pos.distance(at);
    game.ball = Ball {
        pos: pos + way * (PLAYER_R + BALL_R + 2.0),
        vel: way * speed,
        last_side: side,
        aim_target: Some(to),
        kick_pos: pos,
        through: true,
        glow: Glow::Light,
        ..Default::default()
    };
    // You run onto it by yourself, until you press something else.
    if !game.autoplay && to == game.selected {
        game.auto_run = Some(game.last_movement);
    }
    game.lights[n].life = game.lights[n].life.min(if ours { 2.5 } else { 0.35 });
    if ours {
        game.stats.teams[side.idx()].one_twos += 1;
        rules::happened(game, to, rules::Event::OneTwo);
    } else {
        game.players[owner].record.interceptions += 1;
        rules::happened(game, owner, rules::Event::Interception);
    }
    game.cue(Cue::Pass);
    game.spark_burst(pos, Color::from_hex(0xfff2b0), 10);
}

/// A computer player uses a light as a wall and runs on. True after a kick.
pub(crate) fn play_off_a_light(game: &mut Game, i: usize) -> bool {
    let p = &game.players[i];
    let (side, pos) = (p.side, p.pos);
    let Some(n) = light_at(game, side, pos, 240.0) else {
        return false;
    };
    let l = &game.lights[n];
    let near = l.pos.distance(pos) < 65.0;
    let ahead = mind::way_to_goal(game, i);
    let shut = mind::in_front(game, i, ahead).is_some_and(|(_, gap, _)| gap < 160.0);
    let lane = lane_clearance(&game.players, side, pos, l.pos) > 30.0;
    let wits = game.skill[side.idx()].teamwork;
    if near || !lane || !(shut || game.strain() > 0.25) || gen_range(0.0, 1.0) > 0.3 + 0.6 * wits {
        return false;
    }
    let kick = pass_to_light(game, n);
    let to = clamp_pitch(pos + ahead * 190.0, 44.0);
    game.strike(i, kick);
    game.runs[i] = Some(Run {
        to,
        life: 1.3,
        waited: 0.0,
        kind: RunKind::Called,
    });
    true
}

// ---- Darkness

/// How far a claw reaches.
const CLAW: f32 = 205.0;

fn grab(game: &mut Game, i: usize, target: usize, hand: f32, stun: f32) {
    let pos = game.players[target].pos;
    show(game, Sight::Claw(target, hand), pos, 0.0, stun);
    let v = &mut game.players[target];
    v.stun_timer = v.stun_timer.max(stun);
    v.vel = Vec2::ZERO;
    let purple = Color::from_hex(0x9a4dff);
    game.spark_burst(pos, purple, 8);
    if game.ball.carrier == Some(target) {
        let to_me = nrm(game.players[i].pos - pos);
        game.ball = Ball {
            pos: pos + to_me * (PLAYER_R + BALL_R + 2.0),
            vel: to_me * 260.0,
            last_side: game.players[target].side,
            ..Default::default()
        };
        game.players[target].record.lost += 1;
        game.players[i].record.tackles += 1;
        rules::happened(game, i, rules::Event::Tackle);
    }
}

fn within_reach(game: &Game, i: usize, way: Vec2, range: f32) -> Vec<usize> {
    let me = &game.players[i];
    let gap = |j: &usize| game.players[*j].pos.distance(me.pos);
    let mut near: Vec<usize> = (0..game.players.len())
        .filter(|j| {
            let p = &game.players[*j];
            let ahead = nrm(p.pos - me.pos).dot(way) > -0.1;
            p.side != me.side && !p.keeper && p.stun_timer <= 0.0 && gap(j) < range && ahead
        })
        .collect();
    near.sort_by(|a, b| gap(a).total_cmp(&gap(b)));
    near
}

/// On the ball: one claw for the nearest, one for the next, then a leap forward. Without
/// it: one claw for whoever has it.
pub(crate) fn claw(game: &mut Game, i: usize, way: Vec2) -> bool {
    if game.ball.carrier == Some(i) {
        let near = within_reach(game, i, way, CLAW);
        for (n, target) in near.iter().take(2).enumerate() {
            grab(game, i, *target, if n == 0 { -1.0 } else { 1.0 }, 1.0);
        }
        game.players[i].knock = way * 370.0;
        game.pressure *= 0.4;
        return !near.is_empty();
    }
    let holder = game.ball.carrier.filter(|c| {
        let c = &game.players[*c];
        c.side != game.players[i].side
            && !c.protected()
            && c.pos.distance(game.players[i].pos) < CLAW
    });
    let Some(holder) = holder else {
        return false;
    };
    grab(game, i, holder, 1.0, 0.75);
    true
}

/// Every skill move of a dark dragon takes hold of one opponent.
pub(crate) fn claw_past(game: &mut Game, i: usize, way: Vec2) {
    if let Some(target) = within_reach(game, i, way, 118.0).first() {
        grab(game, i, *target, 1.0, 0.65);
    }
}

/// Whether a keeper has something that stops a cannonball: gloves alone will not do.
pub(crate) fn can_stop_it(k: &Player) -> bool {
    use Ability::*;
    k.power_left > 0.0
        || [NineLives, Octopus, Portal, DeepFreeze, RushKeeper]
            .iter()
            .any(|a| k.has(*a))
}

/// A cannonball goes straight through a keeper. Returns true if this one did.
pub(crate) fn blast_through(game: &mut Game, keeper: usize) -> bool {
    if !game.ball.cannon || can_stop_it(&game.players[keeper]) {
        return false;
    }
    let way = nrm(game.ball.vel);
    game.ball.keeper_checked = true;
    let k = &mut game.players[keeper];
    k.stun_timer = 1.0;
    k.knock = way * 160.0;
    k.flash_timer = 0.3;
    let pos = k.pos;
    game.shake = 0.35;
    game.phrase("OOF!", Some(keeper), pos, WHITE);
    game.spark_burst(pos, Color::from_hex(0x9a4dff), 18);
    true
}

/// People a heavy shot flies past are thrown aside.
fn meteor_shower(game: &mut Game) {
    let ball = &game.ball;
    if ball.carrier.is_some() || !ball.is_shot || !(ball.shockwave || ball.cannon) {
        return;
    }
    let (at, way, side) = (ball.pos, nrm(ball.vel), ball.last_side);
    let wide = if ball.shockwave { 95.0 } else { 40.0 };
    for p in game.players.iter_mut() {
        let gap = p.pos - at;
        if p.side == side || p.keeper || p.stun_timer > 0.0 || gap.length() > wide || p.unmoved() {
            continue;
        }
        p.stun_timer = 0.8;
        let out = if way.perp_dot(gap) >= 0.0 { 1.0 } else { -1.0 };
        p.knock = way.perp() * out * 240.0 + way * 90.0;
    }
}

// ---- Light through a prism

/// Where a shot sets off to that ends up at `aim`: the same distance from the middle of the
/// goal on the other side.
pub(crate) fn wrong_corner(aim: Vec2) -> Vec2 {
    let off = aim.y - H * 0.5;
    // Right down the middle it has to go somewhere.
    let off = if off.abs() < 30.0 { 60.0 } else { off };
    vec2(aim.x, H * 0.5 - off.clamp(-GOAL_HALF, GOAL_HALF))
}

/// Shifts a shot to its next angle when it is far enough.
pub(crate) fn refract(game: &mut Game) {
    let ball = &game.ball;
    if ball.prism == 0 || !ball.is_shot {
        return;
    }
    let due = if ball.prism == 2 { 0.28 } else { 0.55 };
    if ball.way_to_goal() < due {
        return;
    }
    let to = if ball.prism == 2 {
        wrong_corner(ball.aim)
    } else {
        ball.aim
    };
    let (pos, speed) = (ball.pos, ball.vel.length());
    let turn = nrm(to - pos);
    show(game, Sight::Prism, pos, turn.y.atan2(turn.x), 0.7);
    let ball = &mut game.ball;
    ball.vel = turn * speed * 1.06;
    ball.prism -= 1;
    let last = ball.prism == 0;
    // Quick ones may still see it.
    let keeper = if ball.last_side == Side::Home { 9 } else { 4 };
    let k = &game.players[keeper];
    let sees = gen_range(0.0, 1.0) < 0.10 + 0.035 * k.stats.reaction;
    if last && sees && k.dive_timer <= 0.0 {
        game.ball.keeper_reacted = false;
    }
    for (n, color) in [0xff5a5a, 0xffb84a, 0xfff07a, 0x7dffa0, 0x6ad5ff, 0xb48cff]
        .into_iter()
        .enumerate()
    {
        let fan = Vec2::from_angle((n as f32 - 2.5) * 0.16).rotate(turn);
        for k in 1..4 {
            game.particles.push(Particle {
                pos,
                vel: fan * (90.0 * k as f32),
                life: 0.45,
                duration: 0.45,
                color: Color::from_hex(color),
                radius: 3.2,
            });
        }
    }
    game.cue(Cue::Prism);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::update_game;

    const DT: f32 = 0.011;

    fn alone_at(pos: Vec2) -> Game {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        for i in (1..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(80.0 + i as f32 * 45.0, 60.0);
        }
        game.players[0].pos = pos;
        game.ball.pos = pos;
        game
    }

    #[test]
    fn a_light_plays_the_ball_back_into_the_run() {
        let mut game = alone_at(vec2(500.0, 400.0));
        light(&mut game, 1, vec2(640.0, 330.0));
        let n = light_at(&game, Side::Home, vec2(640.0, 330.0), 30.0).unwrap();
        let kick = pass_to_light(&game, n);
        game.strike(0, kick);
        for _ in 0..160 {
            if game.ball.carrier.is_none() {
                update_game(&mut game, vec2(1.0, 0.0), false, DT);
            }
        }
        assert_eq!(game.ball.carrier, Some(0));
        assert!(game.players[0].pos.x > 530.0, "{}", game.players[0].pos.x);
    }

    #[test]
    fn a_light_cuts_out_the_other_teams_pass() {
        let mut game = alone_at(vec2(300.0, 600.0));
        game.players[5].pos = vec2(800.0, 300.0);
        game.players[6].pos = vec2(500.0, 300.0);
        game.set_possession(5);
        light(&mut game, 0, vec2(660.0, 300.0));
        game.lights[0].vel = Vec2::ZERO;
        let pass = Kick {
            receiver: Some(6),
            ..Kick::along(vec2(500.0, 300.0), 500.0)
        };
        game.kick(5, pass);
        for _ in 0..60 {
            let previous = game.ball.pos;
            game.ball.pos += game.ball.vel * DT;
            game.ball.age += DT;
            lights_touch(&mut game, previous);
        }
        assert_eq!(game.ball.last_side, Side::Home);
        assert_eq!(game.players[0].record.interceptions, 1);
    }

    #[test]
    fn claws_hold_two_opponents_and_leap_or_take_the_ball_away() {
        let mut game = alone_at(vec2(500.0, 400.0));
        game.players[5].pos = vec2(600.0, 370.0);
        game.players[6].pos = vec2(640.0, 430.0);
        game.players[7].pos = vec2(660.0, 380.0);
        assert!(claw(&mut game, 0, vec2(1.0, 0.0)));
        let held = game.players[5..].iter().filter(|p| p.stun_timer > 0.5);
        assert_eq!(held.count(), 2);
        assert!(game.players[0].knock.x > 200.0);
        // The other way round it takes one of them, and the ball.
        let mut game = alone_at(vec2(500.0, 400.0));
        game.players[5].pos = vec2(600.0, 400.0);
        game.set_possession(5);
        assert!(claw(&mut game, 0, vec2(1.0, 0.0)));
        assert!(game.ball.carrier.is_none() && game.ball.vel.x < 0.0);
        assert!(!claw(&mut game, 0, vec2(1.0, 0.0)), "nobody left to hold");
    }

    #[test]
    fn a_refracted_shot_sets_off_wrong_and_ends_up_right() {
        for bends in [1, 2] {
            let mut game = alone_at(vec2(760.0, 400.0));
            // Nobody in goal: only the flight counts.
            game.players[9].pos = vec2(1000.0, 700.0);
            game.players[9].stun_timer = 9.0;
            game.players[0].stats.shot = 10.0;
            let ability = [Ability::DragonOfLight, Ability::Refraction][bends - 1];
            game.players[0].abilities.push(ability);
            let aim = vec2(1248.0, 330.0);
            let shot = Kick {
                full_power: true,
                ..Kick::shot(aim, 800.0)
            };
            game.kick(0, shot);
            assert_eq!(game.ball.prism as usize, bends);
            let start = game.ball.vel;
            for _ in 0..200 {
                if game.score[0] == 0 {
                    update_game(&mut game, Vec2::ZERO, false, DT);
                }
            }
            if bends == 1 {
                assert!(start.y > 20.0, "the wrong way first: {start}");
            }
            assert_eq!(game.score, [1, 0], "{bends}");
            assert!(
                (game.ball.pos.y - 330.0).abs() < 45.0,
                "{}",
                game.ball.pos.y
            );
        }
    }

    #[test]
    fn a_cannonball_needs_more_than_gloves() {
        let mut game = alone_at(vec2(900.0, 400.0));
        game.players[0].abilities.push(Ability::DragonOfDarkness);
        let shot = Kick {
            full_power: true,
            ..Kick::shot(vec2(1248.0, 400.0), 900.0)
        };
        game.kick(0, shot);
        assert!(game.ball.cannon);
        assert!(blast_through(&mut game, 9));
        game.players[9].stun_timer = 0.0;
        game.players[9].abilities.push(Ability::Octopus);
        assert!(!blast_through(&mut game, 9));
    }
}
