//! Headers. A high pass is out of reach until it has come down far enough; from there on
//! whoever gets up to it first can head it on, at goal or out of danger.
use crate::ai::{nearest_opponent_to, nrm, open_angle, target_goal, threat};
use crate::passing::{pass_safety, pass_speed};
use crate::*;

/// Share of its flight after which a high pass can be headed.
pub(crate) const LOW_ENOUGH: f32 = 0.70;
// The furthest anybody heads at goal from.
const RANGE: f32 = 270.0;
// With an opponent this close, a high ball is not brought down in peace.
const CROWDED: f32 = 125.0;

/// How far away the ball can be from somebody who jumps for it.
pub(crate) fn reach(p: &Player) -> f32 {
    PLAYER_R + BALL_R + 4.0 + p.stats.physique * 1.3 + p.spring * 14.0
}

enum Header {
    Kick(Kick),
    // Just get rid of it, that way.
    Clear(Vec2),
}

/// A kick turned into a header: strength decides how hard it is, not the feet.
fn with_the_head(p: &Player, kick: Kick) -> Kick {
    let hard = 1.0 + p.spring * 0.35;
    let speed = if kick.shot {
        (470.0 + p.stats.physique * 30.0 + p.stats.shot * 10.0) * hard
    } else {
        kick.speed.min(420.0 + p.stats.physique * 14.0) * hard.min(1.1)
    };
    Kick {
        speed,
        bow: 0.0,
        full_power: false,
        aerial: false,
        rise: 0.0,
        header: true,
        ..kick
    }
}

fn scoring_chance(p: &Player, at: Vec2) -> bool {
    p.may_shoot() && at.distance(target_goal(p.side)) < RANGE && open_angle(p.side, at) > 0.30
}

/// Will this player go up for the high pass that is on its way, instead of waiting for it
/// to land? Then they have to meet it earlier.
pub(crate) fn goes_up(game: &Game, i: usize) -> bool {
    let (p, ball) = (&game.players[i], &game.ball);
    if !game.autoplay && i == game.selected {
        return game.heading.is_some();
    }
    let lands = ball.landing().map_or(ball.pos, |(left, _)| {
        ball.pos + ball.vel.normalize_or_zero() * left
    });
    // Waiting for it with somebody close by means losing it.
    let crowded = nearest_opponent_to(game, p.side, lands) < CROWDED;
    !p.keeper && (p.side != ball.last_side || crowded || scoring_chance(p, lands))
}

// Weaker players jump too early now and then. It is settled once for every ball.
fn times_it_right(game: &Game, i: usize) -> bool {
    let p = &game.players[i];
    let luck = (game.ball.kick_pos.x * 7.3 + game.ball.kick_pos.y * 3.7 + i as f32 * 2.1).sin();
    let skill = &game.skill[p.side.idx()];
    luck.abs() < 0.45 + 0.45 * skill.defence.max(skill.attack) + 0.03 * p.stats.iq
}

// What a computer player would do with the ball at their head right now, if anything.
fn plan(game: &Game, i: usize) -> Option<Header> {
    let p = &game.players[i];
    if !goes_up(game, i) && nearest_opponent_to(game, p.side, p.pos) > CROWDED {
        // Nobody near: bringing it down is better.
        return None;
    }
    if !times_it_right(game, i) {
        return None;
    }
    if scoring_chance(p, p.pos) {
        let goal = target_goal(p.side);
        let keeper = game.players[if p.side == Side::Home { 9 } else { 4 }].pos;
        let corner = if keeper.y > goal.y { -1.0 } else { 1.0 };
        let to = goal + vec2(0.0, corner * (H * 0.15 - 28.0));
        return Some(Header::Kick(with_the_head(p, Kick::shot(to, 0.0))));
    }
    let here = threat(p.side, p.pos);
    let theirs = game.ball.last_side != p.side;
    let mates = (0..10).filter(|j| {
        let r = &game.players[*j];
        let gap = r.pos.distance(p.pos);
        *j != i && r.side == p.side && !r.keeper && r.stun_timer <= 0.0 && gap > 60.0 && gap < 330.0
    });
    let rated = mates.map(|j| {
        let to = game.players[j].pos + game.players[j].vel * 0.25;
        let speed = pass_speed(p, p.pos.distance(to), 220.0);
        let safe = pass_safety(game, i, j, to, 0.0, speed);
        (j, to, speed, safe, safe + 1.5 * (threat(p.side, to) - here))
    });
    let best = rated
        .filter(|(_, _, _, safe, _)| *safe > 0.55)
        .max_by(|a, b| a.4.total_cmp(&b.4));
    match best {
        Some((mate, to, speed, _, value)) if theirs || value > 0.5 => {
            let kick = Kick {
                receiver: Some(mate),
                ..Kick::along(to, speed)
            };
            Some(Header::Kick(with_the_head(p, kick)))
        }
        // Up the pitch and out to the nearer side.
        _ if theirs => {
            let wide = if p.pos.y > H * 0.5 { 0.6 } else { -0.6 };
            Some(Header::Clear(nrm(vec2(p.side.sign(), wide))))
        }
        _ => None,
    }
}

