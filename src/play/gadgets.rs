//! What keepers get up to that has nothing to do with football: tentacles that shoot
//! out, a portal in the goal, a breath of ice, a cardboard twin, honey and a foghorn.
//! `Gear` is what is left of it all; `render` draws it.
use crate::ai::{GOAL_HALF, nrm};
use crate::keeper::{count_save, deflect, in_own_box};
use crate::*;
use macroquad::rand::gen_range;

/// How many tentacles an octopus starts a match with.
pub(crate) const TENTACLES: u32 = 6;
const LASH_SPEED: f32 = 1500.0;
// How long a tentacle takes to come back in.
const RETURN: f32 = 0.22;
// Seconds until a kraken grows another one.
const REGROW: f32 = 16.0;
pub(crate) const PORTAL_R: f32 = 31.0;
/// Seconds between two freezes.
pub(crate) const FREEZE_WAIT: f32 = 25.0;
const FROZEN: f32 = 1.3;
// Degrees a foghorn adds to the cone of a shot.
const HORN: f32 = 5.0;

/// One tentacle on its way to the ball, or on its way back.
#[derive(Clone, Copy)]
pub(crate) struct Lash {
    pub(crate) tip: Vec2,
    /// Runs down from 1 to 0 once it is coming back.
    pub(crate) back: f32,
    returning: bool,
}

#[derive(Clone, Default)]
pub(crate) struct Gear {
    pub(crate) tentacles: u32,
    regrow: f32,
    pub(crate) lash: Option<Lash>,
    // A breath between two of them.
    rest: f32,
    /// Seconds until the next shot can be frozen.
    pub(crate) chill: f32,
    /// Which side of the goal the cardboard twin stands on. Zero once it is down.
    pub(crate) cutout: f32,
    /// Where it fell over, and how long ago.
    pub(crate) fallen: Option<(Vec2, f32)>,
    /// Where a shot last came out of a portal, and for how long that stays open.
    pub(crate) exit: Option<(Vec2, f32)>,
}

/// Everything back in place before a match.
pub(crate) fn fill(p: &mut Player) {
    p.gear = Gear::default();
    if p.has(Ability::Octopus) {
        p.gear.tentacles = TENTACLES;
    }
}

/// Before every kick-off the cardboard twin gets up again.
pub(crate) fn stand_up(game: &mut Game) {
    for keeper in [4, 9] {
        if let Some(k) = game.players.get_mut(keeper) {
            k.gear.lash = None;
            k.gear.fallen = None;
            k.gear.cutout = match k.has(Ability::Cutout) {
                true if gen_range(0, 2) == 0 => 1.0,
                true => -1.0,
                false => 0.0,
            };
        }
    }
}

pub(crate) fn cutout_spot(p: &Player) -> Option<Vec2> {
    let goal = ai::own_goal(p.side);
    let up = p.gear.cutout != 0.0;
    up.then(|| goal + vec2(p.side.sign() * 15.0, p.gear.cutout * 72.0))
}

/// The portal glides from post to post all match long.
pub(crate) fn portal_spot(game: &Game, keeper: usize) -> Option<Vec2> {
    let p = &game.players[keeper];
    let swing = (game.time_left * 1.15).sin() * (GOAL_HALF - PORTAL_R);
    p.has(Ability::Portal)
        .then(|| ai::own_goal(p.side) + vec2(0.0, swing))
}

/// How much further off target somebody shoots with a foghorn in their ears, in degrees.
pub(crate) fn horn(game: &Game, shooter: usize) -> f32 {
    let p = &game.players[shooter];
    let keeper = &game.players[if p.side == Side::Home { 9 } else { 4 }];
    let close = (p.pos.x - ai::own_goal(keeper.side).x).abs() < W * 0.5;
    if close && keeper.has(Ability::Foghorn) {
        HORN
    } else {
        0.0
    }
}

pub(crate) fn honk(game: &mut Game, shooter: usize) {
    if horn(game, shooter) > 0.0 {
        let keeper = if shooter < 5 { 9 } else { 4 };
        let pos = game.players[keeper].pos;
        let yellow = Color::from_rgba(255, 224, 130, 255);
        game.rare_phrase("HOOOONK!", Some(keeper), pos, yellow);
        game.players[keeper].hit_scale = 0.35;
        game.cue(Cue::Horn);
    }
}

/// Is a shot on its way into this keeper's goal, and not straight at them?
fn beaten(game: &Game, keeper: usize) -> bool {
    let (k, ball) = (&game.players[keeper], &game.ball);
    let line = ai::own_goal(k.side).x;
    if ball.carrier.is_some()
        || !ball.is_shot
        || ball.last_side == k.side
        || ball.vel.x * k.side.sign() > -35.0
        || ball.rise > 1.0
    {
        return false;
    }
    let y = ball.pos.y + ball.vel.y / ball.vel.x * (line - ball.pos.x);
    let past = (k.pos - ball.pos).perp_dot(ball.vel.normalize_or_zero());
    let gone_by = (ball.pos.x - k.pos.x) * k.side.sign() < 0.0;
    (y - H * 0.5).abs() < GOAL_HALF + 8.0 && (gone_by || past.abs() > PLAYER_R + BALL_R * 0.5)
}

