//! The test tools: hand out anything, change how both teams think, and jump to any match,
//! ground, stop or scene. They open with a password in the settings. This file has the
//! frame, what stays switched on during a match, and the small widgets the pages are made
//! of. The pages are in `debug_match.rs` and `debug_career.rs`.
use crate::ai::Weights;
use crate::app::{App, Screen};
use crate::debug_career::{academy, seasons, unlocked};
use crate::debug_match::{matches, numbers, people, scenes, thinking};
use crate::diagnostics::MatchStats;
use crate::mind::Skill;
use crate::seed::Seed;
use crate::stage::fit;
use crate::ui::draw_text;
use crate::ui::*;
use crate::*;

type Page = (&'static str, &'static str, fn(&mut App));

const PAGES: [Page; 9] = [
    (
        "Players",
        "Cards, stats, traits and classes of all ten",
        people,
    ),
    ("Match", "Who, where and how it goes", matches),
    ("Thinking", "What goes on in both teams' heads", thinking),
    (
        "Season",
        "The road, coins and everything that can happen",
        seasons,
    ),
    ("Academy", "People, coaches and buildings", academy),
    (
        "Unlocks",
        "Press one to earn it, or to lock it again",
        unlocked,
    ),
    ("Scenes", "After a goal, and after the last whistle", scenes),
    ("Numbers", "What the matches come to", numbers),
    ("Versions", "What changed when", versions),
];

/// Where a page may draw.
pub(crate) const AREA: Rect = Rect::new(236.0, 96.0, 1012.0, 616.0);

/// How fast a match can run: what it says, how many steps a frame, and how long each is.
pub(crate) const PACES: [(&str, usize, f32); 6] = [
    ("Real", 1, 1.0),
    ("1/4", 1, 0.25),
    ("1/2", 1, 0.5),
    ("x2", 2, 1.0),
    ("x4", 4, 1.0),
    ("x8", 8, 1.0),
];

/// What stays switched on while a match is played.
#[derive(Default)]
pub(crate) struct Cheats {
    /// Abilities recover at once.
    pub(crate) ready: bool,
    /// Nobody of yours gets tired.
    pub(crate) fresh: bool,
    /// The ground is always up to something.
    pub(crate) wild: bool,
    /// The clock stands still, here.
    pub(crate) clock: Option<f32>,
    pub(crate) pace: usize,
    /// How a side thinks, if somebody changed it. A new match would put it back.
    pub(crate) skill: [Option<Skill>; 2],
    pub(crate) weights: [Option<Weights>; 2],
    /// Whose way of playing a side has taken over.
    pub(crate) system: [Option<usize>; 2],
}

impl Cheats {
    /// Called before every step of a match.
    pub(crate) fn apply(&self, game: &mut Game) {
        for p in &mut game.players[..5] {
            if self.ready {
                p.power_wait = 0.0;
            }
            if self.fresh {
                p.stamina_now = 100.0;
            }
        }
        if let Some(clock) = self.clock {
            game.time_left = clock;
        }
        if self.wild {
            stir(game, 1.5);
        }
        for side in 0..2 {
            if let Some(skill) = self.skill[side] {
                game.skill[side] = skill;
            }
            if let Some(weights) = self.weights[side] {
                game.weights[side] = weights;
            }
        }
    }
}

/// Whatever a ground does now and then, it does within so many seconds.
pub(crate) fn stir(game: &mut Game, seconds: f32) {
    let ground = &mut game.ground;
    ground.next = ground.next.min(seconds);
    if ground.train_front().is_none() {
        ground.train = ground.train.min(seconds);
    }
}

/// What was going on before a scene was put on for show.
pub(crate) struct Kept {
    pub(crate) phase: Phase,
    pub(crate) winner: Option<Side>,
    pub(crate) stage: usize,
    pub(crate) autoplay: bool,
}

