//! The test tools for everything around a match: the season and its road, the academy, and
//! what has been unlocked.
use crate::academy::{BUILDINGS, PRICES, SIGNING, Status};
use crate::app::{App, Screen};
use crate::debug::*;
use crate::render::{quality_color, role_color};
use crate::season::Stop;
use crate::seed::Seed;
use crate::squad::archetype;
use crate::stage::fit;
use crate::ui::draw_text;
use crate::ui::*;
use crate::unlocks::{Prize, TASKS};
use crate::worlds::LEAGUES;
use crate::*;

// ---- The season

pub(crate) fn seasons(app: &mut App) {
    if app.career.season.is_some() {
        // It may be put away while the cup is played.
        app.take_up(true);
    }
    let left = Rect::new(AREA.x, AREA.y, 400.0, 470.0);
    let on = app.in_season() && app.career.season.is_some();
    if on {
        this_season(app, left);
    } else {
        let top = titled(left, "No season is on");
        let text = "Start one below. Your best five set off right away, unless you want to sign them yourself.";
        paragraph(text, left.x + 18.0, top + 20.0, left.w - 36.0, 18.0, SOFT);
    }
    whatever_happens(app, Rect::new(AREA.x + 412.0, AREA.y, 600.0, 470.0), on);
    let bottom = Rect::new(AREA.x, AREA.y + 482.0, AREA.w, 134.0);
    let top = titled(bottom, "Start a season, whatever is locked");
    let names = LEAGUES.map(|l| l.name);
    let first = Rect::new(bottom.x + 18.0, top + 10.0, 240.0, 36.0);
    if switch(
        &mut app.ui,
        first,
        "Sign the five first",
        app.lab.sign_first,
    ) {
        app.lab.sign_first = !app.lab.sign_first;
    }
    let row = Rect::new(first.x + 280.0, top + 6.0, bottom.w - 316.0, 44.0);
    if let Some(league) = buttons(&mut app.ui, row, &names) {
        if app.career.season.is_some() && !std::mem::replace(&mut app.lab.sure, true) {
            app.lab.note = "Press it again to give up the season that is on".to_owned();
            return;
        }
        app.lab.sure = false;
        start(app, league);
        if !app.lab.sign_first {
            app.set_off();
        }
        app.open(Screen::Match);
    }
}

fn start(app: &mut App, league: usize) {
    if app.career.season.is_some() {
        app.give_up();
    }
    get_ready(app);
    app.new_season(league, Seed::random());
}

// Opens the academy's next season if that has to come first, with enough people to play.
fn get_ready(app: &mut App) {
    let career = &mut app.career;
    if career.academy.over || career.academy.ready().count() < 5 {
        career.academy.next_season(&mut career.coins);
    }
}

