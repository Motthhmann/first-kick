mod ai;
mod controls;
mod diagnostics;
mod duel;
mod gameplay;
mod render;
mod upgrades;
mod version;

use macroquad::prelude::*;
use macroquad::rand::gen_range;

// The match always runs on this fixed-size pitch; the window only scales the picture.
const W: f32 = 1280.0;
const H: f32 = 800.0;
const PLAYER_R: f32 = 18.0;
const BALL_R: f32 = 10.5;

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
    tackle_bonus: f32,
    retention: f32,
    recovery: f32,
    slide_dir: Vec2,
    slide_timer: f32,
    slide_cooldown: f32,
    dribble_dir: Vec2,
    dribble_timer: f32,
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
            tackle_bonus: 0.,
            retention: 0.,
            recovery: 0.,
            slide_dir: Vec2::ZERO,
            slide_timer: 0.,
            slide_cooldown: 0.,
            dribble_dir: Vec2::ZERO,
            dribble_timer: 0.,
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
        }
    }

    // 1.0 at an average stamina of 5; lower is better.
    fn fatigue(&self) -> f32 {
        1.4 - self.stats.stamina * 0.08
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
    keeper_checked: bool,
    last_side: Side,
    curve: f32,
    aim_target: Option<usize>,
    kicker: Option<usize>,
    kick_pos: Vec2,
    is_cross: bool,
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
    Iq,
    Composure,
    Dive,
    Hands,
    Height,
    Agility,
    Reaction,
}

#[derive(Clone, Copy)]
enum UpgradeEffect {
    ShotPower,
    ShotCurve,
    PassSpeed,
    PassCurve,
    CloseControl,
    Retention,
    TackleReach,
    TackleBonus,
    Sprint,
    Recovery,
    Awareness,
    Composure,
    KeeperDive,
    KeeperHands,
    KeeperOutlet,
    KeeperSweep,
    KeeperReach,
    KeeperAgility,
    KeeperRead,
    KeeperReaction,
}

#[derive(Clone, Copy)]
struct Upgrade {
    title: &'static str,
    detail: &'static str,
    stat: UpgradeStat,
    effect: UpgradeEffect,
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
    cards: Vec<Upgrade>,
    pending_target: Option<usize>,
    aim: bool,
    charge: f32,
    hover_candidate: Option<usize>,
    hover_time: f32,
    hovered_receiver: Option<usize>,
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
    // Both teams are played by the computer.
    autoplay: bool,
    stats: diagnostics::MatchStats,
    show_stats: bool,
    stats_saved: bool,
}

impl Game {
    fn new(w: f32, h: f32) -> Self {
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
        place_players(&mut players, w, h);
        Self {
            players,
            ball: Ball {
                pos: vec2(w * 0.5, h * 0.5),
                vel: Vec2::ZERO,
                carrier: None,
                is_shot: false,
                keeper_checked: false,
                last_side: Side::Home,
                curve: 0.,
                aim_target: None,
                kicker: None,
                kick_pos: Vec2::ZERO,
                is_cross: false,
            },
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
            hover_candidate: None,
            hover_time: 0.,
            hovered_receiver: None,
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
            autoplay: false,
            stats: Default::default(),
            show_stats: false,
            stats_saved: false,
        }
    }

    fn reset_kickoff(&mut self, w: f32, h: f32, side: Side) {
        place_players(&mut self.players, w, h);
        let kicker = if side == Side::Home {
            self.selected.min(3)
        } else {
            5
        };
        self.players[kicker].pos = vec2(w * 0.5, h * 0.5);
        self.ball.pos = self.players[kicker].pos;
        self.ball.vel = Vec2::ZERO;
        self.ball.carrier = Some(kicker);
        self.ball.is_shot = false;
        self.ball.keeper_checked = false;
        self.ball.last_side = side;
        self.ball.curve = 0.;
        self.ball.aim_target = None;
        self.kick_side = side;
        self.hover_candidate = None;
        self.hovered_receiver = None;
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

    fn kick(&mut self, i: usize, velocity: Vec2, shot: bool, target: Option<usize>) {
        let is_cross = target.is_some_and(|t| ai::is_cross_option(self, i, t));
        let p = &mut self.players[i];
        let direction = ai::nrm(velocity);
        p.kick_timer = 0.28;
        p.facing = direction;
        let team = &mut self.stats.teams[p.side.idx()];
        if shot {
            team.shots += 1;
            team.central_shots += diagnostics::is_central(p.pos) as u32;
        } else {
            team.passes += 1;
            team.crosses += is_cross as u32;
        }
        self.ball = Ball {
            pos: p.pos + direction * (PLAYER_R + BALL_R + 2.0),
            vel: velocity,
            carrier: None,
            is_shot: shot,
            keeper_checked: false,
            last_side: p.side,
            curve: if shot { p.shot_curve } else { p.pass_curve },
            aim_target: target,
            kicker: Some(i),
            kick_pos: p.pos,
            is_cross,
        };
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
        if self.ball.carrier.is_none() && self.ball.aim_target.is_some() && from_teammate {
            let team = &mut self.stats.teams[side.idx()];
            team.passes_done += 1;
            team.crosses_done += self.ball.is_cross as u32;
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
        self.ball.keeper_checked = false;
        self.ball.aim_target = None;
        self.possession_grace = 0.72;
        self.grace_carrier = Some(player);
        if old_side != side {
            self.possession_note = if side == Side::Home {
                "BALL WON!"
            } else {
                "BALL LOST!"
            }
            .to_owned();
            self.possession_note_timer = 1.05;
            if side == Side::Home {
                self.phrase(
                    "OURS!",
                    Some(player),
                    self.players[player].pos,
                    Color::from_rgba(196, 255, 174, 255),
                );
            } else {
                self.phrase(
                    "THEY'VE NICKED IT!",
                    Some(player),
                    self.players[player].pos,
                    Color::from_rgba(255, 193, 183, 255),
                );
            }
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

fn place_players(players: &mut [Player], w: f32, h: f32) {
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
        p.pos = vec2(w * q.x, h * q.y);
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
    let mut game = Game::new(W, H);
    game.reset_kickoff(W, H, Side::Home);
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
        let dt = get_frame_time().min(0.04) * 0.66;
        if !render::handle_phase_click(&mut game, W, H) {
            controls::handle_inputs(&mut game, dt);
            let (movement, sprint) = controls::movement_input();
            gameplay::update_game(&mut game, movement, sprint, dt, W, H);
        }

        if game.phase == Phase::Finished && !game.stats_saved {
            game.stats_saved = true;
            diagnostics::save("played", &[game.stats]);
        }
        if is_key_pressed(KeyCode::F3) {
            game.show_stats = !game.show_stats;
        }

        render::draw_game(&game);
        next_frame().await;
    }
}
