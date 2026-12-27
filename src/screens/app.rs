//! The game around the match: which screen is open, the run in progress and the
//! options that carry over between them.
use crate::career::Career;
use crate::cup::Cup;
use crate::results::{After, Go};
use crate::season::{Saved, Season};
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
    /// Which league to play, and going on with the one that is being played.
    Campaign,
    Academy,
    Album,
    Settings,
    Help,
    News,
    Credits,
    Ball,
    /// For testers.
    Lab,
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
    pub(crate) board: Board,
    /// What shows after the last match.
    pub(crate) after: After,
    /// Everything that is kept for good.
    pub(crate) career: Career,
    /// A season while the cup is being played, or the other way round.
    parked: Option<Game>,
    /// Who plays next season.
    pub(crate) five: Loadout,
    pub(crate) club: club::Desk,
    pub(crate) road: route::Road,
    pub(crate) lab: debug::Lab,
    pub(crate) album_page: usize,
    /// Asked once already whether the season should really end.
    pub(crate) sure: bool,
    /// Which page of the pause menu is open.
    pub(crate) pause_page: usize,
    pub(crate) help_page: usize,
    /// Which cards the help lists.
    pub(crate) shelf: usize,
    pub(crate) settings_page: usize,
    pub(crate) licence: usize,
    pub(crate) scroll: f32,
    pub(crate) news_page: usize,
    /// The password for the test tools, while it is typed.
    pub(crate) password: Option<String>,
    /// A word about what just happened on a menu.
    pub(crate) note: String,
    pub(crate) quit: bool,
    pub(crate) sounds: Sounds,
}

/// The line-up with the names a seed gives it.
fn named(loadout: &Loadout, seed: &Seed) -> Loadout {
    let mut loadout = loadout.clone();
    loadout.draw_people(seed);
    loadout
}

/// Two computer teams, so the menu shows the game itself.
fn demo_match(settings: &Settings) -> Game {
    let seed = Seed::random();
    let mut demo = Game::start(&named(&Loadout::default(), &seed), settings, seed);
    demo.stage = gen_range(1, RUN_LENGTH + 1);
    demo.ground = grounds::Ground::at(gen_range(0, worlds::WORLDS.len()));
    teams::line_up(&mut demo);
    demo.autoplay = true;
    demo.settings.shouts = false;
    demo.kick_off();
    demo
}

impl App {
    pub(crate) fn new() -> Self {
        let (settings, loadout) = settings::load();
        let career = Career::load();
        let seed = Seed::random();
        let loadout = named(&loadout, &seed);
        balls::choose(settings.ball);
        let cup = career.cup.as_ref().and_then(|c| c.game(&settings));
        Self {
            ui: Ui::default(),
            screen: Screen::Menu,
            back: Screen::Menu,
            game: cup.unwrap_or_else(|| Game::start(&loadout, &settings, seed)),
            demo: demo_match(&settings),
            loadout,
            settings,
            board: Board::default(),
            after: After::default(),
            career,
            parked: None,
            five: Loadout::default(),
            club: Default::default(),
            road: Default::default(),
            lab: Default::default(),
            album_page: 0,
            sure: false,
            pause_page: 0,
            help_page: 0,
            shelf: 1,
            settings_page: 0,
            licence: 0,
            scroll: 0.0,
            news_page: 0,
            password: None,
            note: String::new(),
            quit: false,
            sounds: Sounds::default(),
        }
    }

    pub(crate) fn open(&mut self, screen: Screen) {
        // A test match belongs to the test tools. Everything else is about the real run.
        if matches!(
            screen,
            Screen::Menu | Screen::Campaign | Screen::Academy | Screen::Album
        ) {
            debug::take_up(self, false);
        }
        if !matches!(screen, Screen::Menu | Screen::Match) {
            self.back = self.screen;
        }
        self.screen = screen;
        self.scroll = 0.0;
        self.sure = false;
        self.ui.reset();
    }

    /// The run stays as it is and can be continued.
    pub(crate) fn go_to_menu(&mut self) {
        self.game.paused = self.game.phase == Phase::Playing;
        self.open(Screen::Menu);
    }

    /// Back to the team sheet for a run with this seed.
    pub(crate) fn new_run(&mut self, seed: Seed) {
        self.take_up(false);
        self.loadout = named(&self.loadout, &seed);
        self.game = Game::start(&self.loadout, &self.settings, seed);
        self.board = Board::default();
        if self.career.cup.take().is_some() {
            self.career.save();
        }
        self.open(Screen::Match);
    }

    /// Whether what is being played is a season and not the cup.
    pub(crate) fn in_season(&self) -> bool {
        self.game.season.is_some()
    }