/// Lets whoever gets highest have the ball. Returns true if somebody headed it.
pub(crate) fn contest(game: &mut Game) -> bool {
    if !game.ball.can_be_headed() {
        return false;
    }
    let ball = game.ball.pos;
    // How far they still are from being beaten to it.
    let spare = |p: &Player| reach(p) - p.pos.distance(ball);
    let mut best: Option<(usize, Header)> = None;
    for (i, p) in game.players.iter().enumerate() {
        let busy = p.stun_timer > 0.0 || p.kick_timer > 0.0 || p.slide_timer > 0.0;
        if busy || spare(p) < 0.0 || (p.keeper && keeper::in_own_box(p.side, p.pos)) {
            continue;
        }
        if best
            .as_ref()
            .is_some_and(|(b, _)| spare(&game.players[*b]) >= spare(p))
        {
            continue;
        }
        let header = if !game.autoplay && i == game.selected {
            let kick = game
                .heading
                .and_then(|to| controls::kick_toward(game, i, to));
            kick.map(|k| Header::Kick(with_the_head(p, k)))
        } else {
            plan(game, i)
        };
        if let Some(header) = header {
            best = Some((i, header));
        }
    }
    let Some((i, header)) = best else {
        return false;
    };
    let pos = game.players[i].pos;
    // The pass has arrived, or has been cut out.
    game.set_possession(i);
    game.players[i].record.headers += 1;
    rules::happened(game, i, rules::Event::Header);
    game.players[i].jump_timer = JUMP_SECONDS;
    game.heading = None;
    let words = match header {
        Header::Kick(kick) => {
            let shot = kick.shot;
            if !game.autoplay
                && i == game.selected
                && let Some(mate) = kick.receiver.filter(|r| game.playable(*r))
            {
                game.selected = mate;
            }
            game.strike(i, kick);
            if shot { "HEADER!" } else { "FLICK ON!" }
        }
        Header::Clear(way) => {
            let speed = 430.0 + game.players[i].stats.physique * 22.0;
            keeper::deflect(game, i, pos + way * (PLAYER_R + BALL_R), way, speed);
            game.cue(Cue::Pass);
            "HEAD IT AWAY!"
        }
    };
    game.phrase(words, Some(i), pos, WHITE);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    // Your number 0 hits it high to `to`; everybody not named stands out of the way.
    fn high_ball(to: Vec2, others: &[(usize, Vec2)]) -> Game {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        game.autoplay = true;
        for (i, p) in game.players.iter_mut().enumerate().take(9).skip(1) {
            p.pos = vec2(60.0 + i as f32 * 30.0, 750.0);
            p.stun_timer = 9.0;
        }
        for (i, pos) in others {
            game.players[*i].pos = *pos;
            game.players[*i].stun_timer = 0.0;
        }
        game.players[0].pos = vec2(500.0, 150.0);
        game.ball.carrier = Some(0);
        let kick = Kick {
            aerial: true,
            ..Kick::along(to, 600.0)
        };
        game.kick(0, kick);
        game
    }

    fn play(game: &mut Game, mut each: impl FnMut(&Game)) {
        for _ in 0..90 {
            gameplay::update_game(game, Vec2::ZERO, false, 0.011);
            each(game);
        }
    }

    #[test]
    fn a_high_ball_can_only_be_headed_once_it_has_come_down() {
        let mut headed = 0;
        for seed in 0..40 {
            crate::luck::srand(seed);
            let to = vec2(700.0 + seed as f32 * 6.0, 560.0);
            // One of them stands right below the highest part of its flight.
            let half = vec2(500.0, 150.0).lerp(to, 0.5);
            let near = vec2(500.0, 150.0).lerp(to, 0.82);
            let mut game = high_ball(to, &[(5, half), (8, near)]);
            let (from, flight) = (game.ball.kick_pos, game.ball.flight);
            let mut last = 0.0;
            play(&mut game, |game| {
                let done: u32 = game.players.iter().map(|p| p.record.headers).sum();
                if done == 0 {
                    last = from.distance(game.ball.pos) / flight;
                }
            });
            let done: u32 = game.players[5..].iter().map(|p| p.record.headers).sum();
            if done > 0 {
                headed += 1;
                assert!(last > LOW_ENOUGH - 0.05, "headed after {last:.2}");
            }
        }
        assert!(headed > 20, "only {headed} of 40 were headed away");
    }

    #[test]
    fn you_head_the_ball_by_holding_the_button_and_only_then() {
        for holding in [true, false] {
            crate::luck::srand(3);
            let to = vec2(1080.0, 400.0);
            let mut game = high_ball(to, &[(1, to)]);
            game.autoplay = false;
            game.selected = 1;
            for _ in 0..90 {
                if holding && game.ball.flying().is_some() {
                    game.heading = Some(vec2(W - 32.0, H * 0.5 + 80.0));
                }
                gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
            }
            let you = &game.players[1].record;
            assert_eq!(you.headers, holding as u32);
            assert_eq!(you.shots, holding as u32);
        }
    }
}
