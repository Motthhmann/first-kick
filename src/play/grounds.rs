//! What the grounds do to a match: puddles, waves, trains, wind and worse. Everything here
//! treats both teams the same.
use crate::ai::nrm;
use crate::worlds::{Kind, WORLDS, World};
use crate::*;
use std::cell::Cell;

thread_local! {
    // What the ball rolls on, and how high balls fly, in the match that is being worked on.
    // Planning a pass needs to know it in a dozen places.
    static DRAG: Cell<f32> = const { Cell::new(1.0) };
    static HANG: Cell<f32> = const { Cell::new(1.0) };
}

/// How quickly a ball slows down here, where 1 is grass.
pub(crate) fn drag() -> f32 {
    DRAG.get()
}

/// How long a high ball stays up here.
pub(crate) fn hang() -> f32 {
    HANG.get()
}

/// Tells everything that plans ahead which ground this match is on.
pub(crate) fn enter(game: &Game) {
    let world = game.ground.world();
    DRAG.set(world.drag);
    HANG.set(world.hang);
}

/// Something round on the pitch.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spot {
    pub(crate) pos: Vec2,
    pub(crate) r: f32,
    /// Seconds until it goes off, or since then if negative. Only vents use it.
    pub(crate) fuse: f32,
}

#[derive(Clone, Default)]
pub(crate) struct Ground {
    /// Position in `WORLDS`.
    pub(crate) place: usize,
    pub(crate) time: f32,
    pub(crate) spots: Vec<Spot>,
    /// Pushes a loose ball, in pixels per second squared.
    pub(crate) wind: Vec2,
    /// Seconds until the train is on the pitch. Negative while it passes.
    pub(crate) train: f32,
    /// How far the wave has come in, from 0 to 1, and from which side.
    pub(crate) wave: f32,
    pub(crate) wave_side: f32,
    // Seconds until the next thing happens.
    pub(crate) next: f32,
}

/// Half the width of the track, and how long a train is.
pub(crate) const TRACK: f32 = 34.0;
pub(crate) const TRAIN_LENGTH: f32 = 620.0;
const TRAIN_SPEED: f32 = 1150.0;
/// Seconds the lamps flash before it comes.
pub(crate) const TRAIN_WARNING: f32 = 2.6;
/// How far up the beach a wave gets.
pub(crate) const WAVE_REACH: f32 = 190.0;
/// Seconds a vent glows before it blows, and how long the smoke stays.
pub(crate) const VENT_WARNING: f32 = 1.7;
pub(crate) const VENT_SMOKE: f32 = 1.0;
/// How far from the centre the bumpers ride.
const ROUNDABOUT: f32 = 172.0;

impl Ground {
    pub(crate) fn at(place: usize) -> Self {
        let mut ground = Self {
            place,
            next: 5.0,
            train: 12.0,
            wave_side: 1.0,
            ..Self::default()
        };
        let mut spot = |x: f32, y: f32, r: f32| {
            ground.spots.push(Spot {
                pos: vec2(W * x, H * y),
                r,
                fuse: 0.0,
            });
        };
        match WORLDS[place].kind {
            Kind::Alley => {
                spot(0.30, 0.24, 58.0);
                spot(0.70, 0.76, 58.0);
                spot(0.52, 0.86, 44.0);
            }
            Kind::Allotments => {
                spot(0.27, 0.72, 66.0);
                spot(0.40, 0.20, 60.0);
                spot(0.60, 0.80, 60.0);
                spot(0.73, 0.28, 66.0);
            }
            Kind::Fairground => {
                for _ in 0..4 {
                    spot(0.5, 0.5, 21.0);
                }
            }
            _ => {}
        }
        ground.ride();
        ground
    }

    pub(crate) fn world(&self) -> &'static World {
        static ALL: [World; 10] = WORLDS;
        &ALL[self.place]
    }

    // Puts the bumpers where the roundabout has taken them.
    fn ride(&mut self) {
        if self.world().kind != Kind::Fairground {
            return;
        }
        for (n, spot) in self.spots.iter_mut().enumerate() {
            let turn = self.time * 0.35 + (n as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
            spot.pos = vec2(W, H) * 0.5 + Vec2::from_angle(turn) * ROUNDABOUT;
        }
    }

    /// Where the front of the train is, while one passes.
    pub(crate) fn train_front(&self) -> Option<f32> {
        let gone = -self.train * TRAIN_SPEED;
        (self.train <= 0.0 && gone < H + TRAIN_LENGTH).then_some(gone)
    }

    /// Whether this place is under water right now.
    pub(crate) fn is_wet(&self, pos: Vec2) -> bool {
        let from_edge = if self.wave_side > 0.0 {
            H - 34.0 - pos.y
        } else {
            pos.y - 34.0
        };
        self.wave > 0.0 && from_edge < WAVE_REACH * self.wave
    }
}

