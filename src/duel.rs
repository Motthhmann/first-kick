//! Pressure and tackling. Defenders fill the carrier's pressure bar by staying
//! close; a full bar loses the ball. A slide wins the ball only inside the
//! tackle zone near the end of the bar, so every duel can be read on screen.
use super::*;
use crate::abilities::{on_burst, on_duel};
use crate::ai::{nrm, player_speed};
use macroquad::rand::gen_range;

const FILL_PER_SECOND: f32 = 75.0;
const DRAIN_PER_SECOND: f32 = 45.0;
const EXTRA_DEFENDER_SHARE: [f32; 4] = [1.0, 0.5, 0.25, 0.1];
// Match time runs at 0.66 speed, so this is one second for the player.
const MISSED_SLIDE_STUN: f32 = 0.66;
const BURST_COST: f32 = 18.0;

pub(super) fn max_pressure(p: &Player) -> f32 {
    let size = 100.0 + (p.stats.physique - 5.0) * 8.0 + p.retention * 100.0;
    size * if p.has(Ability::Bulldozer) { 0.7 } else { 1.0 }
}

/// How full the bar must be, from 0 to 1, before this player's slide wins the ball.
pub(super) fn tackle_zone(p: &Player) -> f32 {
    let reckless = if p.has(Ability::Reckless) { 0.10 } else { 0.0 };
    (0.72 - (p.stats.tackle - 5.0) * 0.03 + reckless).clamp(0.40, 0.90)
}

pub(super) fn press_range(p: &Player) -> f32 {
    95.0 + p.tackle_reach
}

fn fill_rate(defender: &Player, distance: f32) -> f32 {
    let range = press_range(defender);
    let closeness = ((range - distance) / (range - 40.0)).clamp(0.0, 1.0);
    let strength = 1.0 + (defender.stats.tackle - 5.0) * 0.07;
    FILL_PER_SECOND * (0.35 + 0.65 * closeness) * strength
}

/// Opponents close enough to press the carrier, nearest first.
pub(super) fn pressers(game: &Game, carrier: usize) -> Vec<(usize, f32)> {
    let victim = &game.players[carrier];
    let mut near: Vec<(usize, f32)> = game
        .players
        .iter()
        .enumerate()
        .filter(|(_, p)| p.side != victim.side && !p.keeper && p.stun_timer <= 0.0)
        .map(|(i, p)| (i, p.pos.distance(victim.pos)))
        .filter(|(i, distance)| *distance < press_range(&game.players[*i]))
        .collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    near
}

pub(super) fn update_pressure(game: &mut Game, dt: f32) {
    let Some(c) = game.ball.carrier.filter(|c| !game.players[*c].protected()) else {
        game.pressure = 0.0;
        return;
    };
    if game.possession_grace > 0.0 || game.players[c].dribble_timer > 0.0 {
        return;
    }
    let near = pressers(game, c);
    let Some(&(winner, _)) = near.first() else {
        game.pressure = (game.pressure - DRAIN_PER_SECOND * dt).max(0.0);
        return;
    };
    let fill: f32 = near
        .iter()
        .zip(EXTRA_DEFENDER_SHARE)
        .map(|((i, distance), share)| fill_rate(&game.players[*i], *distance) * share)
        .sum();
    let dribbling = (1.0 + (game.players[c].stats.dribble - 5.0) * 0.09).max(0.5);
    game.pressure += fill / dribbling * dt;
    if game.pressure >= max_pressure(&game.players[c]) {
        game.stats.teams[game.players[winner].side.idx()].pressure_wins += 1;
        win_ball(game, winner, c);
    }
}

fn win_ball(game: &mut Game, winner: usize, loser: usize) {
    let spot = game.players[loser].pos;
    on_duel(game, winner, loser);
    game.set_possession(winner);
    let victim = &mut game.players[loser];
    victim.flash_timer = 0.25;
    victim.hit_scale = 0.34;
    victim.stun_timer = 0.30;
    game.spark_burst(spot, Color::from_rgba(255, 245, 170, 255), 10);
    let words = ["YEOWCH!", "NICKED!", "SIT DOWN!", "CLEAN!", "BALL'S OURS!"];
    let at = game.players[winner].pos;
    if gen_range(0, 100) < 4 {
        let color = Color::from_rgba(194, 235, 255, 255);
        game.rare_phrase("SENT HIM TO THE SHOPS!", Some(winner), at, color);
    } else {
        game.phrase(words[gen_range(0, words.len())], Some(winner), at, WHITE);
    }
}

