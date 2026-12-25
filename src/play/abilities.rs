//! Abilities from upgrade cards that change how a player plays. Quality 3
//! abilities count a feat; completing it unlocks their quality 4 version.
use crate::ai::nrm;
use crate::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ability {
    // Quality 2
    GiveAndGo,
    BankShot,
    Nutmeg,
    Reckless,
    FirstTime,
    BigPunch,
    Quarterback,
    Airmail,
    OnAString,
    Interceptor,
    // Quality 3
    Knuckleball,
    Phantom,
    BulletTime,
    Maestro,
    Bulldozer,
    Snowball,
    RushKeeper,
    // Quality 4
    ChaosBall,
    HallOfMirrors,
    FrozenMoment,
    Puppeteer,
    WreckingBall,
    Avalanche,
    TotalFootball,
}

pub(crate) struct Evolution {
    pub(crate) into: Ability,
    pub(crate) feats: u32,
    pub(crate) task: &'static str,
}

pub(crate) fn evolution(ability: Ability) -> Option<Evolution> {
    use Ability::*;
    let (into, feats, task) = match ability {
        Knuckleball => (ChaosBall, 2, "score 2 knuckleballs"),
        Phantom => (HallOfMirrors, 4, "fool 4 defenders"),
        BulletTime => (FrozenMoment, 2, "score 2 in slow motion"),
        Maestro => (Puppeteer, 6, "complete 6 bent passes"),
        Bulldozer => (WreckingBall, 6, "flatten 6 opponents"),
        Snowball => (Avalanche, 5, "win 5 duels"),
        RushKeeper => (TotalFootball, 3, "complete 3 passes upfield"),
        _ => return None,
    };
    Some(Evolution { into, feats, task })
}

impl Player {
    pub(crate) fn has(&self, ability: Ability) -> bool {
        self.abilities.contains(&ability)
    }

    /// A finished feat whose quality 4 version has not been taken yet.
    pub(crate) fn ready_to_evolve(&self) -> Option<Ability> {
        self.feats.iter().find_map(|(ability, count)| {
            evolution(*ability)
                .filter(|e| *count >= e.feats && !self.has(e.into))
                .map(|e| e.into)
        })
    }
}

pub(crate) fn add_feat(game: &mut Game, i: usize, ability: Ability) {
    let p = &mut game.players[i];
    let Some(goal) = evolution(ability).filter(|e| p.has(ability) && !p.has(e.into)) else {
        return;
    };
    let count = match p.feats.iter_mut().find(|(a, _)| *a == ability) {
        Some((_, count)) => {
            *count += 1;
            *count
        }
        None => {
            p.feats.push((ability, 1));
            1
        }
    };
    if count == goal.feats && p.side == Side::Home {
        let (name, pos) = (p.name, p.pos);
        let gold = Color::from_rgba(255, 214, 102, 255);
        game.specialty_phrase("READY TO EVOLVE!", Some(i), pos, gold);
        game.toast(&format!("Give {name} your next upgrade to evolve it"));
    }
}

/// A copy of a player left behind by Phantom. Computer defenders press it.
pub(crate) struct Decoy {
    pub(crate) player: usize,
    pub(crate) pos: Vec2,
    vel: Vec2,
    pub(crate) life: f32,
}

pub(crate) const DECOY_LIFE: f32 = 0.8;

/// Called when a player bursts in `direction`.
pub(crate) fn on_burst(game: &mut Game, i: usize, direction: Vec2) {
    let p = &game.players[i];
    let (side, pos) = (p.side, p.pos);
    if p.has(Ability::Nutmeg) {
        game.players[i].nutmeg_open = true;
    }
    if !game.players[i].has(Ability::Phantom) {
        return;
    }
    let angles: &[f32] = if game.players[i].has(Ability::HallOfMirrors) {
        &[1.2, -1.2, 2.8]
    } else {
        &[if direction.y > 0.0 { -1.3 } else { 1.3 }]
    };
    for angle in angles {
        let heading = Vec2::from_angle(*angle).rotate(direction);
        game.decoys.push(Decoy {
            player: i,
            pos,
            vel: heading * 210.0,
            life: DECOY_LIFE,
        });
    }
    let fooled = game
        .players
        .iter()
        .any(|p| p.side != side && !p.keeper && p.pos.distance(pos) < 130.0);
    if fooled {
        add_feat(game, i, Ability::Phantom);
    }
}