/// Moves everything on and lets it do its work. Called once a frame during play.
pub(crate) fn update(game: &mut Game, dt: f32) {
    enter(game);
    game.ground.time += dt;
    game.ground.next -= dt;
    let world = game.ground.world();
    for p in &mut game.players {
        p.footing = world.footing;
        p.mire = 1.0;
    }
    match world.kind {
        Kind::Park | Kind::Frost | Kind::Moon => {}
        Kind::Alley => puddles(game),
        Kind::Allotments => beds(game, dt),
        Kind::Sands => waves(game, dt),
        Kind::RailYard => railway(game, dt),
        Kind::Fairground => bumpers(game),
        Kind::Rooftops => wind(game, dt),
        Kind::Crater => vents(game, dt),
    }
}

/// Ready for a new kick-off: nothing dangerous right away.
pub(crate) fn calm(game: &mut Game) {
    let g = &mut game.ground;
    g.next = g.next.max(3.0);
    if g.train_front().is_some() || g.train < 4.0 {
        g.train = 6.0;
    }
    g.wave = 0.0;
    if g.world().kind == Kind::Crater {
        g.spots.clear();
    }
}

fn loose_ball(game: &Game) -> bool {
    game.ball.carrier.is_none() && game.ball.flying().is_none_or(|share| share > 0.95)
}

fn puddles(game: &mut Game) {
    for p in &mut game.players {
        if game
            .ground
            .spots
            .iter()
            .any(|s| s.pos.distance(p.pos) < s.r)
        {
            p.footing = 0.22;
        }
    }
}

fn beds(game: &mut Game, dt: f32) {
    let in_one = |pos: Vec2| {
        let beds = &game.ground.spots;
        beds.iter()
            .any(|s| ((pos - s.pos) / vec2(1.35, 0.8)).length() < s.r)
    };
    let slow: Vec<bool> = game.players.iter().map(|p| in_one(p.pos)).collect();
    let stuck = loose_ball(game) && !game.ball.is_shot && in_one(game.ball.pos);
    for (p, slow) in game.players.iter_mut().zip(slow) {
        if slow {
            p.mire = 0.66;
        }
    }
    if stuck {
        game.ball.vel *= 1.0 - 1.8 * dt;
    }
}

fn waves(game: &mut Game, dt: f32) {
    let g = &mut game.ground;
    // In, a moment of nothing, and out again.
    const TAKES: f32 = 5.0;
    if g.next <= 0.0 {
        if g.next <= -TAKES {
            g.next = gen_range(7.0, 12.0);
            g.wave = 0.0;
            g.wave_side = if gen_range(0, 2) == 0 { 1.0 } else { -1.0 };
        } else {
            let share = -g.next / TAKES;
            g.wave = (share * std::f32::consts::PI).sin().max(0.0).sqrt();
        }
    }
    let out = -g.wave_side;
    let leaving = g.next < -TAKES * 0.5;
    let wet: Vec<bool> = game
        .players
        .iter()
        .map(|p| game.ground.is_wet(p.pos))
        .collect();
    for (p, wet) in game.players.iter_mut().zip(wet) {
        if wet {
            p.mire = 0.72;
        }
    }
    if loose_ball(game) && !game.ball.is_shot && game.ground.is_wet(game.ball.pos) {
        // It comes in with the water and goes out with it.
        let pull = if leaving { -out } else { out };
        game.ball.vel += vec2(0.0, pull * 260.0 * dt);
        game.ball.vel *= 1.0 - 0.8 * dt;
    }
}