/// A short burst that shakes off part of the pressure. Costs stamina.
pub(super) fn burst_dribble(game: &mut Game, i: usize, direction: Vec2) -> bool {
    let relief = max_pressure(&game.players[i]) * 0.35;
    let p = &mut game.players[i];
    let cost = BURST_COST * if p.has(Ability::Phantom) { 2.0 } else { 1.0 };
    if p.dribble_cooldown > 0.0 || p.stamina_now < cost {
        return false;
    }
    p.stamina_now -= cost;
    p.dribble_timer = 0.34;
    p.dribble_cooldown = 0.82;
    p.dribble_dir = direction;
    game.pressure = (game.pressure - relief).max(0.0);
    game.spark_burst(game.players[i].pos, Color::from_rgba(175, 242, 255, 230), 7);
    on_burst(game, i, direction);
    true
}

/// Push the ball ahead and race for it. It suits fast players, and anyone who
/// gets there first can take the ball.
pub(super) fn knock_on(game: &mut Game, i: usize, direction: Vec2) -> bool {
    let p = &mut game.players[i];
    if p.dribble_cooldown > 0.0 || p.stamina_now < BURST_COST {
        return false;
    }
    p.stamina_now -= BURST_COST;
    p.dribble_cooldown = 0.82;
    p.kick_timer = 0.25;
    p.facing = direction;
    game.ball = Ball {
        pos: p.pos + direction * (PLAYER_R + BALL_R + 2.0),
        vel: direction * player_speed(p) * 1.95,
        last_side: p.side,
        kicker: Some(i),
        kick_pos: p.pos,
        ..Default::default()
    };
    game.pressure = 0.0;
    game.stats.teams[game.players[i].side.idx()].knock_ons += 1;
    true
}

pub(super) fn burst_speed(p: &Player) -> f32 {
    player_speed(p) * 1.75
}

fn begin_slide(game: &mut Game, i: usize, target: Vec2) {
    let p = &mut game.players[i];
    if p.slide_cooldown > 0.0 || p.slide_timer > 0.0 || p.stun_timer > 0.0 {
        return;
    }
    p.slide_dir = nrm(target - p.pos);
    p.slide_timer = 0.30;
    p.slide_cooldown = 1.65;
    game.stats.teams[game.players[i].side.idx()].slides += 1;
}

pub(super) fn slide_tackle(game: &mut Game) {
    let target = game
        .ball
        .carrier
        .map(|c| game.players[c].pos)
        .unwrap_or(game.ball.pos);
    begin_slide(game, game.selected, target);
}

/// Computer defenders usually wait for the tackle zone, and now and then go early.
pub(super) fn ai_slides(game: &mut Game, controlled: Option<usize>, dt: f32) {
    let Some(c) = game.ball.carrier.filter(|c| !game.players[*c].protected()) else {
        return;
    };
    let Some((i, _)) = pressers(game, c)
        .into_iter()
        .find(|(i, _)| Some(*i) != controlled)
    else {
        return;
    };
    let ready = game.strain() - tackle_zone(&game.players[i]);
    let chance_per_second = if ready >= 0.0 {
        1.2 + game.players[i].stats.iq * 0.25
    } else if ready > -0.2 {
        0.12
    } else {
        0.0
    };
    if gen_range(0.0, 1.0) < chance_per_second * dt {
        begin_slide(game, i, game.players[c].pos);
    }
}

