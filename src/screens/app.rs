//! The game around the match: which screen is open, the run in progress and the
//! options that carry over between them.
use crate::results::Go;
use crate::seed::Seed;
use crate::settings::Settings;
use crate::sound::Sounds;
use crate::squad::Loadout;
use crate::team_sheet::Board;
use crate::ui::Ui;
use crate::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Screen {
    Menu,
    /// The run, from the team sheet to the summary.
    Match,
    Settings,
    Help,
    Credits,
    Ball,
}

pub(crate) struct App {
    pub(crate) ui: Ui,
    pub(crate) screen: Screen,
    /// Where Settings and Help lead back to.
    pub(crate) back: Screen,
    pub(crate) game: Game,
    pub(crate) loadout: Loadout,
    pub(crate) settings: Settings,
    /// The computer match that plays behind the main menu.
    pub(crate) demo: Game,
    /// Which part of it is in view: 0 is the left end, 1 the right.
    pub(crate) demo_view: f32,
    pub(crate) board: Board,
    /// The other team's table is open at full time.
    pub(crate) theirs: bool,
    pub(crate) help_page: usize,
    pub(crate) settings_page: usize,
    pub(crate) licence: usize,
    pub(crate) scroll: f32,
    pub(crate) quit: bool,
    pub(crate) sounds: Sounds,
}

/// The line-up with the names a seed gives it.
fn named(loadout: &Loadout, seed: &Seed) -> Loadout {
    let mut loadout = loadout.clone();
    loadout.rename_all(seed);
    loadout
}

/// Two computer teams, so the menu shows the game itself.
fn demo_match(settings: &Settings) -> Game {
    let seed = Seed::random();
    let mut demo = Game::start(&named(&Loadout::default(), &seed), settings, seed);
    demo.stage = gen_range(1, RUN_LENGTH + 1);
    teams::line_up(&mut demo);
    demo.autoplay = true;
    demo.settings.shouts = false;
    demo.kick_off();
    demo
}

impl App {
    pub(crate) fn new() -> Self {
        let (settings, loadout) = settings::load();
        let seed = Seed::random();
        let loadout = named(&loadout, &seed);
        balls::choose(settings.ball);
        Self {
            ui: Ui::default(),
            screen: Screen::Menu,
            back: Screen::Menu,
            game: Game::start(&loadout, &settings, seed),
            demo: demo_match(&settings),
            demo_view: 0.5,
            loadout,
            settings,
            board: Board::default(),
            theirs: false,
            help_page: 0,
            settings_page: 0,
            licence: 0,
            scroll: 0.0,
            quit: false,
            sounds: Sounds::default(),
        }
    }

    pub(crate) fn open(&mut self, screen: Screen) {
        if !matches!(screen, Screen::Menu | Screen::Match) {
            self.back = self.screen;
        }
        self.screen = screen;
        self.scroll = 0.0;
        self.ui.reset();
    }

    /// The run stays as it is and can be continued.
    pub(crate) fn go_to_menu(&mut self) {
        self.game.paused = self.game.phase == Phase::Playing;
        self.open(Screen::Menu);
    }

    /// Back to the team sheet for a run with this seed.
    pub(crate) fn new_run(&mut self, seed: Seed) {
        self.loadout = named(&self.loadout, &seed);
        self.game = Game::start(&self.loadout, &self.settings, seed);
        self.board = Board::default();
        self.open(Screen::Match);
    }

    /// The line-up changed before the first match: build the squad again.
    pub(crate) fn rebuild_squad(&mut self) {
        let seed = self.game.seed.clone();
        self.game = Game::start(&self.loadout, &self.settings, seed);
    }

    pub(crate) fn save(&self) {
        settings::save(&self.settings, &self.loadout);
    }

    /// Options changed: use them from now on and remember them.
    pub(crate) fn apply_settings(&mut self) {
        balls::choose(self.settings.ball);
        self.game.settings = self.settings;
        self.game.quick_switch_mode = if self.settings.switch_to_cursor {
            QuickSwitchMode::Cursor
        } else {
            QuickSwitchMode::Ball
        };
        self.save();
    }

