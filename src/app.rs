//! The game around the match: which screen is open, the run in progress and the
//! options that carry over between them.
use super::*;
use crate::results::Go;
use crate::settings::Settings;
use crate::squad::Loadout;
use crate::team_sheet::Board;
use crate::ui::Ui;
use macroquad::rand::gen_range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Screen {
    Menu,
    /// The run, from the team sheet to the summary.
    Match,
    Settings,
    Help,
    Credits,
}

pub(super) struct App {
    pub(super) ui: Ui,
    pub(super) screen: Screen,
    /// Where Settings and Help lead back to.
    pub(super) back: Screen,
    pub(super) game: Game,
    pub(super) loadout: Loadout,
    pub(super) settings: Settings,
    /// The computer match that plays behind the main menu.
    pub(super) demo: Game,
    /// Which part of it is in view: 0 is the left end, 1 the right.
    pub(super) demo_view: f32,
    pub(super) board: Board,
    /// The other team's table is open at full time.
    pub(super) theirs: bool,
    pub(super) help_page: usize,
    pub(super) licence: usize,
    pub(super) scroll: f32,
    pub(super) quit: bool,
}

/// Two computer teams, so the menu shows the game itself.
fn demo_match(settings: &Settings) -> Game {
    let mut fixtures = teams::draw_fixtures();
    fixtures.swap(2, gen_range(0, RUN_LENGTH));
    let mut demo = Game::start(&Loadout::with_new_names(), settings, fixtures);
    demo.stage = 3;
    teams::line_up(&mut demo);
    demo.autoplay = true;
    demo.settings.shouts = false;
    demo.kick_off();
    demo
}

impl App {
    pub(super) fn new() -> Self {
        let (settings, loadout) = settings::load();
        Self {
            ui: Ui::default(),
            screen: Screen::Menu,
            back: Screen::Menu,
            game: Game::start(&loadout, &settings, teams::draw_fixtures()),
            demo: demo_match(&settings),
            demo_view: 0.5,
            loadout,
            settings,
            board: Board::default(),
            theirs: false,
            help_page: 0,
            licence: 0,
            scroll: 0.0,
            quit: false,
        }
    }

    pub(super) fn open(&mut self, screen: Screen) {
        if matches!(screen, Screen::Settings | Screen::Help | Screen::Credits) {
            self.back = self.screen;
        }
        self.screen = screen;
        self.scroll = 0.0;
        self.ui.reset();
    }

    /// The run stays as it is and can be continued.
    pub(super) fn go_to_menu(&mut self) {
        self.game.paused = self.game.phase == Phase::Playing;
        self.open(Screen::Menu);
    }

    pub(super) fn new_run(&mut self) {
        self.game = Game::start(&self.loadout, &self.settings, teams::draw_fixtures());
        self.board = Board::default();
        self.open(Screen::Match);
    }

    /// The line-up changed before the first match: build the squad again.
    pub(super) fn rebuild_squad(&mut self) {
        let fixtures = self.game.fixtures;
        self.game = Game::start(&self.loadout, &self.settings, fixtures);
    }

    pub(super) fn save(&self) {
        settings::save(&self.settings, &self.loadout);
    }

    /// Options changed: use them from now on and remember them.
    pub(super) fn apply_settings(&mut self) {
        self.game.settings = self.settings;
        self.game.quick_switch_mode = if self.settings.switch_to_cursor {
            QuickSwitchMode::Cursor
        } else {
            QuickSwitchMode::Ball
        };
        self.save();
    }

    pub(super) fn update_demo(&mut self, dt: f32) {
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

    fn run_match(&mut self, dt: f32) {
        if self.game.phase == Phase::TeamSheet {
            team_sheet::show(self);
            return;
        }
        let game = &mut self.game;
        let escape = is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape);
        if escape && game.phase == Phase::Playing {
            game.paused = !game.paused;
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
            }
        }
        if is_key_pressed(KeyCode::F3) {
            game.show_stats = !game.show_stats;
        }
        render::draw_game(game);
        if game.paused {
            menu::pause(self);
            return;
        }
        match results::show(&mut self.ui, game, &mut self.theirs) {
            Go::Stay => {}
            Go::Menu => self.open(Screen::Menu),
            Go::NewRun => self.new_run(),
        }
    }

    /// One frame: read the devices, move things on and draw.
    pub(super) fn frame(&mut self) {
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
        }
        // During play nothing may cover the pitch, not even for a moment.
        if self.screen != Screen::Match || self.game.phase != Phase::Playing {
            self.ui.fade_in();
        }
    }
}

pub(super) async fn play() {
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    let mut app = App::new();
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