/// Matches the computer plays against itself, one a frame.
pub(crate) struct Rematches {
    /// Against everybody in turn, and not only whoever is waiting.
    pub(crate) everybody: bool,
    pub(crate) left: usize,
    pub(crate) played: Vec<(usize, Option<Side>, MatchStats)>,
}

#[derive(Default)]
pub(crate) struct Lab {
    pub(crate) page: usize,
    /// Which of the ten the first page is about, and what of them.
    pub(crate) who: usize,
    pub(crate) sheet: usize,
    pub(crate) shelf: usize,
    pub(crate) cheats: Cheats,
    pub(crate) kept: Option<Kept>,
    pub(crate) rematches: Option<Rematches>,
    /// Asked once whether everything should really go.
    pub(crate) sure: bool,
    /// A season starts with signing the five, and not right away.
    pub(crate) sign_first: bool,
    pub(crate) note: String,
    /// The pages change the real run instead of the test match.
    pub(crate) real: bool,
    // The one of the two that is not out right now, with what was switched on in it.
    aside: Option<Game>,
    other_cheats: Cheats,
    // Opened in the middle of a match, and whether that was the test match.
    came: Option<bool>,
    // Which slider is being pulled.
    grabbed: Option<Vec2>,
}

/// Opens the tools, and holds the match that is on.
pub(crate) fn open(app: &mut App) {
    end_the_show(app);
    app.game.paused = app.game.phase == Phase::Playing;
    app.lab.came = (app.screen == Screen::Match).then_some(app.game.test);
    app.open(Screen::Lab);
}

/// Gets out the test match, or the real run, and puts the other one away untouched.
pub(crate) fn take_up(app: &mut App, test: bool) {
    if app.game.test == test {
        return;
    }
    end_the_show(app);
    let other = app.lab.aside.take();
    let other = other.unwrap_or_else(|| new_test(&app.settings));
    app.lab.aside = Some(std::mem::replace(&mut app.game, other));
    std::mem::swap(&mut app.lab.cheats, &mut app.lab.other_cheats);
    app.use_settings();
}

/// A match that has nothing to do with the run: five new people, and any of the teams. It
/// has kicked off already and waits, so whatever is changed in it stays.
fn new_test(settings: &settings::Settings) -> Game {
    let seed = Seed::random();
    let mut five = squad::Loadout::default();
    let pick = |list: &[squad::Archetype]| list[gen_range(0, list.len())].role;
    for (place, member) in five.squad.iter_mut().enumerate() {
        member.role = match place {
            4 => pick(&squad::KEEPERS),
            _ => pick(&squad::ARCHETYPES),
        };
    }
    let roles: Vec<PlayerRole> = five.squad.iter().map(|m| m.role).collect();
    five.draw_people(&seed);
    // Locked classes are fine here.
    for (member, role) in five.squad.iter_mut().zip(roles) {
        member.role = role;
    }
    let mut game = Game::start(&five, settings, seed);
    game.test = true;
    game.toughness = (0.4, 0.4);
    // Nobody is first or last in line, so it is never a final.
    game.stage = 4;
    face(&mut game, gen_range(0, teams::TEAMS.len()));
    play_again(&mut game);
    game
}

/// This team waits for you now.
pub(crate) fn face(game: &mut Game, team: usize) {
    if game.test {
        game.fixtures.fill(team);
    } else {
        game.fixtures[game.stage - 1] = team;
    }
    teams::line_up(game);
    line_up_again(game);
}

/// The test match from the start, with everybody as they are.
pub(crate) fn play_again(game: &mut Game) {
    upgrades::wipe(game);
    game.results.clear();
    game.party = Default::default();
    game.kick_off();
    game.paused = true;
}

