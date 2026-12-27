//! Active abilities: the ones on a key. Every player has room for one. It runs for a moment,
//! or does its thing at once, and then has to recover. Computer players use theirs when it
//! pays off, the clever ones better than the rest.
use crate::ai::{clamp_pitch, nrm, own_goal, target_goal};
use crate::duel::max_pressure;
use crate::luck::gen_range;
use crate::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Power {
    // One for every class.
    Overcharge,
    Vanish,
    DeadEye,
    SlowBurn,
    Turbo,
    Blink,
    Adrenaline,
    GroundPound,
    Barricade,
    Lasso,
    SecondSight,
    Shutter,
    FullStretch,
    Launch,
    // For anybody.
    RallyingCry,
    Speech,
    StuntDouble,
    Whistle,
    TimeOut,
    // Dragons.
    Roar,
    LightDash,
    DragonClaw,
}

#[cfg(test)]
pub(crate) const ALL: [Power; 22] = [
    Power::Overcharge,
    Power::Vanish,
    Power::DeadEye,
    Power::SlowBurn,
    Power::Turbo,
    Power::Blink,
    Power::Adrenaline,
    Power::GroundPound,
    Power::Barricade,
    Power::Lasso,
    Power::SecondSight,
    Power::Shutter,
    Power::FullStretch,
    Power::Launch,
    Power::RallyingCry,
    Power::Speech,
    Power::StuntDouble,
    Power::Whistle,
    Power::TimeOut,
    Power::Roar,
    Power::LightDash,
    Power::DragonClaw,
];

impl Power {
    /// Seconds until it can be used again, counted from when it is used.
    pub(crate) fn recharge(self) -> f32 {
        use Power::*;
        match self {
            LightDash => 7.0,
            Blink | DragonClaw => 10.0,
            StuntDouble => 12.0,
            Turbo | GroundPound | Lasso | Roar => 14.0,
            Overcharge | DeadEye | Barricade | Speech => 16.0,
            Vanish | Adrenaline | Launch => 18.0,
            SlowBurn | RallyingCry | SecondSight | FullStretch => 20.0,
            Whistle | TimeOut => 22.0,
            Shutter => 26.0,
        }
    }

    /// Seconds it stays on. Zero for those that are over at once.
    pub(crate) fn lasts(self) -> f32 {
        use Power::*;
        match self {
            Blink | GroundPound | Lasso | Launch | StuntDouble | Whistle => 0.0,
            LightDash => 1.5,
            SlowBurn | Shutter => 1.6,
            Turbo => 2.6,
            Vanish | FullStretch | Roar | DragonClaw => 3.0,
            DeadEye | SecondSight | TimeOut => 4.0,
            Overcharge | Adrenaline | Barricade | RallyingCry => 5.0,
            Speech => 6.0,
        }
    }

    /// Whether it goes where they look, not where they run.
    pub(crate) fn is_aimed(self) -> bool {
        matches!(self, Power::Barricade | Power::DragonClaw)
    }

    /// What is shouted when it goes off.
    fn shout(self) -> &'static str {
        use Power::*;
        match self {
            Overcharge => "CHARGED UP!",
            Vanish => "WHERE DID THEY GO?",
            DeadEye => "STEADY...",
            SlowBurn => "NO RUSH!",
            Turbo => "TURBO!",
            Blink => "BEHIND YOU!",
            Adrenaline => "SECOND LEGS!",
            GroundPound => "BOOM!",
            Barricade => "NO ENTRY!",
            Lasso => "COME HERE!",
            SecondSight => "I SEE EVERYTHING!",
            Shutter => "WE ARE CLOSED!",
            FullStretch => "ALL ARMS!",
            Launch => "GO LONG!",
            RallyingCry => "COME ON!",
            Speech => "LISTEN UP!",
            StuntDouble => "WHICH ONE?",
            Whistle => "PHWEEET!",
            TimeOut => "BREATHER!",
            Roar => "ROOOAR!",
            LightDash => "FLASH!",
            DragonClaw => "GOT YOU!",
        }
    }

    pub(crate) fn color(self) -> Color {
        use Power::*;
        Color::from_hex(match self {
            Overcharge | Turbo | DragonClaw => 0xb45cff,
            Vanish | StuntDouble | SlowBurn => 0x9fb6ff,
            DeadEye | Roar | GroundPound => 0xff8a4a,
            Blink | LightDash | SecondSight => 0xfff2b0,
            Adrenaline | RallyingCry | Speech => 0xffd666,
            Barricade | Lasso | Shutter => 0xe0b98f,
            _ => 0xc9f2ff,
        })
    }
}

