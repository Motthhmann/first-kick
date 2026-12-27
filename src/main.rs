// A released build opens no console window behind the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod luck;
mod play;
mod run;
mod screens;
mod version;

use play::{
    abilities, ai, balls, controls, cosmetics, costumes, diagnostics, dragons, dribble, duel,
    effects, gadget_art, gadgets, gameplay, grounds, headers, keeper, mind, passing, pen, pitches,
    powers, render, rules, sound, strikes, wardrobe,
};
use run::{
    academy, bosses, cards, career, cup, events, names, record, season, seed, settings, shouts,
    squad, synergies, teams, traits, unlocks, upgrades, worlds,
};
use screens::{
    album, app, campaign, celebration, club, concede_scenes, debug, debug_career, debug_match,
    endings, goal_scenes, help, home, menu, paths, pause, postcard, results, route, stage,
    team_sheet, tips, ui,
};

use crate::luck::gen_range;
use abilities::Ability;
use macroquad::prelude::*;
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
    // Picking the five for a season.
    Signing,
    // On the road between two matches of a season.
    Route,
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
    // In goal.
    Keeper,
    Wall,
    Acrobat,
    Rover,
}

impl PlayerRole {
    fn is_keeper(self) -> bool {
        use PlayerRole::*;
        matches!(self, Keeper | Wall | Acrobat | Rover)
    }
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
    /// Shot, composure, dribble, speed, stamina, pass, vision, IQ, tackle and physique.
    const fn spread(v: [f32; 10]) -> Self {
        Self {
            shot: v[0],
            composure: v[1],
            dribble: v[2],
            speed: v[3],
            stamina: v[4],
            pass: v[5],
            vision: v[6],
            iq: v[7],
            tackle: v[8],
            physique: v[9],
            ..Self::field()
        }
    }
    /// The same ten in the same order.
    fn field_list(&self) -> [f32; 10] {
        [
            self.shot,
            self.composure,
            self.dribble,
            self.speed,
            self.stamina,
            self.pass,
            self.vision,
            self.iq,
            self.tackle,
            self.physique,
        ]
    }
    /// Dive, hands, height, agility, reaction, stamina, pass, vision and IQ of a keeper.
    const fn goal(v: [f32; 9]) -> Self {
        Self {
            dive: v[0],
            hands: v[1],
            height: v[2],
            agility: v[3],
            reaction: v[4],
            stamina: v[5],
            pass: v[6],
            vision: v[7],
            iq: v[8],
            ..Self::keeper()
        }
    }
    /// The same nine in the same order.
    fn goal_list(&self) -> [f32; 9] {
        [
            self.dive,
            self.hands,
            self.height,
            self.agility,
            self.reaction,
            self.stamina,
            self.pass,
            self.vision,
            self.iq,
        ]
    }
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
    // Their number in the academy, or 0.
    id: u32,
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
    // How much of their usual cone is left. Lower is more accurate.
    steady: f32,
    // Extra reach and power in the air.
    spring: f32,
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
    // Seconds left of running at a defender, for a computer player who wants past.
    taking_on: f32,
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
    // Time left of a jump for a high ball.
    jump_timer: f32,
    // Which look they wear: 0 is your own plain kit, then the teams.
    kit: usize,
    // Who they are, whatever class they play.
    person: traits::Person,
    // Upgrades picked in this run, in order, and the titles of those that rest.
    cards: Vec<upgrades::Upgrade>,
    bench: Vec<&'static str>,
    // Deals in a row that brought no next step of a path.
    waited: u32,
    // May take the cards of any class.
    understudy: bool,
    // Points on top of who they are, for opponents late in a run.
    extra: Vec<(UpgradeStat, f32)>,
    // What the moment adds to them, and the rules that say so.
    ledger: rules::Ledger,
    // Faster or slower because of a rule, as a share of their speed.
    pace: f32,
    // The ability on their key, how long it still runs, how long it has to recover, and
    // how long ago it became ready.
    power: Option<powers::Power>,
    power_left: f32,
    power_wait: f32,
    power_ready: f32,
    // Seconds until another double made of light.
    light_wait: f32,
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
    // Duels won in a row with Snowball.
    snowball: f32,
    // Balls won by a Count, which are never lost again.
    blood: f32,
    // Share of shots they hold on top of what their hands are good for.
    grip: f32,
    // A keeper who was passed to by a teammate has to use their feet.
    feet: bool,
    gear: gadgets::Gear,
    // Frozen stiff for this long.
    iced: f32,
    // Goals a keeper with Nine Lives can still claw off the line, and saves
    // toward the next one.
    lives: u32,
    saves_banked: u32,
    // Faster or slower because of who is around them, as a share of their speed.
    aura: f32,
    // Time left of a free, faster sprint.
    free_sprint: f32,
    nutmeg_open: bool,
    // How well they stand, and how much of their speed is left where they are.
    footing: f32,
    mire: f32,
    // Push from a Bulldozer, and whether it flattens teammates too.
    knock: Vec2,
    knock_spreads: bool,
}