/// After its last scene, or when it was ended, a test match leads back here.
pub(crate) fn test_is_over(app: &mut App) -> bool {
    let game = &app.game;
    let done = match game.phase {
        Phase::Summary => true,
        Phase::FullTime => game.party.ending.is_none() && app.lab.kept.is_none(),
        _ => false,
    };
    if !game.test || !done {
        return false;
    }
    let [ours, theirs] = game.score;
    let note = format!("Test match over, {ours}-{theirs}. Nothing of it counts");
    app.open(Screen::Lab);
    app.lab.came = None;
    app.lab.note = note;
    true
}

pub(crate) fn show(app: &mut App) {
    cover(BASE);
    draw_text("Test tools", 32.0, 66.0, 28.0, SOFT);
    for (n, (name, ..)) in PAGES.iter().enumerate() {
        let area = Rect::new(32.0, 96.0 + n as f32 * 46.0, 180.0, 42.0);
        let hit = app.ui.press(area, Cue::Toggle);
        let on = n == app.lab.page;
        if on || hit.hover {
            round_rect(area, 9.0, if on { TEXT } else { RAISED });
        }
        focus_ring(area, 9.0, hit);
        let ink = if on { INK } else { SOFT };
        draw_text(name, area.x + 16.0, area.y + 28.0, 21.0, ink);
        if hit.clicked {
            app.lab.page = n;
            app.lab.sure = false;
            app.lab.note.clear();
            app.scroll = 0.0;
        }
    }
    // What happens around matches is always about the real run.
    let around = matches!(app.lab.page, 3..=5);
    let test = !app.lab.real;
    take_up(app, test && !around);
    if !around {
        which_one(app);
    }
    let (name, about, page) = PAGES[app.lab.page];
    draw_text(name, AREA.x, 66.0, TITLE, TEXT);
    let x = AREA.x + text_width(name, TITLE) + 16.0;
    draw_text(about, x, 66.0, 18.0, MUTED);
    page(app);
    if !app.ui.down {
        app.lab.grabbed = None;
    }
    if app.screen != Screen::Lab {
        return;
    }
    let test = !app.lab.real;
    take_up(app, test);
    let leave = app.ui.button(
        Rect::new(32.0, 728.0, 180.0, 48.0),
        "Main menu",
        Look::Plain,
    );
    let line = if app.lab.note.is_empty() {
        standing(&app.game)
    } else {
        app.lab.note.clone()
    };
    let size = fit(&line, 700.0, 18.0);
    let color = if app.lab.note.is_empty() { MUTED } else { GOOD };
    draw_text(&line, AREA.x, 758.0, size, color);
    let play = Rect::new(AREA.x + AREA.w - 260.0, 728.0, 260.0, 48.0);
    let on = app.game.phase == Phase::Playing;
    let label = match (app.game.test, on) {
        (true, _) => "Play the test match",
        (_, true) => "Back to your match",
        _ => "Go on with your run",
    };
    if app.ui.button(play, label, Look::Primary) {
        to_the_pitch(app);
    } else if leave {
        app.career.save();
        app.go_to_menu();
    } else if is_key_pressed(KeyCode::Escape) {
        app.career.save();
        match app.lab.came {
            Some(test) => {
                take_up(app, test);
                app.open(Screen::Match);
            }
            None => app.go_to_menu(),
        }
    }
}

// What the pages about matches change: a match of their own, or the real thing.
fn which_one(app: &mut App) {
    let x = 32.0;
    draw_text("These pages change", x, 540.0, SMALL, MUTED);
    for (n, label) in ["A test match", "Your real run"].into_iter().enumerate() {
        let area = Rect::new(x, 548.0 + n as f32 * 36.0, 180.0, 34.0);
        let real = n == 1;
        if item(&mut app.ui, area, label, TEXT, app.lab.real == real) && app.lab.real != real {
            app.lab.real = real;
            app.lab.rematches = None;
            app.lab.note.clear();
            take_up(app, !real);
        }
    }
    if !app.game.test {
        return;
    }
    let fresh = Rect::new(x, 628.0, 180.0, 38.0);
    let mine = Rect::new(x, 672.0, 180.0, 38.0);
    if app.ui.button(fresh, "New test match", Look::Plain) {
        let test = new_test(&app.settings);
        app.game = test;
        app.lab.cheats = Cheats::default();
        app.lab.rematches = None;
        app.lab.note = "Five new players and another team".to_owned();
    } else if app.ui.button(mine, "Use my real five", Look::Plain)
        && let Some(run) = &app.lab.aside
    {
        let game = &mut app.game;
        game.players = run.players[..5].to_vec();
        game.team = run.team.clone();
        game.formations[0] = run.formations[0];
        teams::line_up(game);
        play_again(game);
        app.lab.note = "Copies of your five. The real ones stay as they are".to_owned();
    }
}

