//! After a goal: a moment on the pitch while the scorers dance, then a scene picked at
//! random. After the final whistle: a scene for the win or the defeat. The scenes are in
//! `goal_scenes`, `concede_scenes` and `endings`.
use crate::ai::{clamp_pitch, nrm};
use crate::gadget_art::{draw_cup, draw_trophy};
use crate::pen::{mix, placed};
use crate::render::{draw_effects, draw_portrait, side_color};
use crate::shouts::{Mood, pick};
use crate::squad::archetype;
use crate::stage::*;
use crate::ui::{ACCENT, BASE, INK, TEXT, Ui, cover, draw_centered, fade, text_width};
use crate::*;
use std::f32::consts::{PI, TAU};

// Real seconds, whatever the match speed is.
const CARD_IN: f32 = 1.35;
const CARD_OUT: f32 = 5.35;
pub(crate) const LENGTH: f32 = 5.75;
const BAND: f32 = 216.0;

/// The four pools a scene can come from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pool {
    Goal,
    Concede,
    Win,
    Loss,
}

/// How to draw a scene, and when something in it lands, for the sound.
pub(crate) type Scene = (fn(&Show), f32);

fn scenes(pool: Pool) -> &'static [Scene] {
    match pool {
        Pool::Goal => goal_scenes::ALL,
        Pool::Concede => concede_scenes::ALL,
        Pool::Win => endings::WINS,
        Pool::Loss => endings::LOSSES,
    }
}

// Which scenes of a pool can come up. All of them, until some have to be unlocked.
fn open(pool: Pool) -> Vec<usize> {
    (0..scenes(pool).len()).collect()
}

/// What was picked for the scene that is on, and what came up lately.
#[derive(Default)]
pub(crate) struct Party {
    pub(crate) scene: usize,
    pub(crate) dance: usize,
    pub(crate) formation: usize,
    pub(crate) lines: Vec<String>,
    /// Real seconds since the scene after the final whistle began, while it is on.
    pub(crate) ending: Option<f32>,
    last_scenes: [Vec<usize>; 4],
    last_dances: Vec<usize>,
    heard: Vec<&'static str>,
}

fn pool_for(scored: Side) -> Pool {
    if scored == Side::Home {
        Pool::Goal
    } else {
        Pool::Concede
    }
}

// One of `from` that was not among the last picks.
fn fresh(from: &[usize], last: &mut Vec<usize>) -> usize {
    let new: Vec<usize> = from.iter().copied().filter(|n| !last.contains(n)).collect();
    let from = if new.is_empty() { from } else { &new };
    let picked = from[gen_range(0, from.len())];
    last.push(picked);
    // Half of the pool has to come up before one returns.
    if last.len() > (from.len() + last.len() - 1) / 2 {
        last.remove(0);
    }
    picked
}

fn prepare(game: &mut Game, pool: Pool) {
    let name = star(game, pool).map_or("Nobody", |i| game.players[i].name);
    let party = &mut game.party;
    party.scene = fresh(&open(pool), &mut party.last_scenes[pool as usize]);
    let dances: Vec<usize> = (0..DANCES).collect();
    party.dance = fresh(&dances, &mut party.last_dances);
    party.formation = gen_range(0, SHAPES);
    party.lines.clear();
    if !game.settings.shouts {
        return;
    }
    for n in 0..5 {
        let mood = match pool {
            Pool::Goal if n % 2 == 1 => Mood::Chant,
            Pool::Goal => Mood::Goal,
            Pool::Concede => Mood::Concede,
            Pool::Win if n % 2 == 1 => Mood::Chant,
            Pool::Win => Mood::Win,
            Pool::Loss => Mood::Loss,
        };
        party.lines.push(pick(mood, name, &mut party.heard));
    }
}

// Who a scene is about.
fn star(game: &Game, pool: Pool) -> Option<usize> {
    if matches!(pool, Pool::Win | Pool::Loss) {
        let rated = |i: &usize| record::rating_of(game, *i);
        return (0..5).max_by(|a, b| rated(a).total_cmp(&rated(b)));
    }
    game.last_goal.map(|(who, _)| who).or(game.ball.kicker)
}