impl Player {
    fn new(name: &'static str, number: usize, side: Side, role: PlayerRole, stats: Stats) -> Self {
        Self {
            id: 0,
            name,
            number,
            side,
            keeper: role.is_keeper(),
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
            steady: 1.,
            spring: 0.,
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
            taking_on: 0.,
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
            jump_timer: 0.,
            kit: 0,
            person: traits::Person::plain(name),
            cards: Vec::new(),
            bench: Vec::new(),
            waited: 0,
            understudy: false,
            extra: Vec::new(),
            ledger: Default::default(),
            pace: 0.,
            power: None,
            power_left: 0.,
            power_wait: 0.,
            power_ready: 0.,
            light_wait: 0.,
            outfit: Default::default(),
            record: Default::default(),
            run: Default::default(),
            stun_timer: 0.,
            run_target: Vec2::ZERO,
            run_timer: 0.,
            mark: None,
            abilities: Vec::new(),
            snowball: 0.,
            blood: 0.,
            grip: 0.,
            feet: false,
            gear: Default::default(),
            iced: 0.,
            lives: 0,
            saves_banked: 0,
            aura: 0.,
            free_sprint: 0.,
            nutmeg_open: false,
            footing: 1.,
            mire: 1.,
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

    // A keeper in their own box cannot be pressed or tackled, unless it was a back pass.
    fn protected(&self) -> bool {
        self.keeper && !self.feet && keeper::in_own_box(self.side, self.pos)
    }

    /// How far off the ground they are, from 0 to 1 at the top of a jump.
    fn off_the_ground(&self) -> f32 {
        let left = (self.jump_timer / JUMP_SECONDS).clamp(0.0, 1.0);
        (left * std::f32::consts::PI).sin()
    }
}

/// How long a jump for a high ball takes.
const JUMP_SECONDS: f32 = 0.36;
/// A ball this many crossbars high goes over whoever does not jump.
const OVER_HEADS: f32 = 0.5;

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
    through: bool,
    is_cross: bool,
    // Kicked over everyone, even if it has landed since.
    aerial: bool,
    // How far from the kick a high pass lands. Zero on the ground.
    flight: f32,
    // A high shot: how many crossbars high it reaches the goal, and how far that is
    // from the kick. Zero along the ground.
    rise: f32,
    range: f32,
    header: bool,
    // Gains speed instead of losing it, and knocks over a keeper who stops it.
    comet: bool,
    meteor: bool,
    // Makes every knuckleball swerve its own way.
    wave: f32,
    // Where a knuckleball ends up after all its swerving.
    aim: Vec2,
    // The player asked for this pass, so they run to it whatever keys are held.
    called: bool,
    // Knuckleball, and whether the keeper falls for its fake twin.
    wobble: bool,
    fools_keeper: bool,
    banks: bool,
    // One that goes through people, and one that burns gloves.
    piercing: bool,
    burning: bool,
    // Kicked by a keeper who had it in their hands, so it may leave the box first.
    from_hands: bool,
    // Seconds left as a block of ice that only the keeper can pick up.
    frozen: f32,
    // Times it still changes direction on its way to `aim`.
    prism: u8,
    // Goes through keepers, and throws aside whoever it flies past.
    cannon: bool,
    shockwave: bool,
    // Keepers see it late.
    shimmer: bool,
    // Meant for a double made of light.
    to_light: bool,
    glow: Glow,
    // How impressive the kick was, from 0 to 1. Only for the eye.
    force: f32,
}

/// What the ball leaves behind it, besides air.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Glow {
    #[default]
    None,
    Light,
    Dark,
    Prism,
    Charged,
    Ember,
}