// What the tools are working on.
fn standing(game: &Game) -> String {
    if game.test {
        let ([ours, theirs], foe) = (game.score, game.opponent().name);
        return format!(
            "Test match against {foe}, {ours}-{theirs}. Nothing counts. F10 brings you back here"
        );
    }
    let league = game.season.as_ref().map(|s| s.league);
    let title = league.map_or("Moth Cup", |n| worlds::LEAGUES[n].name);
    match game.phase {
        Phase::Summary => format!("{title}, over"),
        Phase::Signing => format!("{title}, signing players"),
        Phase::Route => format!("{title}, on the road to {}", game.round().to_lowercase()),
        _ => {
            let [ours, theirs] = game.score;
            format!(
                "{title}, {} against {}, {ours}-{theirs}. F10 brings you back here",
                game.round().to_lowercase(),
                game.opponent().name
            )
        }
    }
}

/// Goes on with the match, or gets to the next one by the shortest way.
pub(crate) fn to_the_pitch(app: &mut App) {
    get_to_a_match(app);
    let game = &mut app.game;
    if game.phase == Phase::TeamSheet {
        game.kick_off();
    }
    if game.paused {
        game.resume();
    }
    app.open(Screen::Match);
}

/// The same, up to the team sheet. A match that is on stays as it is.
pub(crate) fn get_to_a_match(app: &mut App) {
    if app.game.test {
        let game = &mut app.game;
        match game.phase {
            Phase::Playing | Phase::GoalCelebration => {}
            Phase::ChoosePlayer | Phase::ChooseUpgrade => {
                game.phase = Phase::Playing;
                game.restart(game.kick_side);
            }
            _ => play_again(game),
        }
        return;
    }
    if app.in_season() && app.game.phase != Phase::Signing && app.career.season.is_none() {
        // That season is over, and everybody has gone home.
        app.leave_season();
        app.new_run(Seed::random());
    }
    match app.game.phase {
        Phase::Summary => app.new_run(Seed::random()),
        Phase::Signing => app.set_off(),
        Phase::ChoosePlayer | Phase::ChooseUpgrade if app.game.deal == upgrades::Deal::Goal => {
            app.game.phase = Phase::Playing;
            app.game.restart(app.game.kick_side);
        }
        Phase::ChoosePlayer | Phase::ChooseUpgrade => upgrades::next_match(&mut app.game),
        Phase::FullTime if app.game.winner == Some(Side::Home) && app.game.is_final() => {
            app.new_run(Seed::random());
        }
        Phase::FullTime if app.game.winner == Some(Side::Home) => {
            upgrades::next_match(&mut app.game);
        }
        Phase::FullTime => upgrades::same_match(&mut app.game),
        _ => {}
    }
    let game = &mut app.game;
    if game.phase == Phase::Route {
        season::skip_to(game, |stop| stop.is_match());
        season::choose(game, 0);
    }
}

/// The other team or the ground is a new one: everybody to their places.
pub(crate) fn line_up_again(game: &mut Game) {
    place_players(&mut game.players);
    synergies::join(&mut game.players);
    if matches!(game.phase, Phase::Playing | Phase::GoalCelebration) {
        game.phase = Phase::Playing;
        game.restart(Side::Home);
    }
}