/// The ball has just gone in for `side`.
pub(crate) fn begin(game: &mut Game, side: Side) {
    game.phase = Phase::GoalCelebration;
    game.celebration_timer = LENGTH;
    game.cue(Cue::Net);
    game.cue(if side == Side::Home {
        Cue::Cheer
    } else {
        Cue::Groan
    });
    let pool = pool_for(side);
    prepare(game, pool);
    // What they shout on the pitch before the scene comes in.
    let name = star(game, pool).map_or("Nobody", |i| game.players[i].name);
    let gold = Color::from_rgba(255, 241, 174, 255);
    let blue = Color::from_rgba(170, 196, 214, 255);
    let first = if side == Side::Home { 0 } else { 5 };
    for (n, i) in [first, first + 2, (first + 6) % 10, first + 3]
        .into_iter()
        .enumerate()
    {
        let glad = game.players[i].side == side;
        let (mood, color) = if glad {
            (Mood::Goal, gold)
        } else {
            (Mood::Concede, blue)
        };
        let text = pick(mood, name, &mut game.party.heard);
        let at = game.players[i].pos;
        game.add_phrase(
            &text,
            Some(i),
            at,
            color,
            PhraseRarity::Common,
            n as f32 * 0.22,
        );
    }
}

/// How many scenes there are after a goal, after conceding, after winning and after losing.
#[cfg(test)]
pub(crate) fn counts() -> [usize; 4] {
    [Pool::Goal, Pool::Concede, Pool::Win, Pool::Loss].map(|pool| scenes(pool).len())
}

/// Puts on one scene for show. The match is not touched, apart from where everybody is.
pub(crate) fn rehearse(game: &mut Game, pool: Pool, scene: usize) {
    game.autoplay = false;
    match pool {
        Pool::Goal | Pool::Concede => {
            let side = if pool == Pool::Goal {
                Side::Home
            } else {
                Side::Away
            };
            let first = 5 * side.idx();
            game.last_goal = Some((first, Some(first + 1)));
            game.kick_side = side.other();
            game.next_phase = Phase::Playing;
            game.ball.carrier = None;
            begin(game, side);
        }
        Pool::Win | Pool::Loss => {
            let won = pool == Pool::Win;
            game.winner = Some(if won { Side::Home } else { Side::Away });
            game.phase = Phase::FullTime;
            begin_ending(game);
        }
    }
    game.party.scene = scene;
}

/// The match is over: a scene before the table.
pub(crate) fn begin_ending(game: &mut Game) {
    if game.autoplay {
        return;
    }
    let won = game.winner == Some(Side::Home);
    let (pool, cue) = if won {
        (Pool::Win, Cue::Cheer)
    } else {
        (Pool::Loss, Cue::Groan)
    };
    prepare(game, pool);
    game.party.ending = Some(0.0);
    game.cue(Cue::Swoosh);
    game.cue(cue);
}

fn age(game: &Game) -> f32 {
    LENGTH - game.celebration_timer
}

const SHAPES: usize = 5;

// Where the nth teammate dances, seen from the scorer.
fn place(formation: usize, n: usize, inward: f32, now: f32) -> Vec2 {
    let k = n as f32;
    match formation {
        // Round the scorer, turning.
        0 => Vec2::from_angle(TAU * k / 4.0 + now * 0.5) * vec2(105.0, 80.0),
        // A chain behind them, winding.
        1 => vec2(
            inward * 40.0 * (k + 1.0),
            (now * 4.0 - k * 0.9).sin() * 14.0,
        ),
        // Everybody on top of them.
        2 => Vec2::from_angle(TAU * k / 4.0 + 0.7) * vec2(52.0, 44.0),
        // Two on either side, for the cameras.
        3 => vec2([-55.0, 55.0, -110.0, 110.0][n % 4], -k * 3.0),
        // A half circle behind them.
        _ => Vec2::from_angle(PI * (1.0 + (k + 0.5) / 4.0)) * vec2(120.0, 84.0),
    }
}