impl Ball {
    // How far through its flight a high pass is, from 0 to 1. None on the ground.
    fn flying(&self) -> Option<f32> {
        let share = self.kick_pos.distance(self.pos) / self.flight.max(1.0);
        (self.carrier.is_none() && self.flight > 0.0).then_some(share.min(1.0))
    }

    // How many crossbars above the grass it is.
    fn height(&self) -> f32 {
        if let Some(share) = self.flying() {
            return (0.65 + self.flight * 0.0026) * (share * std::f32::consts::PI).sin();
        }
        // Once somebody has blocked it, it is an ordinary ball on the grass.
        // The same goes for one that has run out of pace.
        let slow = self.vel.length() < 200.0;
        if self.carrier.is_some() || !self.is_shot || slow || self.rise <= 0.0 {
            return 0.0;
        }
        let share = self.way_to_goal();
        self.rise * share + 2.4 * share * (1.0 - share)
    }

    // How much of its way to the goal a shot has behind it, from 0 to 1.
    fn way_to_goal(&self) -> f32 {
        (self.kick_pos.distance(self.pos) / self.range.max(1.0)).min(1.0)
    }

    // A high pass that has come down far enough for somebody's head.
    fn can_be_headed(&self) -> bool {
        self.frozen <= 0.0
            && self
                .flying()
                .is_some_and(|share| share >= headers::LOW_ENOUGH)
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
            through: false,
            is_cross: false,
            aerial: false,
            flight: 0.,
            rise: 0.,
            range: 0.,
            header: false,
            comet: false,
            meteor: false,
            wave: 0.,
            aim: Vec2::ZERO,
            called: false,
            wobble: false,
            fools_keeper: false,
            banks: false,
            piercing: false,
            burning: false,
            from_hands: false,
            frozen: 0.,
            prism: 0,
            cannon: false,
            shockwave: false,
            shimmer: false,
            to_light: false,
            glow: Glow::None,
            force: 0.,
        }
    }
}

// How long a teammate has to answer a call for the ball.
const CALL_LIFE: f32 = 2.0;

struct Call {
    point: Vec2,
    life: f32,
}

// A spot somebody was sent to. Nobody has passed there yet.
#[derive(Clone, Copy)]
struct Run {
    to: Vec2,
    life: f32,
    // Seconds they have been waiting there.
    waited: f32,
    kind: RunKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RunKind {
    // By the person at the mouse.
    Sent,
    // By a computer teammate who saw the gap.
    Called,
    // They passed to this player and want it back.
    OneTwo(usize),
}

// Play stands still while this runs down. It goes on a little below zero, for the last word.
struct Countdown {
    // Real seconds.
    left: f32,
    // Seconds for each number.
    beat: f32,
    kind: CountKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CountKind {
    // Before the first kick, with both teams introduced.
    Opening,
    Restart,
    // Back from the pause menu.
    Resume,
}

// How long the teams are introduced before the numbers start.
const INTRO: f32 = 2.0;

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
    // A shot that is meant to go in this many crossbars high. Zero along the ground.
    rise: f32,
    header: bool,
    // For a double made of light, who plays it back.
    to_light: bool,
}

impl Kick {
    /// A ball along the ground for nobody in particular.
    fn along(to: Vec2, speed: f32) -> Self {
        Self {
            to,
            speed,
            bow: 0.,
            shot: false,
            full_power: false,
            receiver: None,
            through: false,
            aerial: false,
            rise: 0.,
            header: false,
            to_light: false,
        }
    }

    fn shot(to: Vec2, speed: f32) -> Self {
        Self {
            shot: true,
            ..Self::along(to, speed)
        }
    }