    pub(crate) fn update_demo(&mut self, dt: f32) {
        let demo = &mut self.demo;
        match demo.phase {
            Phase::ChoosePlayer => {
                demo.phase = Phase::Playing;
                demo.reset_kickoff(demo.kick_side);
            }
            Phase::FullTime => *demo = demo_match(&self.settings),
            _ => {}
        }
        gameplay::update_game(&mut self.demo, Vec2::ZERO, false, dt);
        let ball = (self.demo.ball.pos.x / W).clamp(0.0, 1.0);
        self.demo_view += (ball - self.demo_view) * (dt * 1.2).min(1.0);
    }

    /// Winning the last match of a run is worth remembering for good.
    fn count_cup(&mut self) {
        if self.game.winner == Some(Side::Home) && self.game.is_final() {
            self.settings.cups += 1;
            self.game.settings.cups = self.settings.cups;
            self.save();
        }
    }

    fn run_match(&mut self, dt: f32) {
        if self.game.phase == Phase::TeamSheet {
            team_sheet::show(self);
            return;
        }
        let game = &mut self.game;
        let escape = is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape);
        if escape && game.phase == Phase::Playing {
            if game.paused {
                game.resume();
            } else {
                game.paused = true;
            }
            game.mouse_busy = true;
            self.ui.reset();
        }
        if !game.paused {
            controls::handle_inputs(game, dt);
            game.match_speed = abilities::match_speed(game, dt);
            let dt = dt * game.match_speed;
            let (movement, sprint) = controls::movement_input();
            gameplay::update_game(game, movement, sprint, dt);
            if let Some(stats) = game.finished.take() {
                diagnostics::save("played", &[stats]);
                self.theirs = false;
                self.ui.reset();
                self.count_cup();
            }
        }
        let game = &mut self.game;
        if is_key_pressed(KeyCode::F3) {
            game.show_stats = !game.show_stats;
        }
        render::draw_game(game);
        render::explain_hud(&mut self.ui, game);
        if game.paused {
            menu::pause(self);
            return;
        }
        match results::show(&mut self.ui, game, &mut self.theirs) {
            Go::Stay => {}
            Go::Menu => self.open(Screen::Menu),
            Go::NewRun => self.new_run(Seed::random()),
            Go::SameSeed => self.new_run(self.game.seed.clone()),
        }
    }

    /// One frame: read the devices, move things on and draw.
    pub(crate) fn frame(&mut self) {
        let dt = get_frame_time().min(0.04) * self.settings.tempo();
        self.ui.begin();
        match self.screen {
            Screen::Menu => {
                self.update_demo(dt);
                menu::main_menu(self);
            }
            Screen::Match => self.run_match(dt),
            Screen::Settings => menu::settings_screen(self),
            Screen::Help => menu::help(self),
            Screen::Credits => menu::credits(self),
            Screen::Ball => menu::ball_screen(self),
        }
        self.ui.draw_tip();
        // During play nothing may cover the pitch, not even for a moment.
        if self.screen != Screen::Match || self.game.phase != Phase::Playing {
            self.ui.fade_in();
        }
        self.play_sounds();
    }

    fn play_sounds(&mut self) {
        let mut cues = std::mem::take(&mut self.ui.cues);
        cues.append(&mut self.game.cues);
        // The match behind the menu is only watched.
        self.demo.cues.clear();
        self.sounds.play(&cues, &self.settings);
        let level = if self.screen == Screen::Match {
            sound::excitement(&self.game)
        } else {
            0.12
        };
        self.sounds.crowd(level, &self.settings);
    }
}

pub(crate) async fn play() {
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    let mut app = App::new();
    app.sounds = Sounds::load().await;
    if app.settings.fullscreen {
        set_fullscreen(true);
    }
    while !app.quit {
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
        app.ui.read_input();
        app.frame();
        next_frame().await;
    }
    app.save();
}
