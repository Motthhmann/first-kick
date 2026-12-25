mod abilities;
mod ai;
mod controls;
mod diagnostics;
mod dribble;
mod duel;
mod gameplay;
mod keeper;
mod passing;
mod render;
mod upgrades;
mod version;

use abilities::Ability;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

// The match always runs on this fixed-size pitch; the window only scales the picture.
const W: f32 = 1280.0;
const H: f32 = 800.0;
const PLAYER_R: f32 = 18.0;
const BALL_R: f32 = 10.5;
// Matches in a run. Losing any of them ends it.
const RUN_LENGTH: usize = 6;

// Scale and top-left offset that fit the whole pitch, centred, inside the window.
fn fit_pitch(window_w: f32, window_h: f32) -> (f32, Vec2) {
    let scale = (window_w / W).min(window_h / H);
    let offset = vec2(window_w - W * scale, window_h - H * scale) * 0.5;
    (scale, offset)
}

fn cursor_on_pitch() -> Vec2 {
    let (scale, offset) = fit_pitch(screen_width(), screen_height());
    (Vec2::from(mouse_position()) - offset) / scale
}

fn window_conf() -> Conf {
    Conf {
        window_title: format!("{}  |  First Kick", version::GAME_VERSION),
        window_width: W as i32,
        window_height: H as i32,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Home,
    Away,
}

impl Side {
    fn other(self) -> Self {
        if self == Side::Home {
            Side::Away
        } else {
            Side::Home
        }
    }
    // Direction of attack along x.
    fn sign(self) -> f32 {
        if self == Side::Home { 1.0 } else { -1.0 }
    }
    fn idx(self) -> usize {
        if self == Side::Home { 0 } else { 1 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Playing,
    GoalCelebration,
    ChoosePlayer,
    ChooseUpgrade,
    Finished,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlayerRole {
    Striker,
    Playmaker,
    Winger,
    Anchor,
    Keeper,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum QuickSwitchMode {
    Ball,
    Cursor,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum PhraseRarity {
    Common,
    Rare,
    Specialty,
}

#[derive(Clone, Copy)]
struct Stats {
    shot: f32,
    dribble: f32,
    pass: f32,
    tackle: f32,
    physique: f32,
    speed: f32,
    stamina: f32,
    vision: f32,
    iq: f32,
    composure: f32,
    dive: f32,
    hands: f32,
    height: f32,
    agility: f32,
    reaction: f32,
}

impl Stats {
    fn field() -> Self {
        Self {
            shot: 5.,
            dribble: 5.,
            pass: 5.,
            tackle: 5.,
            physique: 5.,
            speed: 5.,
            stamina: 5.,
            vision: 5.,
            iq: 5.,
            composure: 5.,
            dive: 1.,
            hands: 1.,
            height: 1.,
            agility: 1.,
            reaction: 1.,
        }
    }
    fn keeper() -> Self {
        Self {
            shot: 1.,
            dribble: 1.,
            pass: 5.,
            tackle: 3.,
            physique: 1.,
            speed: 1.,
            stamina: 5.,
            vision: 5.,
            iq: 5.,
            composure: 1.,
            dive: 5.,
            hands: 5.,
            height: 5.,
            agility: 5.,
            reaction: 5.,
        }
    }
}

struct Player {
    name: &'static str,
    number: usize,
    side: Side,
    keeper: bool,
    role: PlayerRole,
    pos: Vec2,
    move_target: Option<Vec2>,
    vel: Vec2,
    facing: Vec2,
    stats: Stats,
    stamina_now: f32,
    pass_curve: f32,
    pass_speed: f32,
    shot_curve: f32,
    shot_power: f32,
    control: f32,
    tackle_reach: f32,
    retention: f32,
    recovery: f32,
    slide_dir: Vec2,
    slide_timer: f32,
    slide_cooldown: f32,
    // How long the slide was charged, from 0 to 1.
    slide_power: f32,
    dribble_dir: Vec2,
    dribble_timer: f32,
    dribble_total: f32,
    dribble_move: dribble::Move,
    // Defenders still to go past, and on which side.
    gates: Vec<(usize, f32)>,
    dribble_cooldown: f32,
    flash_timer: f32,
    hit_scale: f32,
    decision_timer: f32,
    is_sprinting: bool,
    sprint_burst_timer: f32,
    sprint_cooldown: f32,
    talk_cooldown: f32,
    dribble_chain: u8,
    dribble_chain_timer: f32,
    kick_timer: f32,
    dive_dir: Vec2,
    dive_timer: f32,
    dive_cooldown: f32,
    upgrade_marks: Vec<UpgradeStat>,
    // Down after a missed slide or a lost duel.
    stun_timer: f32,
    // Chosen support position, kept for a moment so runs look deliberate.
    run_target: Vec2,
    run_timer: f32,
    // Opponent this defender is responsible for.
    mark: Option<usize>,
    abilities: Vec<Ability>,
    // Progress of quality 3 abilities toward their evolution.
    feats: Vec<(Ability, u32)>,
    // Duels won in a row with Snowball.
    snowball: f32,
    // Time left of a free, faster sprint.
    free_sprint: f32,
    nutmeg_open: bool,
    // Push from a Bulldozer, and whether it flattens teammates too.
    knock: Vec2,
    knock_spreads: bool,
}

impl Player {
    fn new(name: &'static str, number: usize, side: Side, keeper: bool, stats: Stats) -> Self {
        let role = if keeper {
            PlayerRole::Keeper
        } else {
            match name {
                "Striker" => PlayerRole::Striker,
                "Playmaker" => PlayerRole::Playmaker,
                "Winger" => PlayerRole::Winger,
                _ => PlayerRole::Anchor,
            }
        };
        Self {
            name,
            number,
            side,
            keeper,
            role,
            pos: Vec2::ZERO,
            move_target: None,
            vel: Vec2::ZERO,
            facing: if side == Side::Home {
                vec2(1., 0.)
            } else {
                vec2(-1., 0.)
            },
            stats,
            stamina_now: 100.,
            pass_curve: 0.,
            pass_speed: 0.,
            shot_curve: 0.,
            shot_power: 0.,
            control: 0.,
            tackle_reach: 0.,
            retention: 0.,
            recovery: 0.,
            slide_dir: Vec2::ZERO,
            slide_timer: 0.,
            slide_cooldown: 0.,
            slide_power: 0.,
            dribble_dir: Vec2::ZERO,
            dribble_timer: 0.,
            dribble_total: 0.,
            dribble_move: dribble::Move::Burst,
            gates: Vec::new(),
            dribble_cooldown: 0.,
            flash_timer: 0.,
            hit_scale: 0.,
            decision_timer: 0.,
            is_sprinting: false,
            sprint_burst_timer: 0.,
            sprint_cooldown: 0.,
            talk_cooldown: 0.,
            dribble_chain: 0,
            dribble_chain_timer: 0.,
            kick_timer: 0.,
            dive_dir: Vec2::ZERO,
            dive_timer: 0.,
            dive_cooldown: 0.,
            upgrade_marks: Vec::new(),
            stun_timer: 0.,
            run_target: Vec2::ZERO,
            run_timer: 0.,
            mark: None,
            abilities: Vec::new(),
            feats: Vec::new(),
            snowball: 0.,
            free_sprint: 0.,
            nutmeg_open: false,
            knock: Vec2::ZERO,
            knock_spreads: false,
        }
    }

    // 1.0 at an average stamina of 5; lower is better.
    fn fatigue(&self) -> f32 {
        1.4 - self.stats.stamina * 0.08
    }

    // The most this player can curl a kick, in radians. Zero without a curl upgrade.
    fn max_curl(&self, shot: bool) -> f32 {
        let degrees = if shot {
            self.shot_curve
        } else {
            let maestro = if self.has(Ability::Maestro) {
                25.0
            } else {
                0.0
            };
            self.pass_curve + maestro
        };
        degrees.min(60.0).to_radians()
    }

    // A keeper in their own box cannot be pressed or tackled.
    fn protected(&self) -> bool {
        self.keeper && keeper::in_own_box(self.side, self.pos)
    }

    // Extra shot pace from composure, zero at an average 5.
    fn composed_pace(&self) -> f32 {
        (self.stats.composure - 5.0) * 12.0
    }
}

struct Ball {
    pos: Vec2,
    vel: Vec2,
    carrier: Option<usize>,
    is_shot: bool,
    // A shot that already slipped past the keeper's fingertips.
    keeper_checked: bool,
    keeper_reacted: bool,
    last_side: Side,
    aim_target: Option<usize>,
    kicker: Option<usize>,
    kick_pos: Vec2,
    age: f32,
    // Where a curled kick is bending to.
    bend_to: Option<Vec2>,
    curled: bool,
    through: bool,
    is_cross: bool,
    // How far from the kick a high pass lands. Zero on the ground.
    flight: f32,
    // Where a knuckleball ends up after all its swerving.
    aim: Vec2,
    // The player asked for this pass, so they run to it whatever keys are held.
    called: bool,
    // Knuckleball, and whether the keeper falls for its fake twin.
    wobble: bool,
    fools_keeper: bool,
    slow_motion: bool,
    banks: bool,
}

impl Ball {
    // How far through its flight a high pass is, from 0 to 1. None on the ground.
    fn flying(&self) -> Option<f32> {
        let share = self.kick_pos.distance(self.pos) / self.flight.max(1.0);
        (self.carrier.is_none() && self.flight > 0.0).then_some(share.min(1.0))
    }

    // Distance and seconds until a high pass lands.
    fn landing(&self) -> Option<(f32, f32)> {
        let left = (1.0 - self.flying()?) * self.flight;
        Some((left, left / self.vel.length().max(1.0)))
    }
}

impl Default for Ball {
    fn default() -> Self {
        Self {
            pos: vec2(W, H) * 0.5,
            vel: Vec2::ZERO,
            carrier: None,
            is_shot: false,
            keeper_checked: false,
            keeper_reacted: false,
            last_side: Side::Home,
            aim_target: None,
            kicker: None,
            kick_pos: Vec2::ZERO,
            age: 0.,
            bend_to: None,
            curled: false,
            through: false,
            is_cross: false,
            flight: 0.,
            aim: Vec2::ZERO,
            called: false,
            wobble: false,
            fools_keeper: false,
            slow_motion: false,
            banks: false,
        }
    }
}

// How long a teammate has to answer a call for the ball.
const CALL_LIFE: f32 = 2.0;

struct Call {
    point: Vec2,
    life: f32,
}

struct FakeBall {
    pos: Vec2,
    vel: Vec2,
}

// One kick of the ball, aimed at a place on the pitch.
struct Kick {
    to: Vec2,
    speed: f32,
    // Angle the ball starts off the straight line before bending back to `to`.
    bow: f32,
    shot: bool,
    full_power: bool,
    receiver: Option<usize>,
    through: bool,
    // Over everyone's heads, landing at `to`.
    aerial: bool,
}

impl Kick {
    fn shot(to: Vec2, speed: f32) -> Self {
        Self {
            to,
            speed,
            bow: 0.,
            shot: true,
            full_power: false,
            receiver: None,
            through: false,
            aerial: false,
        }
    }

    fn pass(plan: &passing::PassPlan) -> Self {
        Self {
            to: plan.point,
            speed: plan.speed,
            bow: plan.bow,
            shot: false,
            full_power: false,
            receiver: Some(plan.receiver),
            through: plan.through,
            aerial: plan.aerial,
        }
    }
}

#[derive(Clone, Copy)]
enum UpgradeStat {
    Shot,
    Dribble,
    Pass,
    Tackle,
    Physique,
    Speed,
    Stamina,
    Vision,
    Composure,
    Dive,
    Hands,
    Height,
    Agility,
    Reaction,
}

struct FloatingPhrase {
    text: String,
    player: Option<usize>,
    pos: Vec2,
    life: f32,
    duration: f32,
    color: Color,
    rarity: PhraseRarity,
    delay: f32,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    duration: f32,
    color: Color,
    radius: f32,
}

struct Game {
    players: Vec<Player>,
    ball: Ball,
    selected: usize,
    formation: usize,
    score: [u8; 2],
    time_left: f32,
    overtime: bool,
    paused: bool,
    phase: Phase,
    cards: Vec<upgrades::Upgrade>,
    pending_target: Option<usize>,
    aim: bool,
    charge: f32,
    // Who the pass being aimed right now would go to.
    receiver: Option<usize>,
    // Where the player has asked a teammate to pass to.
    call: Option<Call>,
    // A pass is coming to the selected player, who runs to it alone until the
    // movement keys change from what they were at the kick.
    auto_run: Option<Vec2>,
    last_movement: Vec2,
    // Opponents hold their shape for this long after a goal kick.
    restart_timer: f32,
    // The key for a high pass is held.
    lofted: bool,
    // How far the selected player has charged a slide, from 0 to 1.
    tackle_charge: Option<f32>,
    popups: Vec<FloatingPhrase>,
    particles: Vec<Particle>,
    message: String,
    message_time: f32,
    kick_side: Side,
    winner: Option<Side>,
    celebration_timer: f32,
    next_phase: Phase,
    possession_grace: f32,
    grace_carrier: Option<usize>,
    possession_note: String,
    possession_note_timer: f32,
    quick_switch_mode: QuickSwitchMode,
    // Fill of the carrier's pressure bar.
    pressure: f32,
    hold_time: f32,
    corner_time: f32,
    weights: [ai::Weights; 2],
    skill: [ai::Skill; 2],
    // Both teams are played by the computer.
    autoplay: bool,
    stats: diagnostics::MatchStats,
    show_stats: bool,
    // Statistics of a match that just ended, waiting to be saved.
    finished: Option<diagnostics::MatchStats>,
    // Which match of the run this is, from 1.
    stage: usize,
    // The next cards are the better pick for winning a match.
    win_pick: bool,
    // Where the cursor was when aiming began; moving it from there curls the kick.
    aim_anchor: Vec2,
    // Below 1 while Bullet Time slows the match.
    match_speed: f32,
    decoys: Vec<abilities::Decoy>,
    fake_ball: Option<FakeBall>,
}

impl Game {
    fn new() -> Self {
        let mut players = vec![
            Player::new(
                "Striker",
                9,
                Side::Home,
                false,
                Stats {
                    shot: 7.,
                    dribble: 6.,
                    pass: 4.,
                    speed: 6.,
                    vision: 5.,
                    ..Stats::field()
                },
            ),
            Player::new(
                "Playmaker",
                10,
                Side::Home,
                false,
                Stats {
                    shot: 4.,
                    dribble: 6.,
                    pass: 7.,
                    speed: 6.,
                    vision: 7.,
                    iq: 7.,
                    ..Stats::field()
                },
            ),
            Player::new(
                "Winger",
                7,
                Side::Home,
                false,
                Stats {
                    shot: 5.,
                    dribble: 7.,
                    pass: 5.,
                    speed: 8.,
                    stamina: 7.,
                    vision: 6.,
                    ..Stats::field()
                },
            ),
            Player::new(
                "Anchor",
                4,
                Side::Home,
                false,
                Stats {
                    shot: 3.,
                    dribble: 4.,
                    pass: 5.,
                    tackle: 7.,
                    physique: 7.,
                    speed: 5.,
                    stamina: 7.,
                    iq: 7.,
                    ..Stats::field()
                },
            ),
            Player::new(
                "Keeper",
                1,
                Side::Home,
                true,
                Stats {
                    dive: 6.,
                    hands: 7.,
                    pass: 5.,
                    tackle: 3.,
                    height: 7.,
                    agility: 6.,
                    stamina: 7.,
                    vision: 6.,
                    iq: 6.,
                    reaction: 6.,
                    ..Stats::keeper()
                },
            ),
            Player::new(
                "Striker",
                9,
                Side::Away,
                false,
                Stats {
                    shot: 6.,
                    dribble: 6.,
                    pass: 4.,
                    speed: 6.,
                    ..Stats::field()
                },
            ),
            Player::new(
                "Playmaker",
                10,
                Side::Away,
                false,
                Stats {
                    shot: 4.,
                    dribble: 6.,
                    pass: 6.,
                    speed: 6.,
                    vision: 6.,
                    iq: 6.,
                    ..Stats::field()
                },
            ),
            Player::new(
                "Winger",
                7,
                Side::Away,
                false,
                Stats {
                    shot: 5.,
                    dribble: 6.,
                    pass: 5.,
                    speed: 7.,
                    stamina: 7.,
                    ..Stats::field()
                },
            ),
            Player::new(
                "Anchor",
                4,
                Side::Away,
                false,
                Stats {
                    shot: 3.,
                    dribble: 4.,
                    pass: 5.,
                    tackle: 6.,
                    physique: 6.,
                    speed: 5.,
                    stamina: 7.,
                    iq: 6.,
                    ..Stats::field()
                },
            ),
            Player::new(
                "Keeper",
                1,
                Side::Away,
                true,
                Stats {
                    dive: 6.,
                    hands: 6.,
                    pass: 5.,
                    tackle: 3.,
                    height: 6.,
                    agility: 6.,
                    stamina: 7.,
                    vision: 6.,
                    iq: 6.,
                    reaction: 6.,
                    ..Stats::keeper()
                },
            ),
        ];
        place_players(&mut players);
        Self {
            players,
            ball: Ball::default(),
            selected: 0,
            formation: 0,
            score: [0, 0],
            time_left: 180.,
            overtime: false,
            paused: false,
            phase: Phase::Playing,
            cards: Vec::new(),
            pending_target: None,
            aim: false,
            charge: 0.,
            receiver: None,
            call: None,
            auto_run: None,
            last_movement: Vec2::ZERO,
            restart_timer: 0.,
            lofted: false,
            tackle_charge: None,
            popups: Vec::new(),
            particles: Vec::new(),
            message: "Kick off! Move into space.".to_owned(),
            message_time: 3.,
            kick_side: Side::Home,
            winner: None,
            celebration_timer: 0.,
            next_phase: Phase::ChoosePlayer,
            possession_grace: 0.,
            grace_carrier: None,
            possession_note: String::new(),
            possession_note_timer: 0.,
            quick_switch_mode: QuickSwitchMode::Ball,
            pressure: 0.,
            hold_time: 0.,
            corner_time: 0.,
            weights: [ai::Weights::default(); 2],
            skill: [ai::Skill::teammates(), ai::Skill::opponents(1)],
            autoplay: false,
            stats: Default::default(),
            show_stats: false,
            finished: None,
            stage: 1,
            win_pick: false,
            aim_anchor: Vec2::ZERO,
            match_speed: 1.,
            decoys: Vec::new(),
            fake_ball: None,
        }
    }

    fn reset_kickoff(&mut self, side: Side) {
        place_players(&mut self.players);
        let kicker = if side == Side::Home {
            self.selected.min(3)
        } else {
            5
        };
        self.players[kicker].pos = vec2(W, H) * 0.5;
        self.ball = Ball {
            carrier: Some(kicker),
            last_side: side,
            ..Default::default()
        };
        self.decoys.clear();
        self.fake_ball = None;
        self.aim = false;
        self.kick_side = side;
        self.receiver = None;
        self.call = None;
        self.auto_run = None;
        self.tackle_charge = None;
        self.restart_timer = 0.0;
        self.possession_grace = 0.0;
        self.grace_carrier = None;
        self.celebration_timer = 0.0;
        self.pressure = 0.0;
        self.hold_time = 0.0;
        self.corner_time = 0.0;
    }

    // How full the carrier's pressure bar is, from 0 to 1.
    fn strain(&self) -> f32 {
        self.ball.carrier.map_or(0.0, |c| {
            self.pressure / duel::max_pressure(&self.players[c])
        })
    }

    fn kick(&mut self, i: usize, kick: Kick) {
        let is_cross = !kick.shot && ai::is_cross_option(self, i, kick.to);
        let quick = self.hold_time < 0.6;
        let knuckles = self.players[i].has(Ability::Knuckleball) && kick.full_power;
        let chaos = knuckles && self.players[i].has(Ability::ChaosBall);
        let p = &mut self.players[i];
        let limit = p.max_curl(kick.shot);
        let bow = if knuckles {
            0.0
        } else {
            kick.bow.clamp(-limit, limit)
        };
        let direction = Vec2::from_angle(bow).rotate(ai::nrm(kick.to - p.pos));
        let mut speed = kick.speed;
        if kick.shot {
            if p.has(Ability::Maestro) {
                speed *= 0.75;
            }
            if p.has(Ability::FirstTime) && quick {
                speed *= 1.25;
            }
            if p.has(Ability::TotalFootball) {
                speed *= 1.2;
            }
        } else if p.has(Ability::GiveAndGo) {
            p.free_sprint = 1.0;
        }
        p.kick_timer = 0.28;
        p.facing = direction;
        let curled = bow.abs() > 0.02;
        let team = &mut self.stats.teams[p.side.idx()];
        if kick.shot {
            team.shots += 1;
            team.central_shots += diagnostics::is_central(p.pos) as u32;
        } else {
            team.passes += 1;
            team.crosses += is_cross as u32;
            team.throughs += kick.through as u32;
        }
        team.curled += curled as u32;
        self.ball = Ball {
            pos: p.pos + direction * (PLAYER_R + BALL_R + 2.0),
            vel: direction * speed,
            is_shot: kick.shot,
            last_side: p.side,
            aim_target: kick.receiver,
            kicker: Some(i),
            kick_pos: p.pos,
            bend_to: curled.then_some(kick.to),
            curled,
            through: kick.through,
            is_cross,
            aim: vec2(
                kick.to.x,
                kick.to
                    .y
                    .clamp(H * 0.35 + BALL_R * 2.0, H * 0.65 - BALL_R * 2.0),
            ),
            flight: if kick.aerial {
                p.pos.distance(kick.to)
            } else {
                0.0
            },
            wobble: knuckles,
            fools_keeper: chaos && gen_range(0, 2) == 0,
            slow_motion: kick.shot && self.match_speed < 1.0,
            banks: p.has(Ability::BankShot),
            ..Default::default()
        };
        let boosts = p.has(Ability::Puppeteer);
        if chaos {
            let side = if gen_range(0, 2) == 0 { 0.24 } else { -0.24 };
            self.fake_ball = Some(FakeBall {
                pos: self.ball.pos,
                vel: Vec2::from_angle(side).rotate(self.ball.vel),
            });
        }
        if let Some(r) = kick.receiver.filter(|_| boosts) {
            self.players[r].free_sprint = 0.9;
        }
        let to_me = !self.autoplay && kick.receiver == Some(self.selected);
        self.auto_run = to_me.then_some(self.last_movement);
        if to_me {
            self.ball.called = self.call.is_some();
            self.call = None;
        }
    }

    // A pass has reached someone on `side`: count it for the passer.
    fn settle_pass(&mut self, side: Side, from_teammate: bool) {
        let team = &mut self.stats.teams[self.ball.last_side.idx()];
        if side != self.ball.last_side {
            team.intercepted += 1;
        } else if from_teammate {
            team.passes_done += 1;
            team.crosses_done += self.ball.is_cross as u32;
            team.throughs_done += self.ball.through as u32;
            if let Some(k) = self.ball.kicker {
                if self.ball.curled {
                    abilities::add_feat(self, k, Ability::Maestro);
                }
                if !keeper::in_own_box(side, self.ball.kick_pos) {
                    abilities::add_feat(self, k, Ability::RushKeeper);
                }
            }
        }
    }

    fn toast(&mut self, text: &str) {
        self.message = text.to_owned();
        self.message_time = 2.4;
    }

    fn phrase(&mut self, text: &str, player: Option<usize>, pos: Vec2, color: Color) {
        self.add_phrase(text, player, pos, color, PhraseRarity::Common, 0.0);
    }

    fn rare_phrase(&mut self, text: &str, player: Option<usize>, pos: Vec2, color: Color) {
        self.add_phrase(text, player, pos, color, PhraseRarity::Rare, 0.0);
    }

    fn specialty_phrase(&mut self, text: &str, player: Option<usize>, pos: Vec2, color: Color) {
        self.add_phrase(text, player, pos, color, PhraseRarity::Specialty, 0.0);
    }

    fn add_phrase(
        &mut self,
        text: &str,
        player: Option<usize>,
        pos: Vec2,
        color: Color,
        rarity: PhraseRarity,
        delay: f32,
    ) {
        if rarity == PhraseRarity::Common
            && self.popups.iter().any(|p| {
                p.rarity == PhraseRarity::Common
                    && p.delay <= 0.0
                    && p.life > 0.42
                    && p.pos.distance(pos) < 155.0
            })
        {
            return;
        }
        if self.popups.len() >= 7 {
            if let Some(i) = self
                .popups
                .iter()
                .position(|p| p.rarity == PhraseRarity::Common)
            {
                self.popups.remove(i);
            } else if rarity == PhraseRarity::Common {
                return;
            }
        }
        self.popups.push(FloatingPhrase {
            text: text.to_owned(),
            player,
            pos,
            life: 1.25,
            duration: 1.25,
            color,
            rarity,
            delay,
        });
    }

    fn set_possession(&mut self, player: usize) {
        if self.ball.carrier == Some(player) {
            return;
        }
        let side = self.players[player].side;
        let from_teammate = self.ball.last_side == side && self.ball.kicker != Some(player);
        if self.ball.carrier.is_none() && self.ball.aim_target.is_some() {
            self.settle_pass(side, from_teammate);
        }
        self.pressure = 0.0;
        self.hold_time = 0.0;
        self.corner_time = 0.0;
        let old_side = self
            .ball
            .carrier
            .map(|i| self.players[i].side)
            .unwrap_or(self.ball.last_side);
        self.ball.carrier = Some(player);
        self.ball.last_side = side;
        self.ball.vel = Vec2::ZERO;
        self.ball.is_shot = false;
        self.ball.bend_to = None;
        self.ball.wobble = false;
        self.ball.flight = 0.0;
        self.ball.aim_target = None;
        self.auto_run = None;
        if side == Side::Away || player == self.selected {
            self.call = None;
        }
        self.fake_ball = None;
        self.possession_grace = 0.72;
        self.grace_carrier = Some(player);
        if old_side != side {
            self.stats.teams[old_side.idx()].turnovers += 1;
            self.possession_note = if side == Side::Home {
                "BALL WON!"
            } else {
                "BALL LOST!"
            }
            .to_owned();
            self.possession_note_timer = 1.05;
            self.spark_burst(
                self.players[player].pos,
                if side == Side::Home {
                    Color::from_rgba(151, 255, 185, 255)
                } else {
                    Color::from_rgba(255, 139, 135, 255)
                },
                12,
            );
        }
    }

    fn spark_burst(&mut self, pos: Vec2, color: Color, count: usize) {
        for _ in 0..count {
            let angle = gen_range(0., std::f32::consts::TAU);
            let speed = gen_range(35., 190.);
            self.particles.push(Particle {
                pos,
                vel: vec2(angle.cos(), angle.sin()) * speed,
                life: gen_range(0.35, 0.8),
                duration: 0.8,
                color,
                radius: gen_range(1.8, 4.2),
            });
        }
    }
}

fn place_players(players: &mut [Player]) {
    let home = [
        vec2(0.30, 0.50),
        vec2(0.41, 0.35),
        vec2(0.39, 0.68),
        vec2(0.23, 0.50),
        vec2(0.055, 0.50),
    ];
    let away = [
        vec2(0.70, 0.50),
        vec2(0.59, 0.35),
        vec2(0.61, 0.68),
        vec2(0.77, 0.50),
        vec2(0.945, 0.50),
    ];
    for (i, p) in players.iter_mut().enumerate() {
        let q = if i < 5 { home[i] } else { away[i - 5] };
        p.pos = vec2(W * q.x, H * q.y);
        p.vel = Vec2::ZERO;
        p.move_target = None;
        p.facing = if p.side == Side::Home {
            vec2(1., 0.)
        } else {
            vec2(-1., 0.)
        };
        p.stamina_now = 100.;
        p.slide_timer = 0.;
        p.slide_cooldown = 0.;
        p.dribble_timer = 0.;
        p.gates.clear();
        p.dribble_cooldown = 0.;
        p.flash_timer = 0.;
        p.hit_scale = 0.;
        p.is_sprinting = false;
        p.sprint_burst_timer = 0.0;
        p.sprint_cooldown = 0.0;
        p.talk_cooldown = 0.0;
        p.dribble_chain = 0;
        p.dribble_chain_timer = 0.0;
        p.kick_timer = 0.0;
        p.dive_timer = 0.0;
        p.dive_cooldown = 0.0;
        p.stun_timer = 0.0;
        p.run_timer = 0.0;
        p.mark = None;
        p.free_sprint = 0.0;
        p.nutmeg_open = false;
        p.knock = Vec2::ZERO;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--diagnose") {
        let count = args.get(2).and_then(|n| n.parse().ok()).unwrap_or(10);
        return diagnostics::run(count);
    }
    macroquad::Window::from_config(window_conf(), play());
}

async fn play() {
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    let mut game = Game::new();
    game.reset_kickoff(Side::Home);
    loop {
        let (window_w, window_h) = (screen_width(), screen_height());
        // A minimised window reports about 1x1: hold the match until it is back.
        if window_w < 200.0 || window_h < 200.0 {
            next_frame().await;
            continue;
        }
        let (scale, _) = fit_pitch(window_w, window_h);
        set_camera(&Camera2D {
            target: vec2(W, H) * 0.5,
            zoom: vec2(2.0 * scale / window_w, 2.0 * scale / window_h),
            ..Default::default()
        });

        // A gentler match tempo leaves room to read runs, passes, and the mouse aim cue.
        let real_dt = get_frame_time().min(0.04) * 0.66;
        if !render::handle_phase_click(&mut game) {
            controls::handle_inputs(&mut game, real_dt);
            game.match_speed = abilities::match_speed(&mut game, real_dt);
            let dt = real_dt * game.match_speed;
            let (movement, sprint) = controls::movement_input();
            gameplay::update_game(&mut game, movement, sprint, dt);
        }

        if let Some(stats) = game.finished.take() {
            diagnostics::save("played", &[stats]);
        }
        if is_key_pressed(KeyCode::F3) {
            game.show_stats = !game.show_stats;
        }

        render::draw_game(&game);
        next_frame().await;
    }
}