/// A row of sandbags that stops the ball and whoever is on the other side.
pub(crate) struct Wall {
    pub(crate) pos: Vec2,
    /// Along the wall.
    pub(crate) along: Vec2,
    pub(crate) side: Side,
    pub(crate) life: f32,
}

pub(crate) const WALL_HALF: f32 = 60.0;

impl Player {
    pub(crate) fn using(&self, power: Power) -> bool {
        self.power == Some(power) && self.power_left > 0.0
    }

    /// How far their ability has recovered, from 0 to 1.
    pub(crate) fn recharged(&self) -> f32 {
        self.power.map_or(0.0, |power| {
            1.0 - (self.power_wait / power.recharge()).clamp(0.0, 1.0)
        })
    }
}

/// Uses the ability of player `i` if it is ready. Returns false if it was not, or if there
/// is nothing to use it on.
pub(crate) fn activate(game: &mut Game, i: usize) -> bool {
    let p = &game.players[i];
    let Some(power) = p.power else {
        return false;
    };
    if p.power_wait > 0.0 || p.stun_timer > 0.0 || p.iced > 0.0 || game.phase != Phase::Playing {
        return false;
    }
    let pos = p.pos;
    if !begin(game, i, power) {
        return false;
    }
    let p = &mut game.players[i];
    p.power_wait = power.recharge();
    p.power_left = power.lasts();
    p.flash_timer = 0.15;

    game.stats.teams[game.players[i].side.idx()].powers += 1;
    game.spark_burst(pos, power.color(), 16);
    game.rare_phrase(power.shout(), Some(i), pos, power.color());
    game.cue(Cue::Ability);
    true
}

// The way somebody is going, or looking when they stand still.
fn heading(p: &Player) -> Vec2 {
    if p.vel.length() > 40.0 {
        nrm(p.vel)
    } else {
        nrm(p.facing)
    }
}

fn rivals(game: &Game, i: usize, range: f32) -> Vec<usize> {
    let me = &game.players[i];
    let gap = |j: &usize| game.players[*j].pos.distance(me.pos);
    let mut near: Vec<usize> = (0..game.players.len())
        .filter(|j| {
            let p = &game.players[*j];
            p.side != me.side && !p.keeper && p.stun_timer <= 0.0 && gap(j) < range
        })
        .collect();
    near.sort_by(|a, b| gap(a).total_cmp(&gap(b)));
    near
}

fn begin(game: &mut Game, i: usize, power: Power) -> bool {
    use Power::*;
    let (side, pos) = (game.players[i].side, game.players[i].pos);
    let way = if power.is_aimed() {
        nrm(game.players[i].facing)
    } else {
        heading(&game.players[i])
    };
    let carrying = game.ball.carrier == Some(i);
    match power {
        Overcharge | DeadEye | SlowBurn | SecondSight | Shutter | FullStretch => {}
        Vanish => {
            // They go on looking where they last saw them.
            leave_copy(game, i, way * 60.0, 3.0);
        }
        Turbo => {
            game.players[i].free_sprint = power.lasts();
            if carrying {
                game.pressure *= 0.5;
            }
        }
        Blink => {
            leave_copy(game, i, way * 90.0, abilities::DECOY_LIFE);
            jump_to(game, i, pos + way * 150.0);
        }
        Adrenaline => game.players[i].stamina_now = 100.0,
        GroundPound => shove_away(game, i, 140.0, 0.9, 260.0),
        Barricade => {
            let at = clamp_pitch(pos + way * 46.0, 20.0);
            game.walls.push(Wall {
                pos: at,
                along: way.perp(),
                side,
                life: power.lasts(),
            });
        }
        Lasso => return lasso(game, i),
        Launch => return launch(game, i),
        RallyingCry | Speech | TimeOut => {
            for p in game.players.iter_mut().filter(|p| p.side == side) {
                p.stamina_now = (p.stamina_now + 40.0).min(100.0);
            }
        }
        StuntDouble => {
            for angle in [0.9_f32, -0.9] {
                leave_copy(game, i, Vec2::from_angle(angle).rotate(way) * 230.0, 1.6);
            }
            if carrying {
                game.pressure *= 0.4;
            }
        }
        Whistle => {
            for j in rivals(game, i, 250.0) {
                game.players[j].stun_timer = 0.9;
                game.players[j].vel = Vec2::ZERO;
            }
            game.cue(Cue::Whistle);
        }
        Roar => shove_away(game, i, 175.0, 0.6, 300.0),
        LightDash => {
            dragons::light(game, i, pos);
            jump_to(game, i, pos + way * 165.0);
            game.players[i].free_sprint = 0.6;
        }
        DragonClaw => return dragons::claw(game, i, way),
    }
    true
}