fn this_season(app: &mut App, area: Rect) {
    let title = app.career.season.as_ref().map(|s| LEAGUES[s.league].name);
    let mut y = titled(area, title.unwrap_or_default());
    let (x, wide) = (area.x + 18.0, area.w - 36.0);
    let mut row = |high: f32| {
        y += high;
        Rect::new(x, y - high, wide, high)
    };
    let App {
        ui, game, career, ..
    } = app;
    let by = stepper(ui, row(36.0), "Coins", &career.coins.to_string());
    career.coins = career.coins.saturating_add_signed(by * 20);
    let Some(season) = &mut game.season else {
        return;
    };
    let step = format!("{} of {}", season.at + 1, season.route.len());
    let place = row(36.0);
    draw_text("Step of the road", x, place.y + 24.0, 18.0, SOFT);
    draw_right(&step, x + wide, place.y + 24.0, 18.0, TEXT);
    let by = stepper(ui, row(36.0), "Replays", &season.replays.to_string());
    season.replays = season.replays.saturating_add_signed(by as i8).min(9);
    let area = row(36.0);
    let mut tilt = season.tilt;
    let pulled = slider(app, area, "Next one harder", &mut tilt, (-0.5, 0.5));
    let game = &mut app.game;
    if let Some(season) = game.season.as_mut().filter(|_| pulled) {
        season.tilt = tilt;
    }
    row(10.0);
    let labels = [
        ["One step on", "To the next match"],
        ["To the next owner", "To the last match"],
    ];
    let mut pressed = None;
    for (n, pair) in labels.iter().enumerate() {
        let place = row(52.0);
        let place = Rect::new(place.x, place.y, place.w, 44.0);
        pressed = buttons(&mut app.ui, place, pair)
            .map(|k| n * 2 + k)
            .or(pressed);
    }
    let place = row(52.0);
    let place = Rect::new(place.x, place.y, place.w, 44.0);
    let open = app.ui.button(place, "See the road", Look::Primary);
    if let Some(pressed) = pressed {
        let game = &mut app.game;
        // Whatever was being played stays behind.
        leave_the_match(game);
        game.paused = false;
        let boss = |stop: Stop| stop == Stop::Boss;
        let from = game.season.as_ref().map_or(0, |s| s.at);
        // Always past the step where they are.
        let first = std::cell::Cell::new(true);
        let past = |yes: bool| !first.replace(false) && yes;
        match pressed {
            0 => season::skip_to(game, |_| past(true)),
            1 => season::skip_to(game, |s| past(s.is_match())),
            2 => season::skip_to(game, |s| past(boss(s))),
            _ => season::skip_to(game, |_| false),
        }
        game.phase = Phase::Route;
        app.keep_season();
        let to = app.game.season.as_ref().map_or(0, |s| s.at);
        app.lab.note = format!("{} steps on", to - from);
    } else if open {
        let game = &mut app.game;
        let on = matches!(game.phase, Phase::Playing | Phase::GoalCelebration);
        // Cards for a goal are dealt in the middle of a match.
        let dealing = matches!(game.phase, Phase::ChoosePlayer | Phase::ChooseUpgrade)
            && game.deal == upgrades::Deal::Goal;
        if !on && !dealing {
            leave_the_match(game);
            season::skip_to(game, |_| true);
            game.phase = Phase::Route;
            game.paused = false;
        }
        app.open(Screen::Match);
    }
}

// Once a match was won the road goes on with the next one, after a defeat with the same.
fn leave_the_match(game: &mut Game) {
    let won = game.season.as_ref().is_some_and(|s| s.owed.is_some());
    match game.phase {
        _ if won => upgrades::next_match(game),
        Phase::FullTime => upgrades::same_match(game),
        _ => upgrades::clear(game),
    }
}

// Every stop there is, and every event. Each opens as if the bus had come by.
fn whatever_happens(app: &mut App, area: Rect, on: bool) {
    let top = titled(area, "Open a stop");
    let mut picked = None;
    let stops = [
        ("Extra training", Stop::Training),
        ("The kit man", Stop::KitMan),
        ("The physio", Stop::Physio),
    ];
    let names = stops.map(|(name, _)| name);
    let row = Rect::new(area.x + 18.0, top + 4.0, area.w - 36.0, 42.0);
    if let Some(n) = buttons(&mut app.ui, row, &names) {
        picked = Some(stops[n].1);
    }
    let step = (area.w - 24.0) / 2.0;
    let rows = events::EVENTS.len().div_ceil(2);
    for (n, event) in events::EVENTS.iter().enumerate() {
        let place = Rect::new(
            area.x + 12.0 + (n / rows) as f32 * step,
            top + 62.0 + (n % rows) as f32 * 32.0,
            step - 6.0,
            30.0,
        );
        if item(&mut app.ui, place, event.title, SOFT, false) {
            picked = Some(Stop::Event(n));
        }
        app.ui.explain(place, || {
            tips::Tip::list(event.title, vec![(event.text.to_owned(), SOFT)])
        });
    }
    let Some(stop) = picked else {
        return;
    };
    if !on {
        start(app, 0);
        app.set_off();
    }
    leave_the_match(&mut app.game);
    season::detour(&mut app.game, stop);
    app.game.paused = false;
    app.open(Screen::Match);
}

// ---- The academy