pub(crate) fn update(game: &mut Game, dt: f32) {
    game.ball.frozen = (game.ball.frozen - dt).max(0.0);
    for p in &mut game.players {
        p.iced = (p.iced - dt).max(0.0);
    }
    for keeper in [4, 9] {
        let gear = &mut game.players[keeper].gear;
        gear.rest = (gear.rest - dt).max(0.0);
        gear.chill = (gear.chill - dt).max(0.0);
        gear.exit = gear.exit.map(|(at, t)| (at, t - dt)).filter(|e| e.1 > 0.0);
        gear.fallen = gear.fallen.map(|(at, t)| (at, t + dt));
        lash(game, keeper, dt);
        freeze(game, keeper);
        honey(game, keeper, dt);
    }
}

// One tentacle shoots out at a shot, slaps it away and is gone for good.
fn lash(game: &mut Game, i: usize, dt: f32) {
    let k = &game.players[i];
    if !k.has(Ability::Octopus) {
        return;
    }
    let kraken = k.has(Ability::Kraken);
    let (from, ball) = (k.pos, game.ball.pos);
    if kraken && k.gear.tentacles < TENTACLES {
        let gear = &mut game.players[i].gear;
        gear.regrow += dt;
        if gear.regrow >= REGROW {
            gear.regrow = 0.0;
            gear.tentacles += 1;
        }
    }
    let threat = beaten(game, i);
    let gear = &mut game.players[i].gear;
    let Some(mut out) = gear.lash else {
        let reach = if kraken { 340.0 } else { 250.0 };
        let ready = gear.tentacles > 0 && gear.rest <= 0.0 && game.ball.age > 0.10;
        if threat && ready && from.distance(ball) < reach {
            gear.lash = Some(Lash {
                tip: from,
                back: 1.0,
                returning: false,
            });
            game.cue(Cue::Whoosh);
        }
        return;
    };
    if out.returning {
        out.back -= dt / RETURN;
        gear.lash = (out.back > 0.0).then_some(out);
        return;
    }
    if !threat {
        // The keeper got there first, or it was too late. It is not used up.
        out.returning = true;
        gear.lash = Some(out);
        return;
    }
    let way = ball - out.tip;
    let step = LASH_SPEED * dt;
    if way.length() > step + BALL_R {
        out.tip += nrm(way) * step;
        gear.lash = Some(out);
        return;
    }
    out.tip = ball;
    out.returning = true;
    gear.lash = Some(out);
    gear.rest = 0.45;
    gear.tentacles -= 1;
    let left = gear.tentacles;
    count_save(game, i, ball);
    let side = game.players[i].side;
    let away = if ball.y > H * 0.5 { 1.0 } else { -1.0 };
    let (direction, speed) = if kraken {
        // Straight to whoever is furthest up the pitch.
        let mates = (0..10).filter(|j| *j != i && game.players[*j].side == side);
        let far = |j: &usize| game.players[*j].pos.x * side.sign();
        let mate = mates.max_by(|a, b| far(a).total_cmp(&far(b)));
        let to = mate.map_or(ball, |j| game.players[j].pos);
        (nrm(to - ball), 640.0)
    } else {
        (nrm(vec2(side.sign(), away * gen_range(0.5, 1.3))), 330.0)
    };
    deflect(game, i, ball, direction, speed);
    let purple = Color::from_rgba(214, 160, 255, 255);
    game.spark_burst(ball, purple, 14);
    let words = if left == 0 && !kraken {
        "THAT WAS MY LAST ONE!"
    } else {
        "SLAP!"
    };
    game.rare_phrase(words, Some(i), from, purple);
    game.cue(Cue::Slap);
    abilities::add_feat(game, i, Ability::Octopus);
}

// A shot that is about to go in stops in mid-air, in a block of ice.
fn freeze(game: &mut Game, i: usize) {
    let k = &game.players[i];
    let near = k.pos.distance(game.ball.pos) < 130.0;
    let ready = k.has(Ability::DeepFreeze) && k.gear.chill <= 0.0;
    if !ready || !near || game.ball.age < 0.08 || !beaten(game, i) {
        return;
    }
    let (side, pos) = (k.side, k.pos);
    let at = game.ball.pos;
    count_save(game, i, at);
    deflect(game, i, at, vec2(side.sign(), 0.0), 0.0);
    game.players[i].kick_timer = 0.0;
    game.ball.frozen = FROZEN;
    game.players[i].gear.chill = FREEZE_WAIT;
    let ice = Color::from_rgba(190, 236, 255, 255);
    game.spark_burst(at, ice, 18);
    game.rare_phrase("CHILL!", Some(i), pos, ice);
    game.cue(Cue::Freeze);
    if game.players[i].has(Ability::IceAge) {
        for p in game.players.iter_mut().filter(|p| p.side != side) {
            if !p.keeper && p.pos.distance(at) < 420.0 {
                p.stun_timer = p.stun_timer.max(1.5);
                p.iced = 1.5;
            }
        }
    }
    abilities::add_feat(game, i, Ability::DeepFreeze);
}