fn railway(game: &mut Game, dt: f32) {
    let middle = W * 0.5;
    game.ground.train -= dt;
    let on_track = |x: f32, r: f32| (x - middle).abs() < TRACK + r;
    let left = game.ground.train;
    if left > 0.0 && left < TRAIN_WARNING {
        if left + dt >= TRAIN_WARNING {
            game.cue(Cue::Whistle);
            game.toast("Train coming: get off the line");
        }
        // Computer players look both ways.
        let yours = (!game.autoplay).then_some(game.selected);
        for (i, p) in game.players.iter_mut().enumerate() {
            if Some(i) != yours && left < 1.1 && on_track(p.pos.x, PLAYER_R + 8.0) {
                let way = if p.pos.x >= middle { 1.0 } else { -1.0 };
                p.pos.x += way * 190.0 * dt;
            }
        }
    }
    let Some(front) = game.ground.train_front() else {
        if left < 0.0 {
            game.ground.train = gen_range(13.0, 19.0);
        }
        return;
    };
    let under = |y: f32| y < front && y > front - TRAIN_LENGTH;
    let mut hit = Vec::new();
    for (i, p) in game.players.iter_mut().enumerate() {
        if on_track(p.pos.x, PLAYER_R * 0.8) && under(p.pos.y) {
            let way = if p.pos.x >= middle { 1.0 } else { -1.0 };
            p.pos.x = middle + way * (TRACK + PLAYER_R);
            p.vel = vec2(way * 420.0, 120.0);
            if p.stun_timer <= 0.0 {
                p.stun_timer = 0.8;
                hit.push((i, p.pos));
            }
        }
    }
    for (i, pos) in hit {
        if game.ball.carrier == Some(i) {
            drop_ball(game, i);
        }
        game.shake = game.shake.max(0.25);
        game.spark_burst(pos, WHITE, 10);
        game.cue(Cue::Block);
    }
    // The wagons are a wall.
    if game.ball.carrier.is_none() && on_track(game.ball.pos.x, BALL_R) && under(game.ball.pos.y) {
        let way = if game.ball.vel.x > 0.0 { -1.0 } else { 1.0 };
        game.ball.pos.x = middle + way * (TRACK + BALL_R + 1.0);
        let speed = (game.ball.vel.length() * 0.8).max(260.0);
        game.ball.vel = nrm(vec2(way, 0.35)) * speed;
        turned_away(game);
        game.cue(Cue::Wall);
    }
}

// The ball no longer goes where somebody wanted it to.
fn turned_away(game: &mut Game) {
    let ball = &mut game.ball;
    ball.bend_to = None;
    ball.wobble = false;
    ball.is_shot = false;
    ball.rise = 0.0;
    ball.aim_target = None;
    ball.flight = 0.0;
}

fn drop_ball(game: &mut Game, i: usize) {
    let p = &game.players[i];
    let (pos, vel, side) = (p.pos, p.vel, p.side);
    game.ball = Ball {
        pos,
        vel: vel * 0.7,
        last_side: side,
        kick_pos: pos,
        ..Default::default()
    };
    game.aim = false;
}

fn bumpers(game: &mut Game) {
    game.ground.ride();
    let spots = game.ground.spots.clone();
    for spot in &spots {
        for p in &mut game.players {
            let gap = p.pos - spot.pos;
            let room = spot.r + PLAYER_R;
            if gap.length() < room {
                let way = nrm(gap);
                p.pos = spot.pos + way * room;
                p.vel += way * (260.0 - p.vel.dot(way)).max(0.0);
            }
        }
        let gap = game.ball.pos - spot.pos;
        let low = loose_ball(game) && game.ball.height() < 30.0;
        if low && gap.length() < spot.r + BALL_R {
            let way = nrm(gap);
            let vel = game.ball.vel;
            let speed = (vel.length() * 1.1).clamp(330.0, 900.0);
            let mirrored = vel - way * (2.0 * vel.dot(way)).min(0.0);
            game.ball.pos = spot.pos + way * (spot.r + BALL_R + 1.0);
            game.ball.vel = nrm(mirrored + way * 60.0) * speed;
            let was_shot = game.ball.is_shot;
            turned_away(game);
            // Off a bumper and in still counts as having a go.
            game.ball.is_shot = was_shot;
            game.spark_burst(spot.pos, Color::from_hex(0xffd666), 8);
            game.cue(Cue::Wall);
        }
    }
}

fn wind(game: &mut Game, dt: f32) {
    if game.ground.next <= 0.0 {
        game.ground.next = gen_range(6.0, 10.0);
        let angle = gen_range(0.0, std::f32::consts::TAU);
        game.ground.wind = Vec2::from_angle(angle) * gen_range(90.0, 210.0);
    }
    if game.ball.carrier.is_some() {
        return;
    }
    // Whatever is up in the air catches more of it.
    let share = if game.ball.is_shot {
        0.35
    } else if game.ball.flying().is_some() || game.ball.height() > 0.0 {
        1.0
    } else {
        0.6
    };
    game.ball.vel += game.ground.wind * share * dt;
}

