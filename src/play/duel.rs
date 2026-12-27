//! Pressure and tackling. Defenders fill the carrier's pressure bar by staying
//! close; a full bar loses the ball. A slide wins the ball only inside the
//! tackle zone near the end of the bar. Charging the slide pushes the bar up first,
//! so every duel can be read on screen.
use crate::abilities::on_duel;
use crate::ai::nrm;
use crate::dribble::Move;
use crate::luck::gen_range;
use crate::*;

const FILL_PER_SECOND: f32 = 75.0;
const DRAIN_PER_SECOND: f32 = 45.0;
const EXTRA_DEFENDER_SHARE: [f32; 4] = [1.0, 0.5, 0.25, 0.1];
// Match time runs at 0.66 speed, so this is just under half a second for the player.
const MISSED_SLIDE_STUN: f32 = 0.30;

pub(crate) fn max_pressure(p: &Player) -> f32 {
    let size = 100.0 + (p.stats.physique - 5.0) * 8.0 + p.retention * 100.0;
    // Keepers are not used to having it at their feet.
    let used_to_it = p.has(Ability::RushKeeper) && !keeper::in_own_box(p.side, p.pos);
    let clumsy = if p.keeper && p.feet && !used_to_it {
        0.58
    } else {
        1.0
    };
    size * clumsy * if p.has(Ability::Bulldozer) { 0.7 } else { 1.0 }
}

/// How full the bar must be, from 0 to 1, before this player's slide wins the ball.
pub(crate) fn tackle_zone(p: &Player) -> f32 {
    let reckless = if p.has(Ability::Reckless) { 0.10 } else { 0.0 };
    (0.72 - (p.stats.tackle - 5.0) * 0.03 + reckless).clamp(0.40, 0.90)
}

pub(crate) fn press_range(p: &Player) -> f32 {
    95.0 + p.tackle_reach
}

fn fill_rate(defender: &Player, distance: f32) -> f32 {
    let range = press_range(defender);
    let closeness = ((range - distance) / (range - 40.0)).clamp(0.0, 1.0);
    let strength = 1.0 + (defender.stats.tackle - 5.0) * 0.07;
    FILL_PER_SECOND * (0.35 + 0.65 * closeness) * strength
}