/// Speed of match time while a Bullet Time player charges a kick.
pub(crate) fn match_speed(game: &mut Game, real_dt: f32) -> f32 {
    let Some(c) = game.ball.carrier.filter(|_| game.aim && !game.paused) else {
        return 1.0;
    };
    let p = &mut game.players[c];
    if !p.has(Ability::BulletTime) || p.stamina_now <= 1.0 {
        return 1.0;
    }
    p.stamina_now = (p.stamina_now - 30.0 * real_dt).max(0.0);
    0.35
}

pub(crate) fn update_abilities(game: &mut Game, dt: f32) {
    for decoy in &mut game.decoys {
        decoy.life -= dt;
        decoy.pos = ai::clamp_pitch(decoy.pos + decoy.vel * dt, PLAYER_R);
    }
    game.decoys.retain(|d| d.life > 0.0);
    for i in 0..10 {
        nutmeg(game, i);
        bulldoze(game, i);
        carry_knock(game, i, dt);
    }
}

fn opponents_within(game: &Game, i: usize, range: f32) -> Vec<usize> {
    let me = &game.players[i];
    (0..10)
        .filter(|j| {
            let p = &game.players[*j];
            p.side != me.side && !p.keeper && p.stun_timer <= 0.0 && p.pos.distance(me.pos) < range
        })
        .collect()
}

fn nutmeg(game: &mut Game, i: usize) {
    if !game.players[i].nutmeg_open {
        return;
    }
    if game.players[i].dribble_timer > 0.0 {
        if let Some(victim) = opponents_within(game, i, 64.0).first() {
            game.players[*victim].stun_timer = 0.60;
            game.players[i].nutmeg_open = false;
            let pos = game.players[i].pos;
            game.rare_phrase(
                "NUTMEG!",
                Some(i),
                pos,
                Color::from_rgba(196, 255, 174, 255),
            );
        }
    } else {
        game.players[i].nutmeg_open = false;
        if game.ball.carrier == Some(i) {
            game.pressure += 20.0;
        }
    }
}

fn bulldoze(game: &mut Game, i: usize) {
    let p = &game.players[i];
    if !p.has(Ability::Bulldozer) || !p.is_sprinting || p.stun_timer > 0.0 {
        return;
    }
    let direction = nrm(p.vel);
    for victim in opponents_within(game, i, PLAYER_R * 2.0 + 8.0) {
        // Taking the ball itself is still a duel.
        if game.ball.carrier == Some(victim) {
            continue;
        }
        let wrecking = game.players[i].has(Ability::WreckingBall);
        let v = &mut game.players[victim];
        v.stun_timer = 0.75;
        v.knock = direction * if wrecking { 420.0 } else { 180.0 };
        v.knock_spreads = wrecking;
        let pos = v.pos;
        game.players[i].stamina_now = (game.players[i].stamina_now - 8.0).max(0.0);
        game.phrase("OUT THE WAY!", Some(i), pos, WHITE);
        add_feat(game, i, Ability::Bulldozer);
    }
}

fn carry_knock(game: &mut Game, i: usize, dt: f32) {
    let p = &mut game.players[i];
    if p.knock.length() < 30.0 {
        p.knock = Vec2::ZERO;
        p.knock_spreads = false;
        return;
    }
    p.pos = ai::clamp_pitch(p.pos + p.knock * dt, PLAYER_R);
    p.knock *= (1.0 - 3.5 * dt).clamp(0.0, 1.0);
    if !p.knock_spreads {
        return;
    }
    let (side, pos) = (p.side, p.pos);
    for other in game.players.iter_mut() {
        let touching = other.pos.distance(pos) < PLAYER_R * 2.0 + 8.0;
        if other.side == side && !other.keeper && other.stun_timer <= 0.0 && touching {
            other.stun_timer = 0.60;
        }
    }
}

/// Snowball: each duel won adds speed until one is lost.
pub(crate) fn on_duel(game: &mut Game, winner: usize, loser: usize) {
    if game.players[winner].has(Ability::Snowball) {
        let p = &mut game.players[winner];
        p.snowball = (p.snowball + 1.0).min(8.0);
        add_feat(game, winner, Ability::Snowball);
    }
    let p = &mut game.players[loser];
    p.snowball *= if p.has(Ability::Avalanche) { 0.5 } else { 0.0 };
}
