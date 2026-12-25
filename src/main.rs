// A released build opens no console window behind the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod play;
mod run;
mod screens;
mod version;

use play::{
    abilities, ai, controls, cosmetics, diagnostics, dribble, duel, gameplay, keeper, passing, pen,
    render, sound,
};
use run::{names, record, seed, settings, squad, teams, upgrades};
use screens::{app, celebration, menu, results, team_sheet, ui};

use abilities::Ability;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use sound::Cue;

// The match always runs on this fixed-size pitch; the window only scales the picture.
const W: f32 = 1280.0;
const H: f32 = 800.0;
const PLAYER_R: f32 = 18.0;
const BALL_R: f32 = 10.5;
// Matches in a run. Losing any of them ends it.
const RUN_LENGTH: usize = 8;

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

fn window_conf() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: format!("First Kick {}", version::GAME_VERSION),
            window_width: W as i32,
            window_height: H as i32,
            window_resizable: true,
            high_dpi: true,
            sample_count: 4,
            ..Default::default()
        },
        // Every batch of drawing keeps this much room for good. Clothes and confetti
        // make hundreds of small batches, which took gigabytes at the usual 10000.
        draw_call_vertex_capacity: 1000,
        draw_call_index_capacity: 3000,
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    // Choosing the line-up before a match.
    TeamSheet,
    Playing,
    GoalCelebration,
    ChoosePlayer,
    ChooseUpgrade,
    // The result of one match.
    FullTime,
    // The run is over: what everyone did in it.
    Summary,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PlayerRole {
    Striker,
    Poacher,
    Sniper,
    Playmaker,
    Winger,
    Trickster,
    Engine,
    Enforcer,
    Anchor,
    Sweeper,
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
    const fn field() -> Self {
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
    const fn keeper() -> Self {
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

    fn get_mut(&mut self, stat: UpgradeStat) -> &mut f32 {
        match stat {
            UpgradeStat::Shot => &mut self.shot,
            UpgradeStat::Dribble => &mut self.dribble,
            UpgradeStat::Pass => &mut self.pass,
            UpgradeStat::Tackle => &mut self.tackle,
            UpgradeStat::Physique => &mut self.physique,
            UpgradeStat::Speed => &mut self.speed,
            UpgradeStat::Stamina => &mut self.stamina,
            UpgradeStat::Vision => &mut self.vision,
            UpgradeStat::Iq => &mut self.iq,
            UpgradeStat::Composure => &mut self.composure,
            UpgradeStat::Dive => &mut self.dive,
            UpgradeStat::Hands => &mut self.hands,
            UpgradeStat::Height => &mut self.height,
            UpgradeStat::Agility => &mut self.agility,
            UpgradeStat::Reaction => &mut self.reaction,
        }
    }
}

#[derive(Clone)]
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
    // Share of the usual stamina that skill moves do not cost.
    trickery: f32,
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
    // Which look they wear: 0 is your own plain kit, then the teams.
    kit: usize,
    // Upgrades picked in this run, in order.
    cards: Vec<upgrades::Upgrade>,
    items: squad::Slots,
    // Which of their cards shows in each place on the body, if they chose.
    outfit: cosmetics::Outfit,
    // What they did in this match, and in the whole run.
    record: record::Record,
    run: record::Record,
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
    // Balls won by a Count, which are never lost again.
    blood: f32,
    // Goals a keeper with Nine Lives can still claw off the line, and saves
    // toward the next one.
    lives: u32,
    saves_banked: u32,
    // Faster or slower because of who is around them, as a share of their speed.
    aura: f32,
    // Time left of a free, faster sprint.
    free_sprint: f32,
    nutmeg_open: bool,
    // Push from a Bulldozer, and whether it flattens teammates too.
    knock: Vec2,
    knock_spreads: bool,
}

impl Player {
    fn new(name: &'static str, number: usize, side: Side, role: PlayerRole, stats: Stats) -> Self {
        Self {
            name,
            number,
            side,
            keeper: role == PlayerRole::Keeper,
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
            trickery: 0.,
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
            kit: 0,
            cards: Vec::new(),
            items: [None; squad::ITEM_SLOTS],
            outfit: Default::default(),
            record: Default::default(),
            run: Default::default(),
            stun_timer: 0.,
            run_target: Vec2::ZERO,
            run_timer: 0.,
            mark: None,
            abilities: Vec::new(),
            feats: Vec::new(),
            snowball: 0.,
            blood: 0.,
            lives: 0,
            saves_banked: 0,
            aura: 0.,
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

    // What a second of sprinting costs, 1.0 being usual.
    fn sprint_cost(&self, with_ball: bool) -> f32 {
        let slipstream = self.has(Ability::Slipstream) && !with_ball;
        let wings = self.has(Ability::Wings);
        self.fatigue() * if slipstream { 0.5 } else { 1.0 } * if wings { 1.3 } else { 1.0 }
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
    // Kicked over everyone, even if it has landed since.
    aerial: bool,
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
    // A shot at full charge, one that goes through people, and one that burns gloves.
    full_power: bool,
    piercing: bool,
    burning: bool,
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
            aerial: false,
            flight: 0.,
            aim: Vec2::ZERO,
            called: false,
            wobble: false,
            fools_keeper: false,
            slow_motion: false,
            banks: false,
            full_power: false,
            piercing: false,
            burning: false,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum UpgradeStat {
    Shot,
    Dribble,
    Pass,
    Tackle,
    Physique,
    Speed,
    Stamina,
    Vision,
    Iq,
    Composure,
    Dive,
    Hands,
    Height,
    Agility,
    Reaction,
}

impl UpgradeStat {
    fn name(self) -> &'static str {
        match self {
            UpgradeStat::Shot => "Shot",
            UpgradeStat::Dribble => "Dribble",
            UpgradeStat::Pass => "Pass",
            UpgradeStat::Tackle => "Tackle",
            UpgradeStat::Physique => "Physique",
            UpgradeStat::Speed => "Speed",
            UpgradeStat::Stamina => "Stamina",
            UpgradeStat::Vision => "Vision",
            UpgradeStat::Iq => "IQ",
            UpgradeStat::Composure => "Composure",
            UpgradeStat::Dive => "Dive",
            UpgradeStat::Hands => "Hands",
            UpgradeStat::Height => "Height",
            UpgradeStat::Agility => "Agility",
            UpgradeStat::Reaction => "Reaction",
        }
    }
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
    // Positions in `squad::FORMATIONS`, yours and theirs.
    formations: [usize; 2],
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
    seed: seed::Seed,
    // Which of the teams waits in each match.
    fixtures: [usize; RUN_LENGTH],
    // Upgrades picked so far. Together with the seed it decides the next cards.
    picks: usize,
    // Final scores of the matches so far.
    results: Vec<[u8; 2]>,
    settings: settings::Settings,
    // The last completed pass, until the other side has the ball.
    last_pass: Option<LastPass>,
    // Scorer and who set it up, for the celebration.
    last_goal: Option<(usize, Option<usize>)>,
    // The button is still down from a click on a menu, so the match ignores it.
    mouse_busy: bool,
    // Seconds since the ball went from one team to the other.
    since_turnover: f32,
    // Passes each team has completed in a row.
    combo: [u32; 2],
    // Sounds to play this frame.
    cues: Vec<Cue>,
}

struct LastPass {
    from: usize,
    to: usize,
    // A shot came from it, so it already counts as a key pass.
    used: bool,
}

impl Game {
    /// A plain match 1 with the usual five, for tests and measurements.
    fn new() -> Self {
        let settings = settings::Settings::default();
        let seed = seed::Seed::random();
        let mut game = Self::start(&squad::Loadout::default(), &settings, seed);
        game.fixtures = std::array::from_fn(|i| i);
        teams::line_up(&mut game);
        place_players(&mut game.players);
        game.phase = Phase::Playing;
        game
    }

    /// A new run, waiting on the team sheet before the first match.
    fn start(loadout: &squad::Loadout, settings: &settings::Settings, seed: seed::Seed) -> Self {
        let mut game = Self {
            players: loadout.players(),
            ball: Ball::default(),
            selected: 0,
            formations: [loadout.formation, 0],
            score: [0, 0],
            time_left: 180.,
            overtime: false,
            paused: false,
            phase: Phase::TeamSheet,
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
            message: String::new(),
            message_time: 0.,
            kick_side: Side::Home,
            winner: None,
            celebration_timer: 0.,
            next_phase: Phase::ChoosePlayer,
            possession_grace: 0.,
            grace_carrier: None,
            possession_note: String::new(),
            possession_note_timer: 0.,
            quick_switch_mode: if settings.switch_to_cursor {
                QuickSwitchMode::Cursor
            } else {
                QuickSwitchMode::Ball
            },
            pressure: 0.,
            hold_time: 0.,
            corner_time: 0.,
            weights: [ai::Weights::default(); 2],
            skill: [ai::Skill::teammates(), ai::Skill::opponents(0.)],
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
            fixtures: teams::draw_fixtures(&seed),
            seed,
            picks: 0,
            results: Vec::new(),
            settings: *settings,
            last_pass: None,
            last_goal: None,
            mouse_busy: false,
            since_turnover: 9.,
            combo: [0; 2],
            cues: Vec::new(),
        };
        teams::line_up(&mut game);
        place_players(&mut game.players);
        game
    }

    /// The team in the current match.
    fn opponent(&self) -> &'static teams::Team {
        &teams::TEAMS[self.fixtures[self.stage - 1]]
    }

    /// From the team sheet onto the pitch.
    fn kick_off(&mut self) {
        self.time_left = settings::LENGTHS[self.settings.length].1;
        self.phase = Phase::Playing;
        self.mouse_busy = true;
        self.reset_kickoff(Side::Home);
        for keeper in [4, 9] {
            let p = &mut self.players[keeper];
            p.lives = p.has(Ability::NineLives) as u32;
            p.saves_banked = 0;
        }
        self.toast(&format!("Kick off against {}", self.opponent().name));
    }

    /// A run that has begun and is not over.
    fn in_progress(&self) -> bool {
        self.phase != Phase::Summary && (self.phase != Phase::TeamSheet || self.stage > 1)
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
        self.last_pass = None;
        self.combo = [0; 2];
        self.since_turnover = 9.0;
        self.cue(Cue::Whistle);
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

    /// Queues a sound. Matches without a window never play it, so it stays short.
    fn cue(&mut self, cue: Cue) {
        if self.cues.len() < 12 {
            self.cues.push(cue);
        }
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
        let heat = self.heat(i);
        let p = &mut self.players[i];
        let goal = W * 0.5 + p.side.sign() * (W * 0.5 - 32.0);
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
            if p.has(Ability::LongShot) && (goal - p.pos.x).abs() > 300.0 {
                speed *= 1.2;
            }
            if p.has(Ability::RoboLeg) && kick.full_power {
                speed *= 1.3;
            }
            if p.has(Ability::HotPotato) {
                speed *= 1.0 + 0.07 * heat as f32;
            }
        } else if p.has(Ability::GiveAndGo) {
            p.free_sprint = 1.0;
        }
        p.kick_timer = 0.28;
        p.facing = direction;
        let curled = bow.abs() > 0.02;
        let team = &mut self.stats.teams[p.side.idx()];
        if kick.shot {
            p.record.shots += 1;
            team.shots += 1;
            team.central_shots += diagnostics::is_central(p.pos) as u32;
        } else {
            p.record.passes += 1;
            p.record.high += kick.aerial as u32;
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
            aerial: kick.aerial,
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
            full_power: kick.full_power,
            piercing: kick.full_power && kick.shot && p.has(Ability::Railgun),
            burning: kick.shot && heat >= 5 && p.has(Ability::Inferno),
            ..Default::default()
        };
        self.cue(match (kick.shot, kick.full_power) {
            (true, true) => Cue::Power,
            (true, false) => Cue::Shot,
            _ => Cue::Pass,
        });
        let p = &self.players[i];
        let boosts = p.has(Ability::Puppeteer);
        if kick.shot {
            self.count_key_pass(i);
        }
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

    /// How hot this player's next shot is with Hot Potato, from 0 to 5.
    fn heat(&self, i: usize) -> u32 {
        self.combo[self.players[i].side.idx()].min(5)
    }

    // The pass before this shot set it up.
    fn count_key_pass(&mut self, shooter: usize) {
        let last = self.last_pass.as_mut();
        if let Some(pass) = last.filter(|p| p.to == shooter && !p.used) {
            pass.used = true;
            self.players[pass.from].record.key_passes += 1;
        }
    }

    // A pass has reached `player`: count it for the passer, or as an interception.
    fn settle_pass(&mut self, player: usize, from_teammate: bool) {
        let side = self.players[player].side;
        let team = &mut self.stats.teams[self.ball.last_side.idx()];
        if side == self.ball.last_side && from_teammate {
            self.combo[side.idx()] += 1;
        }
        if side != self.ball.last_side {
            team.intercepted += 1;
            self.players[player].record.interceptions += 1;
        } else if from_teammate {
            team.passes_done += 1;
            team.crosses_done += self.ball.is_cross as u32;
            team.throughs_done += self.ball.through as u32;
            if let Some(k) = self.ball.kicker {
                let record = &mut self.players[k].record;
                record.passes_done += 1;
                record.high_done += self.ball.aerial as u32;
                record.crosses_done += self.ball.is_cross as u32;
                self.last_pass = Some(LastPass {
                    from: k,
                    to: player,
                    used: false,
                });
                if self.ball.curled {
                    abilities::add_feat(self, k, Ability::Maestro);
                }
                abilities::add_feat(self, k, Ability::HotPotato);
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
        if rarity == PhraseRarity::Common && !self.settings.shouts {
            return;
        }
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
            self.settle_pass(player, from_teammate);
        }
        let magnet = self.ball.carrier.is_none() && self.ball.age > 0.3 && !from_teammate;
        if magnet {
            abilities::add_feat(self, player, Ability::Magnet);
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
            self.last_pass = None;
            self.combo[old_side.idx()] = 0;
            self.since_turnover = 0.0;
            self.stats.teams[old_side.idx()].turnovers += 1;
            self.possession_note = if side == Side::Home {
                "Ball won"
            } else {
                "Ball lost"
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
        p.aura = 0.0;
        p.knock = Vec2::ZERO;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--diagnose") {
        let count = args.get(2).and_then(|n| n.parse().ok()).unwrap_or(10);
        return diagnostics::run(count);
    }
    macroquad::Window::from_config(window_conf(), app::play());
}