/// Opponents close enough to press the carrier, nearest first.
pub(crate) fn pressers(game: &Game, carrier: usize) -> Vec<(usize, f32)> {
    let victim = &game.players[carrier];
    if victim.using(powers::Power::Vanish) {
        return Vec::new();
    }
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

pub(crate) fn update_pressure(game: &mut Game, dt: f32) {
    let Some(c) = game.ball.carrier.filter(|c| !game.players[*c].protected()) else {
        game.pressure = 0.0;
        return;
    };
    if game.possession_grace > 0.0 || game.players[c].dribble_timer > 0.0 {
        return;
    }
    let near = pressers(game, c);
    let Some(&(winner, _)) = near.first() else {
        // Doubles made of light get in the way, but they take the ball off nobody.
        let most = max_pressure(&game.players[c]) * 0.9;
        let crowd = dragons::crowding(game, c) * dt;
        game.pressure = if crowd > 0.0 {
            game.pressure.max((game.pressure + crowd).min(most))
        } else {
            (game.pressure - DRAIN_PER_SECOND * dt).max(0.0)
        };
        return;
    };
    // Weaker computer defenders press less effectively than the player does.
    let effort = |i: usize| {
        let human = !game.autoplay && i == game.selected;
        let skill = game.skill[game.players[i].side.idx()].defence;
        if human { 1.0 } else { 0.6 + 0.5 * skill }
    };
    let fill: f32 = near
        .iter()
        .zip(EXTRA_DEFENDER_SHARE)
        .map(|((i, distance), share)| fill_rate(&game.players[*i], *distance) * share * effort(*i))
        .sum::<f32>()
        + dragons::crowding(game, c);
    let holder = &game.players[c];
    let flying = holder.is_sprinting && holder.has(Ability::Wings);
    let fill = fill * if flying { 0.55 } else { 1.0 };
    let dribbling = (1.0 + (holder.stats.dribble - 5.0) * 0.09).max(0.5);
    game.pressure += fill / dribbling * dt;
    if game.pressure >= max_pressure(&game.players[c]) {
        game.stats.teams[game.players[winner].side.idx()].pressure_wins += 1;
        game.players[winner].slide_power = 0.0;
        strikes::tackle(game, winner, c, 0.8);
        win_ball(game, winner, c);
    }
}

pub(crate) fn win_ball(game: &mut Game, winner: usize, loser: usize) {
    let spot = game.players[loser].pos;
    game.cue(Cue::Tackle);
    game.players[winner].record.tackles += 1;
    game.players[loser].record.lost += 1;
    rules::happened(game, winner, rules::Event::Tackle);
    rules::happened(game, loser, rules::Event::Lost);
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

/// How much pressure a slide adds when it reaches the carrier.
pub(crate) fn slide_hit(p: &Player, power: f32) -> f32 {
    (24.0 + 40.0 * power) * (1.0 + (p.stats.tackle - 5.0) * 0.05)
}

fn begin_slide(game: &mut Game, i: usize, target: Vec2, power: f32) {
    let p = &mut game.players[i];
    if p.slide_cooldown > 0.0 || p.slide_timer > 0.0 || p.stun_timer > 0.0 {
        return;
    }
    p.slide_dir = nrm(target - p.pos);
    p.slide_power = power;
    p.slide_timer = if p.has(Ability::JetSlide) { 0.40 } else { 0.30 };
    p.slide_cooldown = 1.20;
    strikes::slide(game, i);
    game.cue(Cue::Slide);
    game.stats.teams[game.players[i].side.idx()].slides += 1;
}

/// Where a slide by the selected player goes: at the ball, or toward the cursor if
/// they prefer to aim it themselves.
pub(crate) fn slide_target(game: &Game, cursor: Vec2) -> Vec2 {
    if game.settings.slide_to_cursor {
        return cursor;
    }
    let carrier = game.ball.carrier.map(|c| game.players[c].pos);
    carrier.unwrap_or(game.ball.pos)
}

pub(crate) fn slide_tackle(game: &mut Game, power: f32, cursor: Vec2) {
    let target = slide_target(game, cursor);
    begin_slide(game, game.selected, target, power);
}

/// Computer defenders usually wait for the tackle zone, and now and then go early.
pub(crate) fn ai_slides(game: &mut Game, controlled: Option<usize>, dt: f32) {
    let Some(c) = game.ball.carrier.filter(|c| !game.players[*c].protected()) else {
        return;
    };
    let Some((i, _)) = pressers(game, c)
        .into_iter()
        .find(|(i, _)| Some(*i) != controlled)
    else {
        return;
    };
    let p = &game.players[i];
    let skill = game.skill[p.side.idx()].defence;
    let power = 0.4 * skill;
    let after = game.strain() + slide_hit(p, power) / max_pressure(&game.players[c]);
    // Good defenders wait until the slide will win the ball; the rest lunge early.
    let chance_per_second = if after >= tackle_zone(p) {
        0.03 + p.stats.iq * 0.01 + 0.1 * skill
    } else {
        0.10 * (1.0 - skill)
    };
    if gen_range(0.0, 1.0) < chance_per_second * dt {
        begin_slide(game, i, game.players[c].pos, power);
    }
}

pub(crate) fn resolve_slides(game: &mut Game, dt: f32) {
    for i in 0..10 {
        game.players[i].slide_cooldown = (game.players[i].slide_cooldown - dt).max(0.0);
        if game.players[i].slide_timer <= 0.0 {
            continue;
        }
        let p = &mut game.players[i];
        p.slide_timer = (p.slide_timer - dt).max(0.0);
        p.facing = p.slide_dir;
        let jet = if p.has(Ability::JetSlide) { 1.25 } else { 1.0 };
        p.vel = p.slide_dir * (390.0 + 110.0 * p.slide_power) * jet;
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
            if pos.distance(game.ball.pos) < 25.0 && game.ball.frozen <= 0.0 {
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
        // A roulette or zigzag takes the ball out of reach, and nobody can be
        // tackled in the moment they receive it.
        let skilful = victim.dribble_timer > 0.0 && victim.dribble_move != Move::Burst;
        let near = pos.distance(victim.pos) < reach;
        let above = victim.is_sprinting && victim.has(Ability::Archangel);
        let contact = near && !skilful && !above && game.possession_grace <= 0.0;
        if contact {
            game.pressure += slide_hit(&game.players[i], game.players[i].slide_power);
            game.players[i].slide_timer = 0.0;
            if game.strain() >= zone {
                game.stats.teams[side.idx()].slides_won += 1;
                strikes::tackle(game, i, c, 1.0);
                win_ball(game, i, c);
            } else {
                // Not enough yet, but it knocked them off balance.
                strikes::tackle(game, i, c, 0.55);
                game.players[c].vel *= 0.3;
                game.players[c].hit_scale = 0.2;
                game.players[i].slide_cooldown = 0.60;
                game.players[i].stun_timer = 0.12;
                game.phrase("GOT A PIECE!", Some(i), pos, WHITE);
            }
        } else if game.players[i].slide_timer <= 0.0 {
            // Never got there: down for a moment, longer after a big lunge.
            let p = &mut game.players[i];
            let reckless = if p.has(Ability::Reckless) { 0.5 } else { 1.0 };
            p.stun_timer = MISSED_SLIDE_STUN * (1.0 + 0.6 * p.slide_power) * reckless;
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
    fn a_slide_wins_when_it_pushes_the_bar_into_the_tackle_zone() {
        for power in [0.0, 1.0] {
            for (offset, wins) in [(-6.0, false), (6.0, true)] {
                // The outcome must not depend on luck.
                for seed in 0..30 {
                    crate::luck::srand(seed);
                    let mut game = duel();
                    let needed = tackle_zone(&game.players[8]) * max_pressure(&game.players[0]);
                    let before = needed - slide_hit(&game.players[8], power) + offset;
                    game.pressure = before;
                    begin_slide(&mut game, 8, vec2(640.0, 400.0), power);
                    resolve_slides(&mut game, 0.01);
                    assert_eq!(game.ball.carrier == Some(8), wins);
                    // Even a slide that falls short is worth something.
                    assert!(wins || game.pressure > before + 20.0);
                }
            }
        }
    }

    #[test]
    fn a_slide_misses_a_player_in_the_middle_of_a_skill_move() {
        let mut game = duel();
        game.pressure = 95.0;
        assert!(crate::dribble::start(&mut game, 0, vec2(1.0, 0.0)));
        begin_slide(&mut game, 8, vec2(640.0, 400.0), 1.0);
        while game.players[8].slide_timer > 0.0 {
            resolve_slides(&mut game, 0.01);
        }
        assert!(game.ball.carrier == Some(0) && game.players[8].stun_timer > 0.0);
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