/// The scoring team runs to its scorer and dances round them. The others stand there.
pub(crate) fn update(game: &mut Game, dt: f32) {
    let scene = scenes(pool_for(game.kick_side.other()))[game.party.scene];
    let before = age(game);
    game.celebration_timer -= dt / game.settings.tempo();
    let now = age(game);
    for (at, cue) in [
        (CARD_IN - 0.10, Cue::Swoosh),
        (CARD_IN + scene.1, Cue::Slam),
    ] {
        if before < at && now >= at {
            game.cue(cue);
        }
    }
    let side = game.kick_side.other();
    let goal = W * 0.5 + side.sign() * W * 0.5;
    let star = game.last_goal.map(|(scorer, _)| scorer);
    // By the corner that the leaning name card leaves in view.
    let party = vec2(
        goal - side.sign() * 230.0,
        H * 0.5 + side.sign() * (H * 0.5 - 170.0),
    );
    let mut rank = 0;
    for i in 0..game.players.len() {
        let p = &mut game.players[i];
        if p.side != side {
            p.vel *= (1.0 - 5.0 * dt).max(0.0);
            continue;
        }
        let spot = if Some(i) == star {
            party
        } else {
            rank += 1;
            party + place(game.party.formation, rank - 1, -side.sign(), now)
        };
        let gap = spot - p.pos;
        let speed = (gap.length() * 5.0).min(430.0);
        p.vel = nrm(gap) * speed;
        p.pos = clamp_pitch(p.pos + p.vel * dt, PLAYER_R);
    }
}

/// What a player does on the spot during a celebration.
pub(crate) fn dance(game: &Game, i: usize) -> Option<Pose> {
    if game.phase != Phase::GoalCelebration {
        return None;
    }
    let p = &game.players[i];
    if p.side == game.kick_side {
        return Some(sad(game.party.dance + i, age(game), i));
    }
    let kind = game.party.dance + (game.party.dance % 2) * i * 5;
    Some(happy(kind, age(game), i))
}

fn goal_show(game: &Game, side: Side, t: f32, out: f32) -> Show<'_> {
    let color = side_color(game, side);
    let own = game.last_goal.is_none();
    let first = if side == Side::Home { 0 } else { 5 };
    let star = star(game, Pool::Goal).unwrap_or(first);
    let p = &game.players[star];
    let (small, below) = if own {
        ("Own goal", "Wrong end of the pitch".to_owned())
    } else {
        let small = match p.record.goals {
            2 => "Two for them today",
            3 => "Hat-trick",
            g if g > 3 => "Somebody stop them",
            _ if game.ball.header => "Headed in",
            _ => "Goal",
        };
        let kind = archetype(p.role).name;
        let below = match game.last_goal {
            Some((_, Some(a))) => format!("{kind}, set up by {}", game.players[a].name),
            _ => format!("{kind}, all alone"),
        };
        (small, below)
    };
    Show {
        game,
        t,
        out,
        color,
        deep: mix(color, Color::from_hex(0x0a1012), 0.62),
        star,
        mates: (0..5).filter(|i| *i != star).collect(),
        small: small.to_owned(),
        name: p.name.to_owned(),
        below,
        score: format!("{} - {}", game.score[0], game.score[1]),
        said: Default::default(),
    }
}

/// Draws over the pitch. A click, Enter or Space skips the rest.
pub(crate) fn show(ui: &Ui, game: &mut Game) {
    let age = age(game);
    let side = game.kick_side.other();
    if age < CARD_IN {
        if side == Side::Home {
            confetti(paper(side_color(game, side)), age, 90);
        }
        draw_effects(game);
        return;
    }
    let t = age - CARD_IN;
    let out = ((age - CARD_OUT) / (LENGTH - CARD_OUT)).clamp(0.0, 1.0);
    let s = goal_show(game, side, t, out);
    (scenes(pool_for(side))[game.party.scene].0)(&s);
    s.draw_bubbles();
    if out > 0.0 && game.party.scene != 0 {
        // The name card leaves by itself.
        cover(fade(BASE, out));
    }
    if game.settings.hints && t > 1.2 {
        hint("Click to go on", ((t - 1.2) * 3.0).min(1.0) * (1.0 - out));
    }
    let skip = is_key_pressed(KeyCode::Space) || ui.pressed || ui.enter;
    if skip && t > 0.5 && out <= 0.0 {
        game.celebration_timer = LENGTH - CARD_OUT;
    }
}