/// A scene that was put on for show is over: everything back, and back to the tools.
pub(crate) fn after_the_show(app: &mut App) {
    let game = &mut app.game;
    let on = game.phase == Phase::GoalCelebration || game.party.ending.is_some();
    if on || app.lab.kept.is_none() {
        return;
    }
    end_the_show(app);
    app.open(Screen::Lab);
}

// Puts back what was there before the scene, whether it is over or not.
fn end_the_show(app: &mut App) {
    let game = &mut app.game;
    if let Some(kept) = app.lab.kept.take() {
        game.party = Default::default();
        game.phase = kept.phase;
        game.winner = kept.winner;
        game.stage = kept.stage;
        game.autoplay = kept.autoplay;
        if game.phase == Phase::Playing {
            game.restart(Side::Home);
            game.paused = true;
        }
    }
}

fn versions(app: &mut App) {
    // Below it is where it says that there is more.
    home::changes(app, Rect::new(AREA.x, AREA.y, AREA.w, AREA.h - 24.0));
}

/// The same panel with a heading that all pages use. Returns where its rows begin.
pub(crate) fn titled(area: Rect, title: &str) -> f32 {
    panel(area);
    draw_text(title, area.x + 18.0, area.y + 32.0, 21.0, TEXT);
    area.y + 46.0
}

/// A number with a button on either side. Returns -1, 0 or 1.
pub(crate) fn stepper(ui: &mut Ui, area: Rect, label: &str, value: &str) -> i32 {
    turner(ui, area, label, value, 128.0)
}

/// The same with room for a name, `reach` being how much of the row both buttons span.
pub(crate) fn turner(ui: &mut Ui, area: Rect, label: &str, value: &str, reach: f32) -> i32 {
    let middle = area.y + area.h * 0.5 + 6.0;
    draw_text(label, area.x, middle, 18.0, SOFT);
    let right = area.x + area.w;
    let size = area.h.min(30.0);
    let top = area.y + (area.h - size) * 0.5;
    let less = Rect::new(right - reach, top, size, size);
    let more = Rect::new(right - size, top, size, size);
    let mut by = 0;
    for (button, sign) in [(less, -1), (more, 1)] {
        let hit = ui.press(button, Cue::Toggle);
        round_rect(button, 7.0, if hit.hover { HOVER } else { RAISED });
        focus_ring(button, 7.0, hit);
        let at = vec2(button.x + size * 0.5, button.y + size * 0.5);
        draw_rectangle(at.x - 6.0, at.y - 1.0, 12.0, 2.0, TEXT);
        if sign > 0 {
            draw_rectangle(at.x - 1.0, at.y - 6.0, 2.0, 12.0, TEXT);
        }
        if hit.clicked {
            by = sign;
        }
    }
    let between = (less.x + size + more.x) * 0.5;
    let size = fit(value, more.x - less.x - size - 4.0, 18.0);
    draw_centered(value, between, middle, size, TEXT);
    by
}

/// Something that is on or off. Returns true when it was pressed.
pub(crate) fn switch(ui: &mut Ui, area: Rect, label: &str, on: bool) -> bool {
    let hit = ui.press(area, Cue::Toggle);
    if hit.hover {
        round_rect(
            Rect::new(area.x - 8.0, area.y, area.w + 16.0, area.h),
            7.0,
            RAISED,
        );
    }
    focus_ring(area, 7.0, hit);
    let middle = area.y + area.h * 0.5;
    draw_text(
        label,
        area.x,
        middle + 6.0,
        18.0,
        if on { TEXT } else { SOFT },
    );
    let track = Rect::new(area.x + area.w - 38.0, middle - 10.0, 38.0, 20.0);
    round_rect(track, 10.0, if on { ACCENT } else { HOVER });
    let x = if on { track.x + 28.0 } else { track.x + 10.0 };
    stage::disc(x, middle, 7.0, if on { INK } else { MUTED });
    hit.clicked
}