// Shots wade through the box.
fn honey(game: &mut Game, i: usize, dt: f32) {
    let k = &game.players[i];
    let ball = &mut game.ball;
    let coming = ball.is_shot && ball.last_side != k.side;
    if coming && k.has(Ability::HoneyTrap) && in_own_box(k.side, ball.pos) {
        ball.vel *= (1.0 - 1.5 * dt).clamp(0.0, 1.0);
    }
}

/// The cardboard twin stops one shot with its face.
pub(crate) fn hit_cutout(game: &mut Game, previous: Vec2) {
    for i in [4, 9] {
        let k = &game.players[i];
        let Some(spot) = cutout_spot(k) else {
            continue;
        };
        let ball = &game.ball;
        let free = ball.carrier.is_none() && ball.is_shot && ball.height() < 0.75;
        if !free || ball.last_side == k.side {
            continue;
        }
        let touch = gameplay::swept_circle_contact(previous, ball.pos, spot, 22.0 + BALL_R);
        let Some((_, point)) = touch else {
            continue;
        };
        let away = (point.y - H * 0.5).signum();
        let direction = nrm(vec2(k.side.sign(), away * 0.9));
        let speed = (ball.vel.length() * 0.45).max(200.0);
        let gear = &mut game.players[i].gear;
        gear.cutout = 0.0;
        gear.fallen = Some((spot, 0.0));
        count_save(game, i, point);
        deflect(game, i, point, direction, speed);
        let brown = Color::from_rgba(224, 186, 134, 255);
        game.spark_burst(spot, brown, 12);
        game.rare_phrase("GOOD CATCH, ME!", Some(i), spot, brown);
        game.cue(Cue::Block);
        return;
    }
}