pub(super) fn resolve_slides(game: &mut Game, dt: f32) {
    for i in 0..10 {
        game.players[i].slide_cooldown = (game.players[i].slide_cooldown - dt).max(0.0);
        if game.players[i].slide_timer <= 0.0 {
            continue;
        }
        let p = &mut game.players[i];
        p.slide_timer = (p.slide_timer - dt).max(0.0);
        p.facing = p.slide_dir;
        p.vel = p.slide_dir * 390.0;
        p.pos += p.vel * dt;
        let (side, pos) = (p.side, p.pos);
        let reach = PLAYER_R * 2.35 + p.stats.tackle * 0.9 + p.tackle_reach;
        let zone = tackle_zone(p);
        if gen_range(0.0, 1.0) < dt * 32.0 {
            game.particles.push(Particle {
                pos,
                vel: vec2(gen_range(-28.0, 28.0), gen_range(-32.0, 8.0)),
                life: 0.42,
                duration: 0.42,
                color: Color::from_rgba(224, 207, 150, 190),
                radius: gen_range(2.0, 5.0),
            });
        }
        let Some(c) = game.ball.carrier else {
            if pos.distance(game.ball.pos) < 25.0 {
                game.set_possession(i);
                game.players[i].slide_timer = 0.0;
                game.phrase("MINE!", Some(i), pos, WHITE);
            }
            continue;
        };
        let victim = &game.players[c];
        if victim.side == side || victim.protected() {
            continue;
        }
        let contact = pos.distance(victim.pos) < reach;
        if contact && game.strain() >= zone {
            game.players[i].slide_timer = 0.0;
            game.stats.teams[side.idx()].slides_won += 1;
            win_ball(game, i, c);
        } else if contact || game.players[i].slide_timer <= 0.0 {
            // Too early, or never got there: the attacker escapes and the slider is down.
            if contact {
                game.pressure = (game.pressure - 25.0).max(0.0);
            }
            game.players[i].slide_timer = 0.0;
            let reckless = game.players[i].has(Ability::Reckless);
            game.players[i].stun_timer = MISSED_SLIDE_STUN * if reckless { 0.5 } else { 1.0 };
            let color = Color::from_rgba(255, 226, 154, 255);
            game.phrase("TOO EARLY!", Some(i), pos, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Home striker (0) on the ball with the away anchor (8) right beside them.
    fn duel() -> Game {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        for i in (1..9).filter(|i| *i != 4) {
            game.players[i].pos = vec2(60.0 + i as f32 * 40.0, 60.0);
        }
        game.players[0].pos = vec2(640.0, 400.0);
        game.players[8].pos = vec2(680.0, 400.0);
        game
    }

    fn seconds_to_lose(game: &mut Game) -> f32 {
        let mut time = 0.0;
        while game.ball.carrier == Some(0) && time < 20.0 {
            update_pressure(game, 0.01);
            time += 0.01;
        }
        time
    }

    #[test]
    fn strength_and_dribbling_each_buy_time_on_the_ball() {
        let average = seconds_to_lose(&mut duel());
        let mut strong = duel();
        strong.players[0].stats.physique += 3.0;
        let mut skilful = duel();
        skilful.players[0].stats.dribble += 3.0;
        assert!((0.8..2.0).contains(&average), "average duel {average}s");
        assert!(max_pressure(&strong.players[0]) > max_pressure(&duel().players[0]));
        assert!(seconds_to_lose(&mut strong) > average + 0.1);
        assert!(seconds_to_lose(&mut skilful) > average + 0.1);
    }

    #[test]
    fn a_slide_wins_only_inside_the_tackle_zone() {
        for (offset, wins) in [(-0.05, false), (0.05, true)] {
            // The outcome must not depend on luck.
            for seed in 0..30 {
                macroquad::rand::srand(seed);
                let mut game = duel();
                let bar = max_pressure(&game.players[0]);
                game.pressure = bar * (tackle_zone(&game.players[8]) + offset);
                begin_slide(&mut game, 8, vec2(640.0, 400.0));
                resolve_slides(&mut game, 0.01);
                assert_eq!(game.ball.carrier == Some(8), wins);
                assert_eq!(game.players[8].stun_timer > 0.0, !wins);
            }
        }
    }

    #[test]
    fn pressure_drains_when_the_defender_is_gone() {
        let mut game = duel();
        game.pressure = 50.0;
        game.players[8].pos = vec2(1000.0, 400.0);
        update_pressure(&mut game, 0.5);
        assert!(game.pressure < 30.0);
    }
}
