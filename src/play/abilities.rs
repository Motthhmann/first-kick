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
    LongShot,
    JetSlide,
    Cactus,
    Slipstream,
    FoxInTheBox,
    Captain,
    CounterPunch,
    TargetMan,
    Cutout,
    HoneyTrap,
    Foghorn,
    TopBins,
    Finesse,
    ToePoke,
    // Quality 3
    Knuckleball,
    Phantom,
    BulletTime,
    Maestro,
    Bulldozer,
    Snowball,
    RushKeeper,
    RoboLeg,
    Wings,
    Vampire,
    Magnet,
    HotPotato,
    NineLives,
    Octopus,
    Portal,
    DeepFreeze,
    Comet,
    // Quality 4
    ChaosBall,
    HallOfMirrors,
    FrozenMoment,
    Puppeteer,
    WreckingBall,
    Avalanche,
    TotalFootball,
    Railgun,
    Archangel,
    VampireLord,
    BlackHole,
    Inferno,
    CatKing,
    Kraken,
    Wormhole,
    IceAge,
    Meteor,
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
        RoboLeg => (Railgun, 2, "score 2 full-power goals"),
        Wings => (Archangel, 4, "beat 4 defenders"),
        Vampire => (VampireLord, 5, "win 5 duels"),
        Magnet => (BlackHole, 5, "pick up 5 loose balls"),
        HotPotato => (Inferno, 8, "complete 8 passes"),
        NineLives => (CatKing, 6, "make 6 saves"),
        Octopus => (Kraken, 5, "slap away 5 shots with a tentacle"),
        Portal => (Wormhole, 2, "send 2 shots through the portal"),
        DeepFreeze => (IceAge, 4, "freeze 4 shots"),
        Comet => (Meteor, 2, "score 2 from far out"),
        _ => return None,
    };
    Some(Evolution { into, feats, task })
}

/// What a quality 4 ability used to be.
pub(crate) fn evolved_from(ability: Ability) -> Option<Ability> {
    let abilities = upgrades::CARDS.iter().filter_map(|c| c.ability);
    let mut from = abilities.filter(|a| evolution(*a).is_some_and(|e| e.into == ability));
    from.next()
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
        game.cue(Cue::Evolve);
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
        game.players[i].aura = aura(game, i);
    }
    pull_loose_ball(game, dt);
    gadgets::update(game, dt);
}

// How long a team is quicker after winning the ball, with Counter Punch.
const COUNTER_SECONDS: f32 = 3.0;

/// How much faster or slower the people around them make a player.
fn aura(game: &Game, i: usize) -> f32 {
    let p = &game.players[i];
    let attacking = game.ball.last_side == p.side;
    let mut share = 0.0;
    if attacking && p.has(Ability::CounterPunch) && game.since_turnover < COUNTER_SECONDS {
        share += 0.18;
    }
    let captain = game.ball.carrier.map(|c| &game.players[c]);
    if captain.is_some_and(|c| c.side == p.side && c.has(Ability::Captain)) {
        share += 0.10;
    }
    let hole = |o: &Player| o.side != p.side && o.has(Ability::BlackHole);
    let mut others = game.players.iter();
    if others.any(|o| hole(o) && o.pos.distance(p.pos) < 130.0) {
        share -= 0.25;
    }
    share
}

/// Magnet: a loose ball nearby rolls to them. Passes on their way to somebody and
/// shots are left alone.
fn pull_loose_ball(game: &mut Game, dt: f32) {
    let ball = &game.ball;
    if ball.carrier.is_some()
        || ball.is_shot
        || ball.flight > 0.0
        || ball.age < 0.3
        || ball.frozen > 0.0
    {
        return;
    }
    let reach = |p: &Player| p.pos.distance(ball.pos);
    let near = game
        .players
        .iter()
        .filter(|p| p.has(Ability::Magnet) && p.stun_timer <= 0.0 && reach(p) < 120.0)
        .filter(|p| {
            ball.aim_target
                .is_none_or(|t| game.players[t].side != p.side)
        })
        .min_by(|a, b| reach(a).total_cmp(&reach(b)));
    if let Some(p) = near {
        let pull = nrm(p.pos - ball.pos) * 260.0;
        game.ball.vel += (pull - game.ball.vel) * (4.0 * dt).min(1.0);
    }
}