/// A copy that runs off. Computer defenders go for it.
fn leave_copy(game: &mut Game, i: usize, vel: Vec2, life: f32) {
    let pos = game.players[i].pos;
    game.decoys.push(abilities::Decoy {
        player: i,
        pos,
        vel,
        life,
    });
}

/// Puts somebody somewhere else in a blink, with a streak of light between.
pub(crate) fn jump_to(game: &mut Game, i: usize, to: Vec2) {
    let p = &mut game.players[i];
    let (from, to) = (p.pos, clamp_pitch(to, PLAYER_R + 2.0));
    // Nobody jumps into the goal with the ball.
    p.pos = to;
    p.gates.clear();
    p.dribble_timer = 0.0;
    if game.ball.carrier == Some(i) {
        game.pressure *= 0.25;
        game.possession_grace = game.possession_grace.max(0.30);
        game.grace_carrier = Some(i);
    }
    for n in 0..9 {
        let at = from.lerp(to, n as f32 / 8.0);
        game.particles.push(Particle {
            pos: at,
            vel: Vec2::ZERO,
            life: 0.18 + 0.03 * n as f32,
            duration: 0.42,
            color: Color::new(1.0, 0.96, 0.75, 0.55),
            radius: PLAYER_R * 0.7,
        });
    }
}

/// Knocks over everybody near, and the ball away from whoever had it.
fn shove_away(game: &mut Game, i: usize, range: f32, stun: f32, push: f32) {
    let (side, pos) = (game.players[i].side, game.players[i].pos);
    for j in rivals(game, i, range) {
        let away = nrm(game.players[j].pos - pos);
        let v = &mut game.players[j];
        if v.unmoved() {
            continue;
        }
        v.stun_timer = stun;
        v.knock = away * push;
        if game.ball.carrier == Some(j) {
            game.ball = Ball {
                pos: game.players[j].pos,
                // It drops on the side of whoever did it.
                vel: -away * 190.0 + away.perp() * gen_range(-70.0, 70.0),
                last_side: side.other(),
                ..Default::default()
            };
            game.players[j].record.lost += 1;
        }
    }
    dragons::show(game, dragons::Sight::Shock(range), pos, 0.0, 0.45);
    game.shake = game.shake.max(0.25);
}

// A loose ball comes flying. Somebody who has it is dragged along with it.
fn lasso(game: &mut Game, i: usize) -> bool {
    const LENGTH: f32 = 215.0;
    let (side, pos) = (game.players[i].side, game.players[i].pos);
    if game.ball.pos.distance(pos) > LENGTH {
        return false;
    }
    match game.ball.carrier {
        None if game.ball.is_shot || game.ball.frozen > 0.0 => return false,
        None => {
            game.set_possession(i);
        }
        Some(c) if game.players[c].side == side || game.players[c].protected() => return false,
        Some(c) => {
            let full = max_pressure(&game.players[c]);
            game.pressure += full * 0.55;
            game.players[c].knock = nrm(pos - game.players[c].pos) * 240.0;
            if game.pressure >= full {
                duel::win_ball(game, i, c);
            }
        }
    }
    let at = game.ball.pos;
    dragons::show(game, dragons::Sight::Rope(i), at, 0.0, 0.35);
    true
}