/// A shot over the line through a portal is not in. It comes out somewhere better.
pub(crate) fn swallow(game: &mut Game, i: usize) -> bool {
    let Some(portal) = portal_spot(game, i) else {
        return false;
    };
    let ball = &game.ball;
    if (ball.pos.y - portal.y).abs() > PORTAL_R || ball.last_side == game.players[i].side {
        return false;
    }
    let speed = ball.vel.length();
    let k = &game.players[i];
    let (side, out) = (k.side, k.side.sign());
    let worm = k.has(Ability::Wormhole);
    let shot = ball.is_shot;
    let entry = ball.pos;
    let color = Color::from_rgba(150, 190, 255, 255);
    if shot {
        count_save(game, i, entry);
    }
    // Halfway line, or right in front of the other goal as a shot of your own.
    let theirs = ai::own_goal(side.other());
    let other = game.players[if i == 4 { 9 } else { 4 }].pos;
    let corner = if other.y > H * 0.5 { -1.0 } else { 1.0 };
    let (at, to) = if worm {
        (
            vec2(theirs.x - out * 230.0, portal.y),
            theirs + vec2(0.0, corner * 78.0),
        )
    } else {
        (vec2(W * 0.5, portal.y), vec2(theirs.x, portal.y))
    };
    game.ball = Ball {
        pos: at,
        vel: nrm(to - at) * if worm { speed.max(480.0) } else { 330.0 },
        is_shot: worm,
        last_side: side,
        kicker: worm.then_some(i),
        kick_pos: at,
        ..Default::default()
    };
    game.players[i].gear.exit = Some((at, 0.9));
    game.spark_burst(entry, color, 16);
    game.spark_burst(at, color, 16);
    let pos = game.players[i].pos;
    game.rare_phrase("WRONG DOOR!", Some(i), pos, color);
    game.cue(Cue::Portal);
    abilities::add_feat(game, i, Ability::Portal);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    // The striker alone in front of an away keeper who has what `gives` hands them.
    fn shot(gives: &[Ability], y: f32, seed: u64) -> Game {
        macroquad::rand::srand(seed);
        let mut game = Game::new();
        for a in gives {
            game.players[9].abilities.push(*a);
        }
        fill(&mut game.players[9]);
        game.reset_kickoff(Side::Home);
        game.autoplay = true;
        for i in (0..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(70.0 + i as f32 * 40.0, 740.0);
        }
        game.players[0].pos = vec2(930.0, 400.0);
        game.players[0].stun_timer = 0.0;
        game.ball.carrier = Some(0);
        game.kick(0, Kick::shot(vec2(W - 32.0, y), 640.0));
        game.players[0].stun_timer = 9.0;
        // Rooted to the spot, so only the gadget can stop anything.
        game.players[9].stun_timer = 9.0;
        game.players[9].pos = vec2(1215.0, 400.0);
        game
    }

    fn play(game: &mut Game, seconds: f32) {
        for _ in 0..(seconds / 0.011) as usize {
            gameplay::update_game(game, Vec2::ZERO, false, 0.011);
        }
    }

    const CORNER: f32 = H * 0.5 + 92.0;

    #[test]
    fn a_tentacle_saves_a_shot_and_is_used_up_until_none_are_left() {
        let mut plain = shot(&[], CORNER, 1);
        play(&mut plain, 1.0);
        assert_eq!(plain.score[0], 1);
        let mut game = shot(&[Ability::Octopus], CORNER, 1);
        assert_eq!(game.players[9].gear.tentacles, TENTACLES);
        play(&mut game, 0.8);
        assert_eq!(game.score[0], 0);
        assert_eq!(game.players[9].gear.tentacles, TENTACLES - 1);
        assert_eq!(game.players[9].record.saves, 1);
        let mut empty = shot(&[Ability::Octopus], CORNER, 1);
        empty.players[9].gear.tentacles = 0;
        play(&mut empty, 1.0);
        assert_eq!(empty.score[0], 1);
        // Only a kraken grows them back.
        for (gives, grows) in [
            (&[Ability::Octopus][..], false),
            (&[Ability::Octopus, Ability::Kraken][..], true),
        ] {
            let mut game = shot(gives, CORNER, 1);
            game.players[9].gear.tentacles = 2;
            game.ball.is_shot = false;
            for _ in 0..2000 {
                update(&mut game, 0.011);
            }
            assert_eq!(game.players[9].gear.tentacles > 2, grows);
        }
    }

    #[test]
    fn a_frozen_shot_waits_for_the_keeper_and_takes_time_to_come_back() {
        let mut game = shot(&[Ability::DeepFreeze], CORNER, 2);
        play(&mut game, 0.7);
        assert!(game.score[0] == 0 && game.ball.vel.length() < 1.0);
        assert!(game.players[9].gear.chill > 20.0);
        // An opponent standing on it cannot take it while it is ice.
        if game.ball.frozen > 0.0 {
            game.players[1].pos = game.ball.pos;
            play(&mut game, 0.05);
            assert_ne!(game.ball.carrier, Some(1));
        }
    }

    #[test]
    fn a_portal_sends_a_goal_back_up_the_pitch() {
        for worm in [false, true] {
            let mut gives = vec![Ability::Portal];
            if worm {
                gives.push(Ability::Wormhole);
            }
            let mut game = shot(&gives, CORNER, 3);
            let portal = portal_spot(&game, 9).unwrap();
            game.ball.pos = portal + vec2(3.0, 0.0);
            assert!(swallow(&mut game, 9));
            assert_eq!(game.ball.is_shot, worm);
            assert!(game.ball.vel.x < 0.0 && game.ball.pos.x < W * 0.6);
            // Beside it, a goal is a goal.
            game.ball = Ball {
                pos: portal + vec2(0.0, PORTAL_R + 12.0),
                ..Default::default()
            };
            assert!(!swallow(&mut game, 9));
        }
    }

    #[test]
    fn the_cardboard_twin_stops_one_shot_per_kick_off() {
        let mut game = shot(&[Ability::Cutout], CORNER, 4);
        game.players[9].gear.cutout = 1.0;
        let y = cutout_spot(&game.players[9]).unwrap().y;
        game.kick(0, Kick::shot(vec2(W - 32.0, y), 640.0));
        play(&mut game, 0.8);
        assert_eq!(game.score[0], 0);
        assert!(cutout_spot(&game.players[9]).is_none());
        game.reset_kickoff(Side::Home);
        assert!(cutout_spot(&game.players[9]).is_some());
    }

    #[test]
    fn honey_slows_shots_and_a_foghorn_spoils_the_aim() {
        let left = |gives: &[Ability]| {
            let mut game = shot(gives, CORNER, 5);
            while game.ball.pos.x < 1220.0 {
                play(&mut game, 0.0111);
            }
            game.ball.vel.length()
        };
        assert!(left(&[Ability::HoneyTrap]) < left(&[]) * 0.85);
        let game = shot(&[Ability::Foghorn], CORNER, 5);
        assert!(horn(&game, 0) > 0.0 && horn(&game, 5) == 0.0);
        let mut far = shot(&[Ability::Foghorn], CORNER, 5);
        far.players[0].pos.x = 300.0;
        assert_eq!(horn(&far, 0), 0.0);
    }
}