/// Bank Shot: off a wall a shot comes back faster, turned toward the goal, and the keeper
/// has to read it all over again.
pub(crate) fn bank(game: &mut Game) {
    let ball = &mut game.ball;
    let goal = ai::target_goal(ball.last_side);
    let keeper = game.players[if ball.last_side == Side::Home { 9 } else { 4 }].pos;
    let corner = if keeper.y > goal.y { -1.0 } else { 1.0 };
    let to = goal + vec2(0.0, corner * (H * 0.15 - 34.0)) - ball.pos;
    if ball.vel.dot(to) <= 0.0 {
        return;
    }
    let turn = ball.vel.angle_between(to).clamp(-0.75, 0.75);
    ball.vel = Vec2::from_angle(turn).rotate(ball.vel) * 1.12;
    ball.rise = 0.0;
    ball.age = 0.0;
    ball.keeper_reacted = false;
    ball.keeper_checked = false;
}

/// A keeper with a life left claws the ball off the line instead of conceding.
pub(crate) fn claw_away(game: &mut Game, keeper: usize) -> bool {
    let k = &mut game.players[keeper];
    if k.lives == 0 {
        return false;
    }
    k.lives -= 1;
    let out = k.side.sign();
    k.pos = vec2(game.ball.pos.x + out * 26.0, game.ball.pos.y);
    k.vel = Vec2::ZERO;
    k.flash_timer = 0.15;
    let pos = k.pos;
    game.ball = Ball {
        pos: pos + vec2(out * 34.0, 0.0),
        vel: vec2(out * 430.0, if pos.y > H * 0.5 { 260.0 } else { -260.0 }),
        last_side: game.players[keeper].side,
        kicker: Some(keeper),
        kick_pos: pos,
        ..Default::default()
    };
    game.players[keeper].kick_timer = 0.25;
    let color = Color::from_rgba(255, 214, 140, 255);
    game.specialty_phrase("NOT TODAY!", Some(keeper), pos, color);
    game.spark_burst(pos, color, 16);
    game.cue(Cue::Save);
    true
}

/// Counts a save toward Nine Lives, and toward another life for the cat king.
pub(crate) fn on_save(game: &mut Game, keeper: usize) {
    add_feat(game, keeper, Ability::NineLives);
    let k = &mut game.players[keeper];
    k.saves_banked += 1;
    if k.has(Ability::CatKing) && k.saves_banked.is_multiple_of(4) {
        k.lives += 1;
        let pos = k.pos;
        game.rare_phrase("ONE MORE LIFE!", Some(keeper), pos, WHITE);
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

/// Snowball: each duel won adds speed until one is lost. Vampires drain the loser,
/// and a cactus hurts whoever takes the ball off them.
pub(crate) fn on_duel(game: &mut Game, winner: usize, loser: usize) {
    if game.players[winner].has(Ability::Vampire) {
        let lord = game.players[winner].has(Ability::VampireLord);
        let victim = &mut game.players[loser];
        let drunk = victim.stamina_now.min(45.0);
        victim.stamina_now -= drunk;
        let p = &mut game.players[winner];
        p.stamina_now = (p.stamina_now + 45.0).min(100.0);
        if lord {
            p.blood = (p.blood + 1.0).min(8.0);
        }
        add_feat(game, winner, Ability::Vampire);
    }
    if game.players[loser].has(Ability::Cactus) {
        game.players[winner].stun_timer = 0.45;
        let pos = game.players[winner].pos;
        let green = Color::from_rgba(160, 230, 140, 255);
        game.rare_phrase("SPIKY!", Some(winner), pos, green);
    }
    if game.players[winner].has(Ability::Snowball) {
        let p = &mut game.players[winner];
        p.snowball = (p.snowball + 1.0).min(8.0);
        add_feat(game, winner, Ability::Snowball);
    }
    let p = &mut game.players[loser];
    p.snowball *= if p.has(Ability::Avalanche) { 0.5 } else { 0.0 };
}