// Over everything to whoever is furthest up the pitch.
fn launch(game: &mut Game, i: usize) -> bool {
    if game.ball.carrier != Some(i) {
        return false;
    }
    let (side, pos) = (game.players[i].side, game.players[i].pos);
    let mates = (0..10).filter(|j| *j != i && game.players[*j].side == side);
    let forward = |j: &usize| game.players[*j].pos.x * side.sign();
    let Some(mate) = mates.max_by(|a, b| forward(a).total_cmp(&forward(b))) else {
        return false;
    };
    let to = game.players[mate].pos + vec2(side.sign() * 90.0, 0.0);
    let to = clamp_pitch(to, 60.0);
    let speed = passing::aerial_speed(&game.players[i], pos.distance(to)) * 1.35;
    game.kick(
        i,
        Kick {
            receiver: Some(mate),
            through: true,
            aerial: true,
            ..Kick::along(to, speed)
        },
    );
    game.players[mate].free_sprint = 1.8;
    if game.playable(mate) && !game.autoplay && side == Side::Home {
        game.selected = mate;
    }
    true
}

/// Counts everything down, lets walls do their work and computer players use theirs.
pub(crate) fn update(game: &mut Game, controlled: Option<usize>, dt: f32) {
    for i in 0..game.players.len() {
        let p = &mut game.players[i];
        let before = p.power_wait;
        p.power_left = (p.power_left - dt).max(0.0);
        p.power_wait = (p.power_wait - dt).max(0.0);
        if before > 0.0 && p.power_wait <= 0.0 && p.side == Side::Home && !game.autoplay {
            tell_ready(game, i);
        }
    }
    game.shake = (game.shake - dt).max(0.0);
    for wall in &mut game.walls {
        wall.life -= dt;
    }
    game.walls.retain(|w| w.life > 0.0);
    stop_at_walls(game);
    for i in 0..game.players.len() {
        let p = &game.players[i];
        if p.power.is_none() || p.power_wait > 0.0 || Some(i) == controlled {
            continue;
        }
        let yours = p.side == Side::Home && !game.autoplay;
        // Somebody else's ability is only used for them if that is what you want, and
        // never while they have the ball: that is about to be you.
        if yours && !p.keeper && (!game.settings.mates_use || game.ball.carrier == Some(i)) {
            continue;
        }
        if gen_range(0.0, 1.0) < eagerness(game, i) * dt {
            activate(game, i);
        }
    }
}

fn tell_ready(game: &mut Game, i: usize) {
    game.players[i].power_ready = 1.6;
    if game.settings.power_notes {
        let (name, power) = (game.players[i].name, game.players[i].power);
        let title = power.map_or("", title);
        game.ready_note = Some((format!("{title} is ready"), name, 2.2));
        game.cue(Cue::Ready);
    }
}

/// What the card is called that this ability comes from.
pub(crate) fn title(power: Power) -> &'static str {
    let card = cards::CARDS.iter().find(|c| c.power == Some(power));
    card.map_or("", |c| c.title)
}

// Pushes people out of a wall that is not theirs, and bounces the ball off it.
fn stop_at_walls(game: &mut Game) {
    const THICK: f32 = 13.0;
    for w in &game.walls {
        let across = w.along.perp();
        for p in game.players.iter_mut().filter(|p| p.side != w.side) {
            let from = p.pos - w.pos;
            let (a, b) = (from.dot(w.along), from.dot(across));
            let reach = PLAYER_R + THICK;
            if a.abs() < WALL_HALF + PLAYER_R * 0.5 && b.abs() < reach {
                let out = if b < 0.0 { -1.0 } else { 1.0 };
                p.pos = clamp_pitch(p.pos + across * (out * reach - b), PLAYER_R);
            }
        }
        let ball = &mut game.ball;
        let from = ball.pos - w.pos;
        let (a, b) = (from.dot(w.along), from.dot(across));
        let coming = ball.vel.dot(across) * b < 0.0;
        let over = ball.height() > OVER_HEADS || ball.flying().is_some_and(|s| s < 0.9);
        let theirs = ball.last_side != w.side;
        if ball.carrier.is_none()
            && theirs
            && coming
            && !over
            && !ball.piercing
            && a.abs() < WALL_HALF + BALL_R
            && b.abs() < THICK + BALL_R
        {
            ball.vel -= across * (1.7 * ball.vel.dot(across));
            ball.is_shot = false;
            ball.comet = false;
            ball.wobble = false;
            ball.prism = 0;
            ball.rise = 0.0;
            ball.bend_to = None;
            ball.aim_target = None;
            game.cues.push(Cue::Wall);
        }
    }
}