    /// Gets out the season, or the cup, and puts the other one away for later.
    pub(crate) fn take_up(&mut self, season: bool) {
        if self.in_season() == season {
            return;
        }
        let other = self.parked.take().or_else(|| {
            let saved = self.career.season.as_ref().filter(|_| season);
            saved.and_then(|s| s.game(&self.settings))
        });
        let other = other
            .unwrap_or_else(|| Game::start(&self.loadout, &self.settings, self.game.seed.clone()));
        self.parked = Some(std::mem::replace(&mut self.game, other));
        self.use_settings();
        self.board = Board::default();
    }

    // The cup run, open or put away.
    fn cup(&self) -> Option<&Game> {
        let games = [Some(&self.game), self.parked.as_ref()];
        games.into_iter().flatten().find(|g| g.season.is_none())
    }

    /// Whether there is a cup run to go on with.
    pub(crate) fn cup_in_progress(&self) -> bool {
        // One that was closed during its first match waits on the team sheet again.
        self.career.cup.is_some() || self.cup().is_some_and(Game::in_progress)
    }

    /// "Quarter-final against Cloud Nine".
    pub(crate) fn cup_standing(&self) -> String {
        self.cup().map_or(String::new(), |g| {
            format!("{} against {}", g.round(), g.opponent().name)
        })
    }

    /// Goes on with the cup, or begins another.
    pub(crate) fn resume_cup(&mut self) {
        self.take_up(false);
        if self.game.phase == Phase::Summary {
            self.new_run(Seed::random());
        } else {
            self.open(Screen::Match);
        }
    }

    /// Starts picking five for a season in this league.
    pub(crate) fn new_season(&mut self, league: usize, seed: Seed) {
        self.take_up(true);
        self.five = self.career.academy.best_five();
        self.five.team = self.loadout.team.clone();
        self.five.formation = self.loadout.formation;
        self.sign_up(league, seed);
        self.board = Board::default();
        self.open(Screen::Match);
    }

    // The season as it would be with the five there are now.
    fn sign_up(&mut self, league: usize, seed: Seed) {
        let mut game = Game::start(&self.five, &self.settings, seed.clone());
        let mut season = Season::draw(seed, league, self.career.academy.seasons + 1);
        season.replays = self.career.academy.replays();
        season::begin(&mut game, season);
        game.phase = Phase::Signing;
        teams::line_up(&mut game);
        self.game = game;
    }

    /// The same league, drawn from another seed.
    pub(crate) fn reseed(&mut self, seed: Seed) {
        match self.game.season.as_ref().map(|s| s.league) {
            Some(league) => self.sign_up(league, seed),
            None => self.new_run(seed),
        }
    }

    /// Goes on with the season that is being played. False if there is none after all.
    pub(crate) fn resume_season(&mut self) -> bool {
        self.take_up(true);
        if self.in_season() && self.game.phase != Phase::Signing {
            self.open(Screen::Match);
            return true;
        }
        self.leave_season();
        self.career.season = None;
        self.career.save();
        false
    }

    /// Breaks the season off. The five come home as if they had lost.
    pub(crate) fn give_up(&mut self) {
        self.take_up(true);
        if self.in_season() {
            self.close_season();
        }
        self.career.season = None;
        self.leave_season();
    }

    /// Everybody is there: off they go.
    pub(crate) fn set_off(&mut self) {
        self.career.academy.hand_out_boots(&mut self.game);
        self.game.phase = Phase::Route;
        self.game.locked = upgrades::locked();
        self.keep_season();
        self.ui.reset();
    }

    /// Writes down where the season stands.
    pub(crate) fn keep_season(&mut self) {
        if let Some(season) = &self.game.season {
            self.career.season = Some(Saved::of(season, &self.game));
        }
        self.career.save();
    }

    /// Writes down where the cup run stands, or that it is over.
    pub(crate) fn keep_cup(&mut self) {
        if !self.in_season() && !self.game.test {
            self.career.cup = Cup::of(&self.game);
            self.career.save();
        }
    }

    /// Whoever played goes back to the academy, and is done playing.
    pub(crate) fn close_season(&mut self) {
        self.career.academy.come_home(&self.game.players[..5]);
        self.career.season = None;
        self.career.save();
    }

    /// Puts a season that is over out of sight.
    pub(crate) fn leave_season(&mut self) {
        self.take_up(false);
        self.parked = None;
    }

    /// The line-up changed before the first match: build the squad again.
    pub(crate) fn rebuild_squad(&mut self) {
        let seed = self.game.seed.clone();
        match self.game.season.as_ref().map(|s| s.league) {
            Some(league) => self.sign_up(league, seed),
            None => self.game = Game::start(&self.loadout, &self.settings, seed),
        }
    }

    /// The five that the team sheet changes.
    pub(crate) fn lineup(&mut self) -> &mut Loadout {
        if self.in_season() {
            &mut self.five
        } else {
            &mut self.loadout
        }
    }

    pub(crate) fn save(&self) {
        settings::save(&self.settings, &self.loadout);
    }