/// A value to pull. Returns true while it is pulled.
pub(crate) fn slider(
    app: &mut App,
    area: Rect,
    label: &str,
    value: &mut f32,
    range: (f32, f32),
) -> bool {
    let middle = area.y + area.h * 0.5;
    let track = Rect::new(area.x + 150.0, area.y, area.w - 210.0, area.h);
    let hit = app.ui.press(track, Cue::Toggle);
    let id = vec2(area.x, area.y);
    if hit.clicked {
        app.lab.grabbed = Some(id);
    }
    let held = app.ui.down && app.lab.grabbed == Some(id);
    if held {
        let share = ((app.ui.mouse.x - track.x) / track.w).clamp(0.0, 1.0);
        *value = range.0 + (range.1 - range.0) * share;
    }
    let share = ((*value - range.0) / (range.1 - range.0)).clamp(0.0, 1.0);
    draw_text(label, area.x, middle + 6.0, SMALL, SOFT);
    round_rect(Rect::new(track.x, middle - 2.0, track.w, 4.0), 2.0, HOVER);
    let to = track.w * share;
    let color = if held || hit.hover { ACCENT } else { TEXT };
    round_rect(
        Rect::new(track.x, middle - 2.0, to, 4.0),
        2.0,
        fade(color, 0.7),
    );
    stage::disc(track.x + to, middle, 6.5, color);
    let shown = if range.1 - range.0 > 20.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.2}")
    };
    draw_right(&shown, area.x + area.w, middle + 6.0, SMALL, TEXT);
    held
}

/// Small buttons next to each other. Returns the one that was pressed.
pub(crate) fn buttons(ui: &mut Ui, area: Rect, labels: &[&str]) -> Option<usize> {
    let step = (area.w + 10.0) / labels.len() as f32;
    let mut pressed = None;
    for (n, label) in labels.iter().enumerate() {
        let place = Rect::new(area.x + n as f32 * step, area.y, step - 10.0, area.h);
        if ui.button(place, label, Look::Plain) {
            pressed = Some(n);
        }
    }
    pressed
}

/// A name in a list that can be pressed. Returns whether it was, and its place for a tip.
pub(crate) fn item(ui: &mut Ui, area: Rect, name: &str, color: Color, on: bool) -> bool {
    let hit = ui.press(area, Cue::Toggle);
    if hit.hover || on {
        round_rect(area, 6.0, if hit.hover { HOVER } else { RAISED });
    }
    focus_ring(area, 6.0, hit);
    let size = fit(name, area.w - 28.0, 18.0);
    let middle = area.y + area.h * 0.5;
    draw_text(name, area.x + 20.0, middle + 6.0, size, color);
    if on {
        draw_circle(area.x + 10.0, middle, 4.0, ACCENT);
    }
    hit.clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_match_keeps_what_was_picked_for_it() {
        let mut game = new_test(&settings::Settings::default());
        assert!(game.test && game.paused && game.phase == Phase::Playing);
        for id in [3, 20] {
            face(&mut game, id);
            assert_eq!(game.opponent().name, teams::team(id).name);
            assert_eq!(game.players[5].name, teams::team(id).names[0]);
        }
        game.ground = grounds::Ground::at(5);
        line_up_again(&mut game);
        upgrades::grant(&mut game.players[0], "Chaos Ball");
        let name = game.players[0].name;
        game.score = [3, 1];
        gameplay::call_it(&mut game, Side::Home);
        assert!(game.phase == Phase::FullTime);
        play_again(&mut game);
        assert!(game.phase == Phase::Playing && game.score == [0, 0]);
        assert_eq!(game.opponent().name, teams::team(20).name);
        assert_eq!((game.players[0].name, game.ground.place), (name, 5));
        assert!(game.players[0].has(Ability::ChaosBall));
        assert!(game.results.is_empty());
    }
}