/// The scene after the final whistle. Returns true while it is on.
pub(crate) fn ending(ui: &mut Ui, game: &mut Game) -> bool {
    let Some(t) = game.party.ending else {
        return false;
    };
    let won = game.winner == Some(Side::Home);
    let champions = won && game.is_final();
    let side = if won { Side::Home } else { Side::Away };
    let color = side_color(game, side);
    let star = star(game, Pool::Win).unwrap_or(0);
    let [ours, theirs] = game.score;
    let s = Show {
        game,
        t,
        out: 0.0,
        color,
        deep: mix(color, Color::from_hex(0x0a1012), 0.62),
        star,
        mates: (0..5).filter(|i| *i != star).collect(),
        small: game.round(),
        name: game.opponent().name.to_owned(),
        below: String::new(),
        score: format!("{ours} - {theirs}"),
        said: Default::default(),
    };
    if champions {
        endings::champions(&s);
    } else {
        (scenes(if won { Pool::Win } else { Pool::Loss })[game.party.scene].0)(&s);
    }
    s.draw_bubbles();
    // The cup has to come up before anybody can click it away.
    let least = if champions { 3.0 } else { 0.8 };
    if t > least + 0.4 {
        hint("Click to go on", ((t - least - 0.4) * 3.0).min(1.0));
    }
    let next = t + get_frame_time().min(0.1);
    if t < 0.3 && next >= 0.3 {
        game.cue(Cue::Slam);
    }
    let skip = is_key_pressed(KeyCode::Space) || ui.pressed || ui.enter;
    if skip && t > least {
        game.party.ending = None;
        ui.reset();
    } else {
        game.party.ending = Some(next);
    }
    true
}

/// Both teams before the first kick, `share` going from 0 to 1.
pub(crate) fn versus(game: &Game, share: f32) {
    let t = share * INTRO;
    let gone = ((share - 0.88) / 0.12).clamp(0.0, 1.0).powi(2) * 1700.0;
    cover(fade(
        BASE,
        0.35 * (t * 5.0).min(1.0) * (1.0 - gone / 1700.0),
    ));
    let foe = game.opponent();
    let round = game.round();
    // The cup in the middle needs room.
    let gap = if game.is_final() { 100.0 } else { 112.0 };
    for (side, y, name, small) in [
        (
            Side::Home,
            288.0,
            game.team.as_str(),
            squad::FORMATIONS[game.formations[0]].name,
        ),
        (Side::Away, 470.0, foe.name, round.as_str()),
    ] {
        let way = side.sign();
        let since = if way > 0.0 { t } else { t - 0.18 };
        let x = -way * (1500.0 * (1.0 - ease(since / 0.45)) + gone);
        let color = side_color(game, side);
        let deep = mix(color, Color::from_hex(0x0a1012), 0.62);
        let strip = |grow: f32, ink: Color| {
            let (l, r) = (x - 1500.0, x + W + 1500.0);
            let tilt = 1500.0 * 0.06;
            let (a, b) = (y - 66.0 - grow, y + 66.0 + grow);
            quad(
                [
                    vec2(l, a + tilt),
                    vec2(r, a - tilt),
                    vec2(r, b - tilt),
                    vec2(l, b + tilt),
                ],
                ink,
            );
        };
        strip(11.0, INK);
        strip(5.0, color);
        strip(0.0, deep);
        let first = if way > 0.0 { 0 } else { 5 };
        let size = fit(name, 470.0, 68.0);
        // Names on the outside, faces toward the middle.
        if way > 0.0 {
            slanted(small, vec2(x + 74.0, y - 4.0), 24.0, mix(color, WHITE, 0.5));
            slanted(name, vec2(x + 60.0, y + 52.0), size, WHITE);
        } else {
            let left = x + W - 80.0 - text_width(name, size);
            slanted(name, vec2(left, y + 14.0), size, WHITE);
            let left = x + W - 74.0 - text_width(small, 24.0);
            slanted(small, vec2(left, y - 48.0), 24.0, mix(color, WHITE, 0.5));
        }
        for n in 0..5 {
            let pop = arrive((since - 0.30 - n as f32 * 0.07) / 0.3);
            if pop <= 0.0 {
                continue;
            }
            let at = if way > 0.0 {
                x + W - 90.0 - n as f32 * gap
            } else {
                x + 90.0 + n as f32 * gap
            };
            let rise = (at - W * 0.5) * -0.06;
            let hop = (t * 6.0 + n as f32).sin().abs() * 5.0;
            draw_portrait(
                &game.players[first + n],
                vec2(at, y + 6.0 + rise - hop),
                33.0 * pop,
            );
        }
    }
    let pop = arrive((t - 0.55) / 0.25);
    if pop > 0.0 && gone <= 0.0 {
        let at = vec2(W * 0.5, 379.0);
        if game.is_final() {
            // What it is all about.
            spikes(at, Vec2::splat(122.0 * pop), 15, 0.80, t * 0.4, INK);
            spikes(at, Vec2::splat(112.0 * pop), 15, 0.80, t * 0.4, ACCENT);
            let league = game.season.as_ref().map(|s| s.league);
            let prize = match league {
                None => {
                    draw_cup(at, 176.0 * pop, WHITE);
                    "the Moth Cup"
                }
                Some(n) => {
                    draw_trophy(league, at, 176.0 * pop, WHITE);
                    worlds::LEAGUES[n].trophy
                }
            };
            let line = format!("One match from {prize}");
            poster(
                &line,
                vec2(W * 0.5, 652.0),
                44.0 * pop.max(0.1),
                ACCENT,
                INK,
            );
        } else {
            spikes(at, Vec2::splat(74.0 * pop), 11, 0.76, t * 0.4, INK);
            spikes(at, Vec2::splat(64.0 * pop), 11, 0.76, t * 0.4, WHITE);
            draw_centered("vs", at.x, at.y + 16.0, 52.0 * pop.max(0.1), INK);
        }
    }
}