    /// Options changed: use them from now on and remember them.
    pub(crate) fn apply_settings(&mut self) {
        balls::choose(self.settings.ball);
        self.use_settings();
        self.save();
    }

    /// Tells the match that is out about the options, which may have changed meanwhile.
    pub(crate) fn use_settings(&mut self) {
        let difficulty = self.game.settings.difficulty;
        self.game.settings = self.settings;
        if self.game.test {
            // Set in the test tools, and only for that match.
            self.game.settings.difficulty = difficulty;
        }
        self.game.quick_switch_mode = if self.settings.switch_to_cursor {
            QuickSwitchMode::Cursor
        } else {
            QuickSwitchMode::Ball
        };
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
    }

    /// A match is over: counts what was done in it, and pays for it.
    fn after_match(&mut self) {
        if self.game.test {
            return;
        }
        let title = self.game.winner == Some(Side::Home) && self.game.is_final();
        if title && !self.in_season() {
            self.settings.cups += 1;
            self.game.settings.cups = self.settings.cups;
            self.save();
        }
        let prizes = self.career.record(unlocks::deeds(&self.game));
        let coins = season::settle(&mut self.game);
        self.career.coins += coins;
        let lost = self.game.winner == Some(Side::Away);
        let over = |s: &Season| s.is_won() || (lost && !s.again);
        if self.game.season.as_ref().is_some_and(over) {
            self.close_season();
        }
        self.after = After {
            theirs: false,
            coins,
            prizes,
        };
        unlocks::apply(&self.career);
        self.game.locked = upgrades::locked();
        if !self.in_season() {
            self.keep_cup();
        } else if self.career.season.is_some() {
            self.keep_season();
        } else {
            self.career.save();
        }
        self.ui.reset();
    }

    fn run_match(&mut self, dt: f32) {
        match self.game.phase {
            Phase::TeamSheet | Phase::Signing => return team_sheet::show(self),
            Phase::Route => return route::show(self),
            _ => {}
        }
        // What the test tools have switched on, how many steps a frame, and how long.
        let (steps, share) = if self.career.tester {
            self.lab.cheats.apply(&mut self.game);
            let (_, steps, share) = debug::PACES[self.lab.cheats.pace];
            (steps, share)
        } else {
            (1, 1.0)
        };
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
            let dt = dt * game.match_speed * share;
            let (movement, sprint) = controls::movement_input();
            for _ in 0..steps {
                gameplay::update_game(game, movement, sprint, dt);
            }
            if let Some(stats) = game.finished.take() {
                if !game.test {
                    diagnostics::save("played", &[stats]);
                }
                self.after_match();
            }
        }
        let game = &mut self.game;
        if is_key_pressed(KeyCode::F3) {
            game.show_stats = !game.show_stats;
        }
        render::draw_game(game);
        render::explain_hud(&mut self.ui, game);
        if game.paused {
            pause::show(self);
            return;
        }
        if debug::test_is_over(self) {
            return;
        }
        let game = &mut self.game;
        match results::show(&mut self.ui, game, &mut self.after) {
            Go::Stay => debug::after_the_show(self),
            Go::Menu => self.open(Screen::Menu),
            Go::NewRun => self.new_run(Seed::random()),
            Go::SameSeed => self.new_run(self.game.seed.clone()),
            Go::Again => {
                upgrades::same_match(&mut self.game);
                self.keep_season();
            }
            Go::Academy => {
                self.leave_season();
                self.open(Screen::Academy);
            }
        }
        if self.game.phase == Phase::Route {
            // Somebody just got a card.
            self.keep_season();
        }
        let next = self.game.phase == Phase::TeamSheet && self.game.stage > 1;
        let ended = self.game.phase == Phase::Summary && self.career.cup.is_some();
        if next || ended {
            self.keep_cup();
        }
    }

    /// One frame: read the devices, move things on and draw.
    pub(crate) fn frame(&mut self) {
        let dt = get_frame_time().min(0.04) * self.settings.tempo();
        self.ui.begin();
        if self.career.tester && is_key_pressed(KeyCode::F10) {
            match self.screen {
                Screen::Lab => debug::to_the_pitch(self),
                _ => debug::open(self),
            }
        }
        match self.screen {
            Screen::Menu => {
                self.update_demo(dt);
                home::main_menu(self);
            }
            Screen::Match => self.run_match(dt),
            Screen::Campaign => campaign::show(self),
            Screen::Academy => club::show(self),
            Screen::Album => album::show(self),
            Screen::Settings => menu::settings_screen(self),
            Screen::Help => help::help(self),
            Screen::News => home::news(self),
            Screen::Credits => menu::credits(self),
            Screen::Ball => menu::ball_screen(self),
            Screen::Lab => debug::show(self),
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
    crate::luck::srand(macroquad::miniquad::date::now() as u64);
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
    app.career.save();
}