pub(crate) fn academy(app: &mut App) {
    let left = Rect::new(AREA.x, AREA.y, 440.0, AREA.h);
    let mut y = titled(left, "Buildings and coins");
    let (x, wide) = (left.x + 18.0, left.w - 36.0);
    let mut row = |high: f32| {
        y += high;
        Rect::new(x, y - high, wide, high)
    };
    let App { ui, career, .. } = &mut *app;
    let by = stepper(ui, row(36.0), "Coins", &career.coins.to_string());
    career.coins = career.coins.saturating_add_signed(by * 50);
    for (n, building) in BUILDINGS.iter().enumerate() {
        let level = career.academy.level(n);
        let place = row(36.0);
        let shown = format!("{level} of {}", PRICES.len());
        let by = stepper(ui, place, building.name, &shown);
        let level = (level as i32 + by).clamp(0, PRICES.len() as i32);
        career.academy.buildings[n] = level as u8;
        ui.explain(Rect::new(place.x, place.y, 200.0, 36.0), || {
            let now = building.levels[level as usize];
            tips::Tip::list(building.name, vec![(now.to_owned(), SOFT)])
        });
    }
    row(12.0);
    let mut pressed = None;
    let labels = [
        ["New trial", "Stars at the trial"],
        ["Everybody is ready", "Everybody is done"],
        ["Play a season unseen", "Open the next season"],
        ["See the academy", "Start all over"],
    ];
    for (n, pair) in labels.iter().enumerate() {
        let place = row(52.0);
        let place = Rect::new(place.x, place.y, place.w, 44.0);
        pressed = buttons(ui, place, pair).map(|k| n * 2 + k).or(pressed);
    }
    if app.lab.sure {
        let line = "Press it again to lose everybody and every building";
        draw_text(line, x, left.y + left.h - 20.0, 18.0, BAD);
    }
    members(app, Rect::new(AREA.x + 452.0, AREA.y, 560.0, AREA.h));
    let Some(pressed) = pressed else {
        return;
    };
    let sure = std::mem::take(&mut app.lab.sure);
    if app.career.season.is_some() && matches!(pressed, 2..=5 | 7) {
        // Five of them are on the road, and the season would be lost.
        app.lab.note = "Not while a season is on. Finish it, or give it up in the leagues".into();
        return;
    }
    let career = &mut app.career;
    let academy = &mut career.academy;
    app.lab.note = match pressed {
        0 => {
            academy.hold_trial(0);
            format!("{} newcomers", academy.trial.len())
        }
        1 => {
            academy.hold_trial(8);
            format!("{} newcomers with 8 points more", academy.trial.len())
        }
        2 | 3 => {
            let to = [Status::Ready, Status::Done][pressed - 2];
            for m in &mut academy.members {
                m.status = to;
            }
            academy.over = pressed == 3;
            ["Everybody can play", "Everybody has to decide"][pressed - 2].to_owned()
        }
        4 => {
            get_ready(app);
            let mut five = app.career.academy.best_five().players();
            for p in &mut five {
                p.run.matches = 9;
                p.run.goals = gen_range(0, 12);
            }
            app.career.academy.come_home(&five);
            app.career.season = None;
            "Five have played their season".to_owned()
        }
        5 => {
            let news = academy.next_season(&mut career.coins);
            news.join(". ")
        }
        6 => {
            app.open(Screen::Academy);
            return;
        }
        _ if sure => {
            academy.found(Seed::random().text());
            academy.buildings = [0; 5];
            "A new academy".to_owned()
        }
        _ => {
            app.lab.sure = true;
            String::new()
        }
    };
    app.career.save();
}

// Everybody who lives there. A press changes what they do.
fn members(app: &mut App, area: Rect) {
    let title = format!("Season {}", app.career.academy.seasons + 1);
    let top = titled(area, &title);
    let line = "Press somebody to change what they do";
    let right = area.x + area.w - 18.0;
    draw_right(line, right, area.y + 32.0, SMALL, MUTED);
    let ids: Vec<u32> = app.career.academy.members.iter().map(|m| m.id).collect();
    let mut asked = None;
    for (n, id) in ids.iter().enumerate() {
        let Some(m) = app.career.academy.get(*id) else {
            continue;
        };
        let place = Rect::new(area.x + 10.0, top + n as f32 * 27.0, area.w - 20.0, 26.0);
        let person = m.person.clone();
        let (status, color) = match m.status {
            Status::Ready => ("Ready".to_owned(), GOOD),
            Status::Done => ("Has to decide".to_owned(), ACCENT),
            Status::Coach { pitch, left } => (format!("Coach on {}, {left} left", pitch + 1), SOFT),
        };
        let (role, middle) = (m.role, place.y + 19.0);
        if item(&mut app.ui, place, "", TEXT, false) {
            asked = Some(*id);
        }
        draw_text(person.name, place.x + 12.0, middle, 18.0, TEXT);
        let class = archetype(role).name;
        draw_text(class, place.x + 140.0, middle, SMALL, role_color(role));
        let traits = person.trait_names().replace('+', ", ");
        let size = fit(&traits, 160.0, SMALL);
        draw_text(&traits, place.x + 232.0, middle, size, SOFT);
        draw_right(&status, place.x + place.w - 8.0, middle, SMALL, color);
        app.ui
            .explain(place, || tips::of_player(&club::as_player(&person, role)));
    }
    let season = app.career.season.as_ref();
    if asked.is_some_and(|id| season.is_some_and(|s| s.has(id))) {
        app.lab.note = "Playing this season, so they stay as they are".into();
    } else if let Some(id) = asked {
        let academy = &mut app.career.academy;
        let now = academy.get(id).map(|m| m.status);
        let next = match (now, academy.free_pitch()) {
            (Some(Status::Ready), _) => Status::Done,
            (Some(Status::Done), Some(pitch)) => Status::Coach { pitch, left: 3 },
            _ => Status::Ready,
        };
        if let Some(m) = academy.get_mut(id) {
            m.status = next;
        }
        app.career.save();
    }
    let line = format!("Signing somebody costs {SIGNING} once two have joined");
    draw_text(&line, area.x + 18.0, area.y + area.h - 16.0, SMALL, MUTED);
}