/// A goal with the shutter down: the ball comes straight back out.
pub(crate) fn shut_out(game: &mut Game, keeper: usize) -> bool {
    if !game.players[keeper].using(Power::Shutter) {
        return false;
    }
    let out = game.players[keeper].side.sign();
    let goal = own_goal(game.players[keeper].side);
    let speed = (game.ball.vel.length() * 0.6).clamp(220.0, 520.0);
    game.ball = Ball {
        pos: vec2(goal.x + out * (BALL_R + 6.0), game.ball.pos.y),
        vel: vec2(out, gen_range(-0.5, 0.5)) * speed,
        last_side: game.players[keeper].side,
        kick_pos: goal,
        ..Default::default()
    };
    game.players[keeper].record.saves += 1;
    let pos = game.ball.pos;
    game.phrase("CLANG!", Some(keeper), pos, WHITE);
    game.cue(Cue::Post);
    true
}

/// How likely a computer player is to use their ability in the next second. Clever ones
/// wait for the right moment, the others just press the button at some point.
fn eagerness(game: &Game, i: usize) -> f32 {
    let p = &game.players[i];
    let Some(power) = p.power else {
        return 0.0;
    };
    let wits = game.skill[p.side.idx()].cunning;
    let good = moment(game, i, power) as u8 as f32;
    good * (0.6 + 5.0 * wits) + 0.03 * (1.0 - wits)
}

// Whether this is what the ability is for.
fn moment(game: &Game, i: usize, power: Power) -> bool {
    use Power::*;
    let p = &game.players[i];
    let ball = &game.ball;
    let carrying = ball.carrier == Some(i);
    let goal = p.pos.distance(target_goal(p.side));
    let strain = if carrying { game.strain() } else { 0.0 };
    let ours = ball.last_side == p.side;
    let home = own_goal(p.side);
    let theirs = ball
        .carrier
        .filter(|c| game.players[*c].side != p.side && !game.players[*c].protected());
    let near = |range: f32| rivals(game, i, range).len();
    let carrier_near =
        |range: f32| theirs.is_some_and(|c| game.players[c].pos.distance(p.pos) < range);
    let shot_coming = ball.is_shot
        && ball.carrier.is_none()
        && ball.last_side != p.side
        && ball.vel.x * p.side.sign() < 0.0;
    let danger = shot_coming || theirs.is_some_and(|c| game.players[c].pos.distance(home) < 270.0);
    let tired = {
        let mates = game
            .players
            .iter()
            .filter(|m| m.side == p.side && !m.keeper);
        mates.map(|m| m.stamina_now).sum::<f32>() / 4.0
    };
    let way = nrm(target_goal(p.side) - p.pos);
    let blocked = |range: f32| mind::in_front(game, i, way).is_some_and(|(_, gap, _)| gap < range);
    match power {
        Overcharge => carrying && goal < 430.0 && !blocked(70.0),
        Vanish => carrying && strain > 0.30 || ours && !carrying && goal < 420.0,
        DeadEye => carrying && (230.0..540.0).contains(&goal),
        SlowBurn => carrying && (strain > 0.25 || goal < 300.0),
        Turbo => carrying && !blocked(170.0) && goal > 260.0,
        Blink => carrying && goal > 180.0 && (blocked(95.0) || strain > 0.45),
        Adrenaline => p.stamina_now < 45.0,
        GroundPound => carrier_near(115.0) || carrying && near(120.0) >= 2,
        Barricade => {
            let between = theirs.is_some_and(|c| {
                let c = game.players[c].pos;
                c.distance(home) > p.pos.distance(home) && nrm(c - p.pos).dot(nrm(p.facing)) > 0.6
            });
            carrier_near(210.0) && between && p.pos.distance(home) < W * 0.5
        }
        Lasso => {
            let loose = ball.carrier.is_none() && !ball.is_shot;
            let free = loose && ball.age > 0.25 && !ours && ball.pos.distance(p.pos) < 200.0;
            free || carrier_near(195.0) && game.strain() > 0.35
        }
        SecondSight | FullStretch => danger,
        Shutter => shot_coming && (ball.pos.x - home.x).abs() < 330.0,
        Launch => carrying,
        RallyingCry | Speech => tired < 65.0 || ours && goal < 420.0,
        TimeOut => tired < 60.0,
        StuntDouble => carrying && strain > 0.20,
        Whistle => carrying && near(200.0) >= 2 || carrier_near(230.0) && danger,
        Roar => near(150.0) >= 2 || carrier_near(140.0),
        LightDash => carrying && goal > 200.0 && (blocked(150.0) || strain > 0.35),
        DragonClaw => carrying && blocked(180.0) || carrier_near(180.0),
    }
}