    fn pass(plan: &passing::PassPlan) -> Self {
        Self {
            bow: plan.bow,
            receiver: Some(plan.receiver),
            through: plan.through,
            aerial: plan.aerial,
            ..Self::along(plan.point, plan.speed)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
    // What your team is called.
    team: String,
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
    // Where players have been sent, one spot for each of the ten.
    runs: [Option<Run>; 10],
    countdown: Option<Countdown>,
    // A pass is coming to the selected player, who runs to it alone until the
    // movement keys change from what they were at the kick.
    auto_run: Option<Vec2>,
    last_movement: Vec2,
    // Opponents hold their shape for this long after a goal kick.
    restart_timer: f32,
    // The key for a high pass is held.
    lofted: bool,
    // Where the selected player will head a high ball, while the button is held.
    heading: Option<Vec2>,
    // Where the ball has just been: the place, how high, and how long ago.
    trail: Vec<(Vec2, f32, f32)>,
    // How it looks, and the kicks and tackles that still show.
    wake: strikes::Wake,
    strikes: Vec<strikes::Strike>,
    // How the ball lies, and where it was when that was worked out.
    spin: Quat,
    spun_at: Vec2,
    // How far the selected player has charged a slide, from 0 to 1.
    tackle_charge: Option<f32>,
    popups: Vec<FloatingPhrase>,
    particles: Vec<Particle>,
    message: String,
    message_time: f32,
    kick_side: Side,
    winner: Option<Side>,
    celebration_timer: f32,
    // The scene after a goal or a match, and what is said in it.
    party: celebration::Party,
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
    skill: [mind::Skill; 2],
    // Both teams are played by the computer.
    autoplay: bool,
    stats: diagnostics::MatchStats,
    show_stats: bool,
    // Statistics of a match that just ended, waiting to be saved.
    finished: Option<diagnostics::MatchStats>,
    // Which match of the run this is, from 1.
    stage: usize,
    // What the next cards are for.
    deal: upgrades::Deal,
    // Where the cursor was when aiming began; moving it from there curls the kick.
    aim_anchor: Vec2,
    // Below 1 while Bullet Time slows the match.
    match_speed: f32,
    decoys: Vec<abilities::Decoy>,
    fake_ball: Option<FakeBall>,
    // Sandbags, doubles made of light, and effects that are only there to be seen.
    walls: Vec<powers::Wall>,
    lights: Vec<dragons::Light>,
    seen: Vec<dragons::Seen>,
    // Seconds that the picture still shakes.
    shake: f32,
    // An ability that has recovered: what it says, whose it is and how long it shows.
    ready_note: Option<(String, &'static str, f32)>,
    // Titles of cards that have not been unlocked yet.
    locked: Vec<&'static str>,
    seed: seed::Seed,
    // Which of the teams waits in each match, and how good they are in the first and in
    // the last one: 0 is the start of a cup, 1 the end of it.
    fixtures: Vec<usize>,
    toughness: (f32, f32),
    // Added to that for one match.
    tilt: f32,
    // Where they play, and what goes on there.
    ground: grounds::Ground,
    // The way through a league, unless this is the Moth Cup.
    season: Option<season::Season>,
    // Made by the test tools: nothing in it counts.
    test: bool,
    // Your side was behind at some point.
    trailed: bool,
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

impl Player {
    /// Everything their cards need for a match, as it is before kick-off.
    fn make_ready(&mut self) {
        self.settle();
        self.power_wait = 0.0;
        self.lives = self.has(Ability::NineLives) as u32 + self.has(Ability::Sphinx) as u32;
        self.saves_banked = 0;
        gadgets::fill(self);
    }
}

impl Game {
    /// A plain match 1 with the usual five, for tests and measurements.
    fn new() -> Self {
        let settings = settings::Settings::default();
        let seed = seed::Seed::random();
        let mut game = Self::start(&squad::Loadout::default(), &settings, seed);
        game.fixtures = (0..RUN_LENGTH).collect();
        teams::line_up(&mut game);
        place_players(&mut game.players);
        game.phase = Phase::Playing;
        game
    }

    /// A new run, waiting on the team sheet before the first match.
    fn start(loadout: &squad::Loadout, settings: &settings::Settings, seed: seed::Seed) -> Self {
        let mut game = Self {
            team: loadout.team_name(&seed),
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
            runs: [None; 10],
            countdown: None,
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
            party: Default::default(),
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
            skill: [
                mind::Skill::teammates(),
                mind::Skill::opponents(0., settings.difficulty),
            ],
            autoplay: false,
            stats: Default::default(),
            show_stats: false,
            finished: None,
            stage: 1,
            deal: upgrades::Deal::Goal,
            aim_anchor: Vec2::ZERO,
            match_speed: 1.,
            decoys: Vec::new(),
            fake_ball: None,
            walls: Vec::new(),
            lights: Vec::new(),
            seen: Vec::new(),
            shake: 0.,
            wake: Default::default(),
            strikes: Vec::new(),
            ready_note: None,
            locked: Vec::new(),
            fixtures: teams::draw_fixtures(&seed),
            toughness: (0., 1.),
            tilt: 0.,
            ground: grounds::Ground::at(0),
            season: None,
            test: false,
            trailed: false,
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
            heading: None,
            trail: Vec::new(),
            spin: Quat::IDENTITY,
            spun_at: Vec2::ZERO,
        };
        teams::line_up(&mut game);
        place_players(&mut game.players);
        game
    }

    /// The team in the current match.
    fn opponent(&self) -> &'static teams::Team {
        teams::team(self.fixtures[self.stage - 1])
    }

    /// Matches in this run.
    fn length(&self) -> usize {
        self.fixtures.len()
    }

    /// How good the other team is, from 0 at the start of a cup to 1 at the end of it. The
    /// last of the leagues goes a little further.
    fn late(&self) -> f32 {
        let share = (self.stage - 1) as f32 / (self.length() - 1).max(1) as f32;
        let usual = self.toughness.0 + (self.toughness.1 - self.toughness.0) * share;
        (usual + self.tilt).max(0.0)
    }

    /// "Match 3 of 8", or what the last three are called on the way to the cup.
    fn round(&self) -> String {
        if self.test {
            return "Test match".to_owned();
        }
        if self.season.is_some() {
            return match self.stage % worlds::PER_LEAGUE {
                0 => "Boss match".to_owned(),
                _ => format!("Match {} of {}", self.stage, self.length()),
            };
        }
        match self.length() - self.stage {
            0 => "The final".to_owned(),
            1 => "Semi-final".to_owned(),
            2 => "Quarter-final".to_owned(),
            _ => format!("Match {} of {}", self.stage, self.length()),
        }
    }

    /// The match a cup is handed out after.
    fn is_final(&self) -> bool {
        self.stage == self.length()
    }

    /// From the team sheet onto the pitch.
    fn kick_off(&mut self) {
        self.time_left = settings::LENGTHS[self.settings.length].1;
        self.phase = Phase::Playing;
        self.mouse_busy = true;
        self.reset_kickoff(Side::Home);
        self.count_in(CountKind::Opening);
        for p in &mut self.players {
            p.make_ready();
        }
        gadgets::stand_up(self);
        self.toast(&format!("Kick off against {}", self.opponent().name));
    }

    /// A run that has begun and is not over.
    fn in_progress(&self) -> bool {
        match self.phase {
            Phase::Summary | Phase::Signing => false,
            Phase::TeamSheet => self.stage > 1 || self.season.is_some(),
            _ => true,
        }
    }

    /// Back to the middle after a goal, with a countdown.
    fn restart(&mut self, side: Side) {
        self.reset_kickoff(side);
        self.count_in(CountKind::Restart);
    }

    /// Leaves the pause menu. Nobody has to find the ball in the first split second.
    fn resume(&mut self) {
        self.paused = false;
        self.mouse_busy = true;
        if self.phase == Phase::Playing && self.countdown.as_ref().is_none_or(|c| c.left <= 0.0) {
            self.count_in(CountKind::Resume);
        }
    }

    /// Three, two, one. Computer matches do not wait.
    fn count_in(&mut self, kind: CountKind) {
        if self.autoplay {
            return;
        }
        let (beat, intro) = match kind {
            CountKind::Opening => (0.75, INTRO),
            CountKind::Restart => (0.55, 0.0),
            CountKind::Resume => (0.42, 0.0),
        };
        self.countdown = Some(Countdown {
            left: beat * 3.0 + intro,
            beat,
            kind,
        });
        // The whistle goes when it ends.
        self.cues.retain(|c| *c != Cue::Whistle);
        self.cue(if kind == CountKind::Opening {
            Cue::Swoosh
        } else {
            Cue::Count
        });
    }

    fn reset_kickoff(&mut self, side: Side) {
        place_players(&mut self.players);
        synergies::join(&mut self.players);
        grounds::enter(self);
        grounds::calm(self);
        self.selected = if self.selected < 4 { self.selected } else { 0 };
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
        gadgets::stand_up(self);
        self.decoys.clear();
        self.walls.clear();
        self.lights.clear();
        self.seen.clear();
        self.fake_ball = None;
        self.last_pass = None;
        self.combo = [0; 2];
        self.since_turnover = 9.0;
        self.cue(Cue::Whistle);
        self.aim = false;
        self.kick_side = side;
        self.receiver = None;
        self.call = None;
        self.runs = [None; 10];
        self.countdown = None;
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

    /// Can the person at the mouse be this player right now? The keeper only counts
    /// while they are out playing football.
    fn playable(&self, i: usize) -> bool {
        let Some(p) = self.players.get(i) else {
            return false;
        };
        let out = p.has(Ability::RushKeeper) && !keeper::in_own_box(p.side, p.pos);
        i < 4 || (i == 4 && out && self.ball.last_side == Side::Home)
    }

    // How full the carrier's pressure bar is, from 0 to 1.
    fn strain(&self) -> f32 {
        self.ball.carrier.map_or(0.0, |c| {
            self.pressure / duel::max_pressure(&self.players[c])
        })
    }

    /// A kick as good as the player is: it leaves along one of the lines of their cone.
    fn strike(&mut self, i: usize, kick: Kick) {
        let kick = passing::stray(self, i, kick);
        if kick.shot {
            gadgets::honk(self, i);
        }
        self.kick(i, kick);
    }

    /// Kicks the ball exactly there.
    fn kick(&mut self, i: usize, kick: Kick) {
        let is_cross = !kick.shot && ai::is_cross_option(self, i, kick.to);
        let quick = self.hold_time < 0.6;
        let knuckles = self.players[i].has(Ability::Knuckleball) && kick.full_power;
        let chaos = knuckles && self.players[i].has(Ability::ChaosBall);
        let heat = self.heat(i);
        let p = &mut self.players[i];
        let goal = W * 0.5 + p.side.sign() * (W * 0.5 - 32.0);
        let limit = p.max_curl(kick.shot);
        let far_out = passing::far_out(p);
        let full = kick.shot && kick.full_power;
        let extinction = full && p.has(Ability::Extinction);
        let comet = full && far_out && p.has(Ability::Comet) || extinction;
        let cannon = full && p.has(Ability::DragonOfDarkness);
        let charged = kick.shot && p.using(powers::Power::Overcharge);
        // How far the ball has to go to the goal line, whatever it was aimed at.
        let way = kick.to - p.pos;
        let steps = ((goal - p.pos.x) / way.x).clamp(0.0, 20.0);
        let range = way.length() * steps;
        let bends = full && !knuckles && !comet && !kick.header && steps > 0.0;
        let prism = match bends {
            true if p.has(Ability::Refraction) => 2,
            true if p.has(Ability::DragonOfLight) => 1,
            _ => 0,
        };
        let straight = knuckles || comet || prism > 0;
        let bow = if straight {
            0.0
        } else {
            kick.bow.clamp(-limit, limit)
        };
        // Through a prism it sets off for one corner and goes in at the other.
        let ends = p.pos + way * steps;
        let toward = if prism == 1 {
            dragons::wrong_corner(ends)
        } else {
            kick.to
        };
        let direction = Vec2::from_angle(bow).rotate(ai::nrm(toward - p.pos));
        let light = !kick.shot && p.has(Ability::DragonOfLight);
        let glow = if cannon {
            Glow::Dark
        } else if prism > 0 {
            Glow::Prism
        } else if charged {
            Glow::Charged
        } else if light {
            Glow::Light
        } else if kick.shot && p.on_fire() {
            Glow::Ember
        } else {
            Glow::None
        };
        let mut speed = kick.speed;
        if light {
            speed *= 1.2;
        }
        if charged {
            p.power_left = 0.0;
            speed *= 1.45;
        }
        if cannon {
            speed *= 1.22;
        }
        if kick.shot {
            if p.has(Ability::Maestro) {
                speed *= 0.75;
            }
            if p.has(Ability::FirstTime) && quick {
                speed *= 1.25;
            }
            if p.has(Ability::LongShot) && far_out {
                speed *= 1.2;
            }
            if p.has(Ability::RoboLeg) && kick.full_power {
                speed *= 1.3;
            }
            if bow.abs() > 0.02 {
                speed *= 0.92;
            }
            if kick.rise > 0.0 && !p.has(Ability::TopBins) {
                speed *= 0.94;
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
        let shimmer = p.has(Ability::TrickOfLight) || p.using(powers::Power::DeadEye);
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
            through: kick.through,
            is_cross,
            aerial: kick.aerial,
            aim: if knuckles {
                // Nobody knows quite where it goes, but it tends to find the goal, as
                // other shots do by homing in.
                let wild = (range / 380.0).min(1.0) * 26.0;
                let y = kick.to.y + gen_range(-wild, wild);
                let inside = ai::GOAL_HALF - BALL_R * 2.0;
                let near = y.clamp(H * 0.5 - inside, H * 0.5 + inside);
                vec2(kick.to.x, y + (near - y) * 0.7)
            } else if prism > 0 {
                ends
            } else {
                kick.to
            },
            wave: gen_range(0.0, std::f32::consts::TAU),
            rise: if kick.shot { kick.rise } else { 0.0 },
            range,
            header: kick.header,
            comet,
            meteor: comet && p.has(Ability::Meteor),
            flight: if kick.aerial {
                p.pos.distance(kick.to)
            } else {
                0.0
            },
            wobble: knuckles,
            fools_keeper: chaos && gen_range(0, 2) == 0,
            banks: p.has(Ability::BankShot),
            piercing: full && (p.has(Ability::Railgun) || cannon),
            burning: kick.shot && heat >= 5 && p.has(Ability::Inferno),
            from_hands: !kick.shot && p.protected(),
            prism,
            cannon,
            shockwave: extinction,
            shimmer: kick.shot && shimmer,
            to_light: kick.to_light,
            glow,
            ..Default::default()
        };
        strikes::begin(self, i, kick.speed);
        if kick.shot {
            rules::happened(self, i, rules::Event::Shot);
        }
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
            rules::happened(self, player, rules::Event::Interception);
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
                rules::passed(self, k, player);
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
        let passed = self.ball.carrier.is_none() && self.ball.aim_target == Some(player);
        self.players[player].feet = passed && from_teammate;
        if self.ball.carrier.is_none() {
            strikes::arrive(self, passed && from_teammate);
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
        self.ball.glow = Glow::None;
        self.ball.to_light = false;
        self.ball.cannon = false;
        self.ball.shockwave = false;
        self.auto_run = None;
        if side == Side::Away || player == self.selected {
            self.call = None;
        }
        self.fake_ball = None;
        let back_pass = self.players[player].keeper && self.players[player].feet;
        // Going back to the keeper is not a safe place to rest.
        self.possession_grace = if back_pass { 0.2 } else { 0.72 };
        self.grace_carrier = Some(player);
        if old_side != side {
            self.last_pass = None;
            self.combo[old_side.idx()] = 0;
            self.since_turnover = 0.0;
            self.stats.teams[old_side.idx()].turnovers += 1;
            rules::happened_to_all(self, side, rules::Event::Won);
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
        p.jump_timer = 0.0;
        p.stun_timer = 0.0;
        p.run_timer = 0.0;
        p.mark = None;
        p.free_sprint = 0.0;
        p.power_left = 0.0;
        p.power_ready = 0.0;
        p.light_wait = 0.0;
        p.nutmeg_open = false;
        p.aura = 0.0;
        p.iced = 0.0;
        p.feet = false;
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