/// The name card that crashes in across the screen. A sad one hangs from its last nail.
pub(crate) fn name_card(s: &Show, sad: bool) {
    let lean = if sad {
        // The other nail gives way.
        let since = s.t - 0.95;
        if since > 0.0 {
            0.15 * (1.0 - (-3.2 * since).exp() * (since * 9.0).cos())
        } else {
            0.0
        }
    } else {
        -0.13
    };
    cover(fade(BASE, 0.42 * (s.t * 5.0).min(1.0) * (1.0 - s.out)));
    if sad {
        rain(s.t, 110, fade(Color::from_hex(0x9fc4dd), 0.45 * s.seen()));
    } else {
        confetti(paper(s.color), s.t + CARD_IN, 90);
    }
    // Everything on the band is drawn in its own leaning space, 0, 0 in the middle.
    let middle = vec2(W * 0.5, H * 0.52) + shake(s.t - 0.24, 9.0);
    placed(middle, lean, Vec2::ONE, || band(s, sad, lean));
    if !sad {
        flash(s.t - 0.22, 0.55);
    }
}

fn band(s: &Show, sad: bool, lean: f32) {
    const FAR: f32 = 1100.0;
    let (t, leaving) = (s.t, s.out);
    let color = if sad {
        mix(s.color, GRAY, 0.45)
    } else {
        s.color
    };
    // Sweeps in from the right and leaves to the left.
    let front = FAR - (t / 0.20).min(1.0) * FAR * 2.0;
    let back = FAR - leaving * leaving * FAR * 2.0;
    let half = BAND * 0.5;
    let strip = |top: f32, bottom: f32, ink: Color| {
        let (l, r) = (front, back);
        quad(
            [vec2(l, top), vec2(r, top), vec2(r, bottom), vec2(l, bottom)],
            ink,
        );
    };
    strip(-half - 22.0, half + 22.0, INK);
    strip(-half - 12.0, half + 12.0, color);
    strip(-half, half, mix(color, Color::from_hex(0x0a1012), 0.62));
    // Speed lines, all rushing the same way.
    let rush = if sad { 0.12 } else { 1.0 };
    for n in 0..34 {
        let y = -half + 4.0 + (BAND - 14.0) * chance(n, 0.6);
        let long = 160.0 + 420.0 * chance(n, 0.2);
        let speed = (1500.0 + 1900.0 * chance(n, 0.8)) * rush;
        let x = FAR - (t * speed + chance(n, 0.4) * 2600.0) % 2800.0;
        let (l, r) = (x.max(front), (x + long).min(back));
        if r > l {
            let thick = 2.0 + 5.0 * chance(n, 0.1);
            let light = mix(color, WHITE, 0.35);
            let shown = 0.16 + 0.22 * chance(n, 0.9);
            draw_rectangle(l, y, r - l, thick, fade(light, shown));
        }
    }
    let gone = leaving * leaving * 2400.0;
    // The scorer comes from the right, their name from the left.
    let slide = arrive((t - 0.10) / 0.42);
    let drift = if sad { 0.0 } else { t * 7.0 };
    let face = vec2(1000.0 - 1310.0 * slide - drift - gone, -26.0);
    // Copies that have not quite caught up.
    for echo in (1..4).rev() {
        let lag = (1.0 - slide).abs() * 210.0 * echo as f32;
        if lag > 6.0 {
            let shade = fade(color, 0.30 / echo as f32);
            disc(face.x + lag, face.y, 118.0 - echo as f32 * 14.0, shade);
        }
    }
    let own_goal = s.game.last_goal.is_none();
    let turn = if own_goal { 0.35 } else { -lean };
    let pop = 1.0 + 0.10 * (1.0 - ((t - 0.3) / 0.25).clamp(0.0, 1.0));
    let still = Pose {
        shift: Vec2::ZERO,
        lean: turn,
        stretch: Vec2::splat(pop),
    };
    figure(s.player(s.star), face, 112.0, still);
    let words = arrive((t - 0.20) / 0.38);
    let x = -1500.0 + 1355.0 * words + drift - gone;
    let size = fit(&s.name, 700.0, 168.0);
    let above = 52.0 - size * 0.72 - 12.0;
    let soft = mix(color, WHITE, 0.45);
    slanted(&s.small, vec2(x + 28.0, above), 34.0, soft);
    slanted(&s.name, vec2(x + 6.0, 52.0 + 6.0), size, INK);
    slanted(&s.name, vec2(x, 52.0), size, WHITE);
    slanted(&s.below, vec2(x - 10.0, 94.0), 28.0, TEXT);
    // The score rides on the band's lower edge.
    let width = text_width(&s.score, 54.0) + 56.0;
    let left = 620.0 - width - 90.0 + 900.0 * (1.0 - arrive((t - 0.34) / 0.35)) - gone;
    let (top, low) = (half - 26.0, half + 44.0);
    quad(
        [
            vec2(left + 14.0, top),
            vec2(left + width + 14.0, top),
            vec2(left + width, low),
            vec2(left, low),
        ],
        WHITE,
    );
    slanted(&s.score, vec2(left + 32.0, low - 15.0), 54.0, INK);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_celebration_takes_the_same_time_at_any_speed_and_gathers_the_team() {
        for speed in 0..settings::SPEEDS.len() {
            for formation in 0..SHAPES {
                let mut game = Game::new();
                game.settings.speed = speed;
                game.kick_side = Side::Away;
                game.last_goal = Some((0, Some(1)));
                game.players[0].pos = vec2(1100.0, 300.0);
                begin(&mut game, Side::Home);
                game.party.formation = formation;
                let mut seconds = 0.0;
                while game.celebration_timer > 0.0 {
                    let dt = game.settings.tempo() / 60.0;
                    update(&mut game, dt);
                    seconds += 1.0 / 60.0;
                }
                assert!((seconds - LENGTH).abs() < 0.05);
                for i in 1..5 {
                    let gap = game.players[i].pos.distance(game.players[0].pos);
                    assert!((36.0..170.0).contains(&gap), "{formation}: {gap}");
                }
                assert!(game.cues.contains(&Cue::Slam));
            }
        }
    }

    #[test]
    fn scenes_vary_and_every_one_comes_up() {
        assert_eq!(goal_scenes::ALL.len(), 10);
        assert_eq!(concede_scenes::ALL.len(), 10);
        let mut game = Game::new();
        for pool in [Pool::Goal, Pool::Concede, Pool::Win, Pool::Loss] {
            let mut seen = vec![0; scenes(pool).len()];
            let mut last = usize::MAX;
            for _ in 0..200 {
                prepare(&mut game, pool);
                assert_ne!(game.party.scene, last, "{pool:?} twice in a row");
                last = game.party.scene;
                seen[last] += 1;
                assert_eq!(game.party.lines.len(), 5);
            }
            assert!(seen.iter().all(|n| *n > 0), "{pool:?}: {seen:?}");
        }
    }

    #[test]
    fn a_match_ends_with_a_scene_unless_nobody_is_playing() {
        for autoplay in [false, true] {
            let mut game = Game::new();
            game.autoplay = autoplay;
            game.winner = Some(Side::Home);
            begin_ending(&mut game);
            assert_eq!(game.party.ending.is_some(), !autoplay);
        }
    }
}