fn vents(game: &mut Game, dt: f32) {
    if game.ground.next <= 0.0 {
        game.ground.next = gen_range(1.8, 3.4);
        // Often close to the ball, never under a goal.
        let near = gen_range(0, 100) < 55;
        let pos = if near {
            game.ball.pos + vec2(gen_range(-150.0, 150.0), gen_range(-150.0, 150.0))
        } else {
            vec2(gen_range(0.2, 0.8) * W, gen_range(0.12, 0.88) * H)
        };
        let pos = vec2(
            pos.x.clamp(W * 0.17, W * 0.83),
            pos.y.clamp(H * 0.12, H * 0.88),
        );
        game.ground.spots.push(Spot {
            pos,
            r: gen_range(44.0, 58.0),
            fuse: VENT_WARNING,
        });
    }
    let yours = (!game.autoplay).then_some(game.selected);
    let mut blown = Vec::new();
    for spot in &mut game.ground.spots {
        let before = spot.fuse;
        spot.fuse -= dt;
        if before > 0.0 && spot.fuse <= 0.0 {
            blown.push(*spot);
        }
        // Computer players notice a little late, like most people.
        if spot.fuse > 0.0 && spot.fuse < 0.8 {
            for (i, p) in game.players.iter_mut().enumerate() {
                let gap = p.pos - spot.pos;
                if Some(i) != yours && !p.keeper && gap.length() < spot.r + 10.0 {
                    p.pos += nrm(gap) * 105.0 * dt;
                }
            }
        }
    }
    game.ground.spots.retain(|s| s.fuse > -VENT_SMOKE);
    for spot in blown {
        let caught: Vec<usize> = (0..game.players.len())
            .filter(|i| {
                let p = &game.players[*i];
                p.pos.distance(spot.pos) < spot.r + 4.0 && p.stun_timer <= 0.0 && !p.protected()
            })
            .collect();
        for i in caught {
            let p = &mut game.players[i];
            p.vel = nrm(p.pos - spot.pos) * 260.0;
            p.stun_timer = 0.7;
            if game.ball.carrier == Some(i) {
                drop_ball(game, i);
            }
        }
        let gap = game.ball.pos - spot.pos;
        if game.ball.carrier.is_none() && gap.length() < spot.r + BALL_R {
            game.ball.vel = nrm(gap) * 520.0;
            turned_away(game);
        }
        game.shake = game.shake.max(0.18);
        game.spark_burst(spot.pos, Color::from_hex(0xff8a3c), 18);
        game.cue(Cue::Block);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(kind: Kind) -> Game {
        let mut game = Game::new();
        let place = WORLDS.iter().position(|w| w.kind == kind).unwrap();
        game.ground = Ground::at(place);
        game.kick_off();
        game.countdown = None;
        game.autoplay = true;
        game
    }

    #[test]
    fn a_match_can_be_played_on_every_ground() {
        for world in &WORLDS {
            let mut game = on(world.kind);
            let passed = |game: &Game| game.stats.teams.iter().map(|t| t.passes).sum::<u32>();
            let mut passes = 0;
            for _ in 0..6000 {
                gameplay::update_game(&mut game, Vec2::ZERO, false, 0.011);
                if game.phase == Phase::ChoosePlayer {
                    game.phase = Phase::Playing;
                    game.reset_kickoff(Side::Away);
                } else if game.phase == Phase::FullTime {
                    passes += passed(&game);
                    game.kick_off();
                    game.score = [0, 0];
                }
                let mut all = game.players.iter().map(|p| p.pos);
                assert!(game.ball.pos.is_finite() && all.all(|p| p.is_finite()));
            }
            passes += passed(&game);
            assert!(passes > 4, "{}: {passes}", world.name);
        }
        // What one match leaves behind must not follow the next one home.
        enter(&Game::new());
    }

    #[test]
    fn the_train_waits_for_nobody_but_warns_first() {
        let mut game = on(Kind::RailYard);
        game.autoplay = false;
        game.selected = 0;
        game.players[0].pos = vec2(W * 0.5, 400.0);
        game.players[5].pos = vec2(W * 0.5, 200.0);
        game.ground.train = TRAIN_WARNING + 0.01;
        for _ in 0..400 {
            railway(&mut game, 0.01);
        }
        assert!(game.players[0].stun_timer > 0.0, "you did not look");
        assert!(game.players[5].stun_timer <= 0.0, "they did");
        let gap = (game.players[0].pos.x - W * 0.5).abs();
        assert!(gap >= TRACK + PLAYER_R - 1.0);
    }

    #[test]
    fn ice_makes_turning_slow_and_passes_long() {
        let stop = |kind: Kind| {
            let mut game = on(kind);
            game.players[0].vel = vec2(250.0, 0.0);
            update(&mut game, 0.01);
            for _ in 0..10 {
                ai::steer(&mut game.players[0], Vec2::ZERO, 1500.0, 0.01);
            }
            game.players[0].vel.x
        };
        assert!(stop(Kind::Frost) > stop(Kind::Park) + 60.0);
        let far = |kind: Kind| {
            enter(&on(kind));
            passing::ball_time(600.0, 400.0)
        };
        assert!(far(Kind::Frost) < far(Kind::Sands));
        enter(&Game::new());
    }
}