/// Whether anybody holds time still, and for whom it goes on.
pub(crate) fn slows_time(game: &Game) -> bool {
    game.players.iter().any(|p| p.using(Power::SlowBurn))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duel_with(power: Power) -> Game {
        let mut game = Game::new();
        game.reset_kickoff(Side::Home);
        for (n, p) in game.players.iter_mut().enumerate() {
            if ![0, 4, 5, 9].contains(&n) {
                p.pos = vec2(90.0 + n as f32 * 30.0, 70.0);
            }
        }
        game.players[0].pos = vec2(600.0, 400.0);
        game.players[5].pos = vec2(680.0, 400.0);
        game.players[0].power = Some(power);
        game.ball.pos = vec2(620.0, 400.0);
        game.possession_grace = 0.0;
        game
    }

    #[test]
    fn every_ability_recovers_and_is_on_exactly_one_card() {
        for power in ALL {
            assert!(power.recharge() > power.lasts() + 4.0, "{power:?}");
            let cards = cards::CARDS.iter().filter(|c| c.power == Some(power));
            assert_eq!(cards.count(), 1, "{power:?}");
            let mut game = duel_with(power);
            assert!(
                activate(&mut game, 0) || matches!(power, Power::Lasso),
                "{power:?}"
            );
            // Not again until it is ready.
            game.players[0].power_wait = 3.0;
            assert!(!activate(&mut game, 0), "{power:?}");
            for _ in 0..400 {
                update(&mut game, Some(0), 0.011);
            }
            assert_eq!(game.players[0].power_wait, 0.0);
            assert!(game.players[0].power_ready > 0.0 && game.ready_note.is_some());
        }
    }

    #[test]
    fn a_ground_pound_takes_the_ball_off_somebody_and_a_barricade_stops_it() {
        let mut game = duel_with(Power::GroundPound);
        game.ball.carrier = Some(5);
        assert!(activate(&mut game, 0));
        assert!(game.ball.carrier.is_none() && game.players[5].stun_timer > 0.5);
        assert!(game.ball.vel.x < 0.0, "it comes to whoever did it");

        let mut game = duel_with(Power::Barricade);
        game.players[0].facing = vec2(1.0, 0.0);
        assert!(activate(&mut game, 0));
        game.ball = Ball {
            pos: vec2(665.0, 400.0),
            vel: vec2(-500.0, 0.0),
            last_side: Side::Away,
            is_shot: true,
            ..Default::default()
        };
        for _ in 0..12 {
            game.ball.pos += game.ball.vel * 0.011;
            update(&mut game, Some(0), 0.011);
        }
        assert!(game.ball.vel.x > 0.0 && !game.ball.is_shot);
    }

    #[test]
    fn a_shutter_keeps_a_goal_out() {
        let mut game = duel_with(Power::Turbo);
        game.players[9].power = Some(Power::Shutter);
        assert!(!shut_out(&mut game, 9));
        assert!(activate(&mut game, 9));
        assert!(shut_out(&mut game, 9) && game.ball.vel.x < 0.0);
    }

    #[test]
    fn clever_players_wait_for_the_right_moment() {
        let mut game = duel_with(Power::Overcharge);
        game.skill[0].cunning = 1.0;
        game.players[0].pos = vec2(200.0, 400.0);
        assert!(eagerness(&game, 0) < 0.05);
        game.players[0].pos = vec2(1000.0, 400.0);
        assert!(eagerness(&game, 0) > 4.0);
        game.skill[0].cunning = 0.0;
        assert!(eagerness(&game, 0) < 1.0);
    }
}