// ---- Unlocks

pub(crate) fn unlocked(app: &mut App) {
    let area = Rect::new(AREA.x, AREA.y, AREA.w, AREA.h);
    panel(area);
    let mut changed = false;
    let all = Rect::new(area.x + 18.0, area.y + 10.0, 200.0, 34.0);
    if switch(&mut app.ui, all, "Everything is open", app.career.open_all) {
        app.career.open_all = !app.career.open_all;
        changed = true;
    }
    for (n, league) in LEAGUES.iter().enumerate() {
        let name = format!("league {}", n + 1);
        let place = Rect::new(
            area.x + 256.0 + n as f32 * 250.0,
            area.y + 10.0,
            232.0,
            34.0,
        );
        let times = app.career.count(&name);
        let label = league.name.replace(" League", "");
        let by = stepper(&mut app.ui, place, &label, &times.to_string());
        if by != 0 {
            app.career.set_count(&name, times.saturating_add_signed(by));
            changed = true;
        }
    }
    rule(area.x + 18.0, area.y + 52.0, area.w - 36.0);
    const ROWS: usize = 24;
    let columns = TASKS.len().div_ceil(ROWS);
    let step = (area.w - 20.0) / columns as f32;
    for (n, task) in TASKS.iter().enumerate() {
        let place = Rect::new(
            area.x + 10.0 + (n / ROWS) as f32 * step,
            area.y + 58.0 + (n % ROWS) as f32 * 23.0,
            step - 6.0,
            22.5,
        );
        let done = task.progress(&app.career) >= task.need;
        let color = match task.prize {
            Prize::Card(title) => quality_color(upgrades::by_title(title).map_or(1, |c| c.quality)),
            Prize::Class(role) => role_color(role),
        };
        let color = if done { color } else { fade(color, 0.55) };
        if item(&mut app.ui, place, task.prize.name(), color, done) {
            if done {
                app.career.set_count(task.count, 0);
            } else {
                // Earned as if it had just been done, with everything that brings.
                let missing = task.need - task.progress(&app.career);
                app.career.record(vec![(task.count.to_owned(), missing)]);
            }
            changed = true;
        }
        let count = format!("{}/{}", app.career.count(task.count), task.need);
        let right = place.x + place.w - 8.0;
        draw_right(&count, right, place.y + 17.0, 15.0, MUTED);
        app.ui.explain(place, || {
            let more = vec![(task.text.to_owned(), TEXT)];
            tips::Tip::list(task.prize.name(), more)
        });
    }
    if changed {
        unlocks::apply(&app.career);
        app.game.locked = upgrades::locked();
        app.career.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_on_from_a_match_leaves_nothing_of_it_behind() {
        let mut game = Game::new();
        season::begin(&mut game, season::Season::draw(Seed::random(), 0, 1));
        game.phase = Phase::Playing;
        game.score = [2, 1];
        leave_the_match(&mut game);
        assert_eq!((game.stage, game.score), (1, [0, 0]));
        // Won, with the card still to be picked.
        game.phase = Phase::ChoosePlayer;
        game.season.as_mut().unwrap().owed = Some(upgrades::Deal::Win);
        leave_the_match(&mut game);
        assert_eq!(game.stage, 2);
        assert!(game.season.unwrap().owed.is_none());
    }
}
