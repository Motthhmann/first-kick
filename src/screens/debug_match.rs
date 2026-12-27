//! The test tools for everything that happens on a pitch: the ten players, the match, how
//! both teams think, the scenes and the numbers.
use crate::app::{App, Screen};
use crate::cards::CARDS;
use crate::celebration::Pool;
use crate::debug::*;
use crate::mind::DIFFICULTIES;
use crate::pen::placed;
use crate::render::{draw_portrait, draw_role_badge, draw_team_face, quality_color, role_color};
use crate::squad::{ARCHETYPES, KEEPERS, archetype, used_stats};
use crate::stage::fit;
use crate::teams::TEAMS;
use crate::traits::{Kind, TRAITS};
use crate::ui::draw_text;
use crate::ui::*;
use crate::upgrades::Upgrade;
use crate::*;

const BOSSES: usize = 9;

// ---- Players

pub(crate) fn people(app: &mut App) {
    // All ten in a row, yours first.
    let row = Rect::new(AREA.x, AREA.y, AREA.w, 86.0);
    panel(row);
    for i in 0..app.game.players.len() {
        let gap = if i < 5 { 0.0 } else { 12.0 };
        let x = row.x + 8.0 + i as f32 * 98.6 + gap;
        let area = Rect::new(x, row.y + 6.0, 96.0, 74.0);
        let hit = app.ui.press(area, Cue::Toggle);
        if i == app.lab.who || hit.hover {
            round_rect(area, 9.0, if hit.hover { HOVER } else { RAISED });
        }
        let p = &app.game.players[i];
        draw_portrait(p, vec2(x + 48.0, row.y + 32.0), 17.0);
        let color = if i == app.lab.who { TEXT } else { SOFT };
        let size = fit(p.name, 88.0, SMALL);
        draw_centered(p.name, x + 48.0, row.y + 72.0, size, color);
        if hit.clicked {
            app.lab.who = i;
        }
    }
    app.lab.who = app.lab.who.min(app.game.players.len() - 1);
    who_it_is(app, Rect::new(AREA.x, AREA.y + 98.0, 292.0, 518.0));
    let sheet = Rect::new(AREA.x + 304.0, AREA.y + 98.0, 708.0, 518.0);
    panel(sheet);
    let tabs = Rect::new(sheet.x + 14.0, sheet.y + 12.0, 270.0, 38.0);
    let names = ["Cards", "Stats", "Traits"];
    if let Some(picked) = app.ui.choice(tabs, &names, app.lab.sheet) {
        app.lab.sheet = picked;
    }
    match app.lab.sheet {
        0 => shelf(app, sheet),
        1 => stats(app, sheet),
        _ => traits_of(app, sheet),
    }
}

fn who_it_is(app: &mut App, area: Rect) {
    panel(area);
    let App { ui, game, lab, .. } = app;
    let p = &mut game.players[lab.who];
    draw_portrait(p, vec2(area.x + 50.0, area.y + 48.0), 22.0);
    draw_text(p.name, area.x + 102.0, area.y + 42.0, 26.0, TEXT);
    let class = archetype(p.role).name;
    draw_text(
        class,
        area.x + 102.0,
        area.y + 66.0,
        18.0,
        role_color(p.role),
    );
    let kinds = if p.keeper {
        &KEEPERS[..]
    } else {
        &ARCHETYPES[..]
    };
    for (n, kind) in kinds.iter().enumerate() {
        let x = area.x + 16.0 + (n % 5) as f32 * 52.6;
        let y = area.y + 92.0 + (n / 5) as f32 * 42.0;
        let cell = Rect::new(x, y, 48.0, 36.0);
        let hit = ui.press(cell, Cue::Toggle);
        let fill = match (kind.role == p.role, hit.hover) {
            (true, _) => TEXT,
            (_, true) => HOVER,
            _ => RAISED,
        };
        round_rect(cell, 8.0, fill);
        draw_role_badge(kind.role, vec2(x + 24.0, y + 18.0), 11.0);
        ui.explain(cell, || tips::of_role(kind.role));
        if hit.clicked {
            p.role = kind.role;
            upgrades::rebuild(p);
            p.make_ready();
        }
    }
    let y = area.y + 196.0;
    rule(area.x + 16.0, y, area.w - 32.0);
    let at = vec2(area.x + 16.0, y + 24.0);
    results::draw_stat_list(ui, p, at, area.w - 32.0, 20.0, false);
    let (passive, active) = upgrades::slots_used(p);
    let line = format!(
        "{passive} of {} slots, {active} on F",
        upgrades::PASSIVE_SLOTS
    );
    let y = area.y + area.h - 78.0;
    draw_text(&line, area.x + 16.0, y, 18.0, SOFT);
    let row = Rect::new(area.x + 16.0, area.y + area.h - 58.0, area.w - 32.0, 42.0);
    match buttons(ui, row, &["No cards", "Surprise me"]) {
        Some(0) => {
            p.cards.clear();
            p.bench.clear();
            p.outfit = Default::default();
            upgrades::rebuild(p);
        }
        Some(_) => {
            // Something good, with everything that leads up to it.
            let fits = |c: &&Upgrade| c.keeper == p.keeper && c.quality >= 3 && c.suits(p);
            let all: Vec<&Upgrade> = CARDS.iter().filter(fits).collect();
            let card = all[gen_range(0, all.len())];
            upgrades::grant(p, card.title);
        }
        None => return,
    }
    p.make_ready();
    synergies::join(&mut game.players);
}

// Every card of a kind. A press gives it, with whatever comes before it, or takes it away.
fn shelf(app: &mut App, sheet: Rect) {
    let App { ui, game, lab, .. } = app;
    let p = &mut game.players[lab.who];
    let tabs = Rect::new(sheet.x + sheet.w - 304.0, sheet.y + 12.0, 290.0, 38.0);
    if let Some(quality) = ui.choice(tabs, &["1", "2", "3", "4", "5"], lab.shelf) {
        lab.shelf = quality;
    }
    let mut cards: Vec<&Upgrade> = CARDS
        .iter()
        .filter(|c| c.keeper == p.keeper && c.quality as usize == lab.shelf + 1)
        .collect();
    cards.sort_by_key(|c| c.title);
    const ROWS: usize = 16;
    let columns = cards.len().div_ceil(ROWS).max(3);
    let step = (sheet.w - 20.0) / columns as f32;
    let mut asked = None;
    for (n, card) in cards.iter().enumerate() {
        let area = Rect::new(
            sheet.x + 12.0 + (n / ROWS) as f32 * step,
            sheet.y + 62.0 + (n % ROWS) as f32 * 26.0,
            step - 4.0,
            25.0,
        );
        let count = p.cards.iter().filter(|c| c.title == card.title).count();
        let color = if card.suits(p) {
            quality_color(card.quality)
        } else {
            MUTED
        };
        let name = if count > 1 {
            format!("{} x{count}", card.title)
        } else {
            card.title.to_owned()
        };
        if item(ui, area, &name, color, count > 0) {
            asked = Some((card.title, true));
        }
        if area.contains(ui.mouse) && is_mouse_button_pressed(MouseButton::Right) {
            asked = Some((card.title, false));
        }
        ui.explain(area, || tips::of_card(card));
    }
    if let Some((title, give)) = asked {
        let has = p.cards.iter().rposition(|c| c.title == title);
        match has {
            // Training can be had more than once, everything else goes again.
            Some(n) if !give || lab.shelf > 0 => upgrades::drop_card(p, n),
            _ if give => upgrades::grant(p, title),
            _ => {}
        }
        // It works right away, in the middle of a match as well.
        p.make_ready();
        synergies::join(&mut game.players);
    }
    let p = &game.players[lab.who];
    let (passive, active) = upgrades::slots_used(p);
    let full = passive >= upgrades::PASSIVE_SLOTS || active > upgrades::ACTIVE_SLOTS;
    let line = if full && !p.bench.is_empty() {
        "All slots are full, so the weakest cards rest and do nothing. Press one that is lit to take it away"
    } else {
        "Press a card to give it, again to take it. Grey ones are for other classes. Right click takes training away"
    };
    let size = fit(line, sheet.w - 28.0, SMALL);
    draw_text(line, sheet.x + 14.0, sheet.y + sheet.h - 14.0, size, MUTED);
}

fn stats(app: &mut App, sheet: Rect) {
    let App { ui, game, lab, .. } = app;
    let p = &mut game.players[lab.who];
    let mut change = None;
    for (n, (stat, name, value)) in render::stat_list(p).into_iter().enumerate() {
        let y = sheet.y + 66.0 + n as f32 * 38.0;
        let area = Rect::new(sheet.x + 18.0, y, 300.0, 34.0);
        let born = p.person.natural(stat).to_string();
        let by = stepper(ui, area, name, &born);
        if by != 0 {
            change = Some((stat, by as i8));
        }
        meter(sheet.x + 350.0, y + 12.0, 250.0, value / 10.0, ACCENT);
        let line = format!("{value:.1}");
        draw_right(&line, sheet.x + sheet.w - 24.0, y + 23.0, 18.0, TEXT);
    }
    if let Some((stat, by)) = change {
        p.person.raise(stat, by);
        upgrades::rebuild(p);
    }
    let y = sheet.y + sheet.h - 56.0;
    let row = Rect::new(sheet.x + 18.0, y, 300.0, 40.0);
    if let Some(pressed) = buttons(ui, row, &["All down", "All up"]) {
        for stat in used_stats(p.keeper) {
            p.person.raise(*stat, if pressed == 0 { -1 } else { 1 });
        }
        upgrades::rebuild(p);
    }
    let line =
        "Left is what they were born with. Right is what the class, cards and traits make of it";
    let x = sheet.x + 336.0;
    paragraph(line, x, y + 16.0, 350.0, SMALL, MUTED);
}

fn traits_of(app: &mut App, sheet: Rect) {
    let App { ui, game, lab, .. } = app;
    let p = &mut game.players[lab.who];
    let mut asked = None;
    let columns = [
        (Kind::Gift, "Gifts", GOOD),
        (Kind::Quirk, "Quirks", ACCENT),
        (Kind::Flaw, "Flaws", BAD),
    ];
    let mut x = sheet.x + 14.0;
    for (kind, title, color) in columns {
        let of_kind = TRAITS.iter().enumerate();
        let list: Vec<usize> = of_kind
            .filter(|(_, t)| t.kind == kind)
            .map(|(n, _)| n)
            .collect();
        draw_text(title, x + 6.0, sheet.y + 84.0, 18.0, MUTED);
        for (row, id) in list.iter().enumerate() {
            let place = vec2((row / 16) as f32 * 172.0, (row % 16) as f32 * 25.0);
            let area = Rect::new(x + place.x, sheet.y + 94.0 + place.y, 168.0, 24.0);
            let t = &TRAITS[*id];
            let ink = if traits::fits(t, p.keeper) {
                color
            } else {
                MUTED
            };
            if item(ui, area, t.name, ink, p.person.traits.contains(id)) {
                asked = Some(*id);
            }
            ui.explain(area, || tips::of_trait(*id, p.role));
        }
        x += 172.0 * list.len().div_ceil(16) as f32;
    }
    if let Some(id) = asked {
        if p.person.traits.contains(&id) {
            p.person.traits.retain(|t| *t != id);
        } else {
            p.person.traits.push(id);
        }
        upgrades::rebuild(p);
    }
}

// ---- The match

pub(crate) fn matches(app: &mut App) {
    if app.game.test && matches!(app.game.phase, Phase::FullTime | Phase::Summary) {
        // The last one is over: what is set here is for the next.
        play_again(&mut app.game);
    }
    opponents(app, Rect::new(AREA.x, AREA.y, 580.0, 420.0));
    how_it_goes(app, Rect::new(AREA.x + 592.0, AREA.y, 420.0, 420.0));
    grounds_row(app, AREA.y + 432.0);
    let row = Rect::new(AREA.x, AREA.y + 568.0, AREA.w, 48.0);
    let labels = [
        "Goal for you",
        "Goal for them",
        "Win it",
        "Lose it",
        "Kick off again",
        "Stir the ground",
    ];
    let Some(pressed) = buttons(&mut app.ui, row, &labels) else {
        return;
    };
    to_the_pitch(app);
    let game = &mut app.game;
    if game.test && pressed == 4 {
        play_again(game);
        game.resume();
        return;
    }
    // Whatever was counting down is over now.
    game.countdown = None;
    match pressed {
        0 => gameplay::give_goal(game, Side::Home),
        1 => gameplay::give_goal(game, Side::Away),
        2 => gameplay::call_it(game, Side::Home),
        3 => gameplay::call_it(game, Side::Away),
        4 => {
            upgrades::wipe(game);
            game.kick_off();
        }
        _ => stir(game, 0.3),
    }
}

fn opponents(app: &mut App, area: Rect) {
    let top = titled(area, "Who waits");
    let game = &mut app.game;
    let waiting = game.fixtures[game.stage - 1];
    let mut picked = None;
    for id in 0..TEAMS.len() + BOSSES {
        let team = teams::team(id);
        let cell = Rect::new(
            area.x + 10.0 + (id % 5) as f32 * 112.4,
            top + 2.0 + (id / 5) as f32 * 74.0,
            110.0,
            72.0,
        );
        let hit = app.ui.press(cell, Cue::Toggle);
        if id == waiting || hit.hover {
            round_rect(cell, 8.0, if hit.hover { HOVER } else { RAISED });
        }
        draw_team_face(id, vec2(cell.x + 55.0, cell.y + 28.0), 15.0);
        let color = if id == waiting { ACCENT } else { SOFT };
        let size = fit(team.name, 104.0, 16.0);
        draw_centered(team.name, cell.x + 55.0, cell.y + 64.0, size, color);
        app.ui.explain(cell, || {
            let mut lines = vec![
                (team.style.to_owned(), team.color),
                (team.detail.to_owned(), SOFT),
            ];
            lines.extend(team.habits.map(|h| (h.to_owned(), TEXT)));
            tips::Tip::list(team.name, lines)
        });
        if hit.clicked {
            picked = Some(id);
        }
    }
    if let Some(id) = picked {
        // On the road the next match would bring its own team, so go there first.
        get_to_a_match(app);
        face(&mut app.game, id);
        // They think for themselves, and not like whoever was here before.
        let cheats = &mut app.lab.cheats;
        (cheats.skill[1], cheats.weights[1], cheats.system[1]) = (None, None, None);
    }
}

fn how_it_goes(app: &mut App, area: Rect) {
    let mut y = titled(area, "How it goes") - 2.0;
    let (x, wide) = (area.x + 18.0, area.w - 36.0);
    let mut row = |high: f32| {
        y += high;
        Rect::new(x, y - high, wide, high)
    };
    let App { ui, game, lab, .. } = app;
    let paces = PACES.map(|(name, ..)| name);
    let speed = row(42.0);
    let speed = Rect::new(speed.x, speed.y + 1.0, speed.w, 38.0);
    if let Some(picked) = ui.choice(speed, &paces, lab.cheats.pace) {
        lab.cheats.pace = picked;
    }
    for side in 0..2 {
        let label = ["Your goals", "Their goals"][side];
        let by = stepper(ui, row(31.0), label, &game.score[side].to_string());
        game.score[side] = game.score[side].saturating_add_signed(by as i8);
    }
    let clock = format!("{:.0} s", game.time_left.max(0.0));
    let by = stepper(ui, row(31.0), "On the clock", &clock);
    if by != 0 {
        game.time_left = (game.time_left + by as f32 * 15.0).clamp(1.0, 900.0);
        lab.cheats.clock = lab.cheats.clock.map(|_| game.time_left);
    }
    if game.season.is_none() && !game.test {
        let round = game.round();
        let by = turner(ui, row(31.0), "Round of the cup", &round, 190.0);
        let stage = (game.stage as i32 + by).clamp(1, game.length() as i32) as usize;
        if stage != game.stage {
            game.stage = stage;
            game.results.resize(stage - 1, [1, 0]);
            teams::line_up(game);
            line_up_again(game);
        }
    }
    let mut late = game.late();
    let area = row(31.0);
    let pulled = slider(app, area, "Their level", &mut late, (0.0, 1.4));
    let App { ui, game, lab, .. } = app;
    if pulled {
        game.toughness = (late, late);
        game.tilt = 0.0;
        teams::line_up(game);
        line_up_again(game);
    }
    if switch(ui, row(29.0), "The computer plays for you", game.autoplay) {
        game.autoplay = !game.autoplay;
    }
    let cheats = &mut lab.cheats;
    if switch(
        ui,
        row(29.0),
        "Your abilities are always ready",
        cheats.ready,
    ) {
        cheats.ready = !cheats.ready;
    }
    if switch(ui, row(29.0), "Your team never gets tired", cheats.fresh) {
        cheats.fresh = !cheats.fresh;
    }
    if switch(
        ui,
        row(29.0),
        "The clock stands still",
        cheats.clock.is_some(),
    ) {
        cheats.clock = match cheats.clock {
            Some(_) => None,
            None => Some(game.time_left),
        };
    }
    if switch(
        ui,
        row(29.0),
        "The ground is always up to something",
        cheats.wild,
    ) {
        cheats.wild = !cheats.wild;
    }
}

// The ten pitches, very small.
fn grounds_row(app: &mut App, y: f32) {
    let step = AREA.w / worlds::WORLDS.len() as f32;
    let here = app.game.ground.place;
    let mut picked = None;
    for (n, world) in worlds::WORLDS.iter().enumerate() {
        let area = Rect::new(AREA.x + n as f32 * step, y, step - 6.0, 124.0);
        let hit = app.ui.press(area, Cue::Toggle);
        let on = n == here;
        round_rect(area, 9.0, if hit.hover { HOVER } else { PANEL });
        if on {
            round_line(area, 9.0, 2.0, ACCENT);
        }
        let wide = area.w - 12.0;
        let scale = wide / W;
        let ground = grounds::Ground::at(n);
        placed(vec2(area.x + 6.0, y + 8.0), 0.0, vec2(scale, scale), || {
            pitches::draw_under(&ground, false);
        });
        for (row, line) in wrapped(world.name, wide, 16.0).iter().enumerate() {
            let color = if on { TEXT } else { SOFT };
            let y = y + 84.0 + row as f32 * 18.0;
            draw_centered(line, area.x + area.w * 0.5, y + 6.0, 16.0, color);
        }
        app.ui.explain(area, || {
            tips::Tip::list(world.name, vec![(world.rule.to_owned(), SOFT)])
        });
        if hit.clicked {
            picked = Some(n);
        }
    }
    if let Some(place) = picked {
        get_to_a_match(app);
        app.game.ground = grounds::Ground::at(place);
        line_up_again(&mut app.game);
    }
}

// ---- Thinking

pub(crate) fn thinking(app: &mut App) {
    let tabs = Rect::new(AREA.x + AREA.w - 470.0, 34.0, 470.0, 44.0);
    let names = DIFFICULTIES.map(|(name, _)| name);
    let now = app.game.settings.difficulty;
    if let Some(level) = app.ui.choice(tabs, &names, now) {
        if app.game.test {
            app.game.settings.difficulty = level;
        } else {
            app.settings.difficulty = level;
            app.apply_settings();
        }
        app.lab.cheats.skill[1] = None;
        let game = &mut app.game;
        let late = game.late();
        game.skill[1] = mind::Skill::opponents(late, level);
        let team = game.opponent();
        game.skill[1].add(team.skill.0, team.skill.1);
    }
    for side in 0..2 {
        let area = Rect::new(AREA.x + side as f32 * 512.0, AREA.y, 500.0, AREA.h);
        head(app, side, area);
    }
}

fn head(app: &mut App, side: usize, area: Rect) {
    let title = ["Your teammates", "The other team"][side];
    let mut y = titled(area, title) - 2.0;
    let (x, wide) = (area.x + 18.0, area.w - 36.0);
    let mut row = || {
        y += 24.0;
        Rect::new(x, y - 24.0, wide, 24.0)
    };
    let cheats = &app.lab.cheats;
    let held = cheats.skill[side].is_some() || cheats.weights[side].is_some();
    if held {
        let button = Rect::new(area.x + area.w - 158.0, area.y + 8.0, 140.0, 34.0);
        if app.ui.button(button, "Put back", Look::Plain) {
            let cheats = &mut app.lab.cheats;
            cheats.skill[side] = None;
            cheats.weights[side] = None;
            cheats.system[side] = None;
            let game = &mut app.game;
            if side == 0 {
                game.skill[0] = mind::Skill::teammates();
                game.weights[0] = ai::Weights::default();
            } else {
                let players = game.players.clone();
                teams::line_up(game);
                game.players = players;
            }
        }
    }
    let mut skill = app.game.skill[side];
    let mut weights = app.game.weights[side];
    let mut changed = false;
    for (name, value) in skill.parts() {
        changed |= slider(app, row(), name, value, (0.02, 1.0));
    }
    if changed {
        app.game.skill[side] = skill;
        app.lab.cheats.skill[side] = Some(skill);
    }
    let split = row();
    rule(x, split.y + 5.0, wide);
    let mut changed = false;
    let count = (TEAMS.len() + BOSSES) as i32;
    let system = app.lab.cheats.system[side];
    let own = app.game.fixtures[app.game.stage - 1];
    let (name, from) = match (system, side) {
        (Some(id), _) => (teams::team(id).name, id as i32),
        (None, 0) => ("Themselves", -1),
        (None, _) => (teams::team(own).name, own as i32),
    };
    let by = turner(&mut app.ui, row(), "They play like", name, 210.0);
    if by != 0 {
        let id = (from + by).rem_euclid(count) as usize;
        weights = ai::Weights::default();
        (teams::team(id).system)(&mut weights);
        app.lab.cheats.system[side] = Some(id);
        changed = true;
    }
    for (name, value, range) in weights.parts() {
        changed |= slider(app, row(), name, value, range);
    }
    let pressers = weights.pressers.to_string();
    let by = stepper(&mut app.ui, row(), "Chasing the ball", &pressers);
    if by != 0 {
        weights.pressers = weights.pressers.saturating_add_signed(by as isize).min(4);
        changed = true;
    }
    let places = ["Front", "Left", "Right", "Back"];
    let who = weights.feed.map_or("Nobody", |n| places[n.min(3)]);
    let by = stepper(&mut app.ui, row(), "Everybody looks for", who);
    if by != 0 {
        let now = weights.feed.map_or(0, |n| n as i32 + 1);
        weights.feed = ((now + by).rem_euclid(5) as usize).checked_sub(1);
        changed = true;
    }
    if switch(
        &mut app.ui,
        row(),
        "The back goes forward too",
        weights.overload,
    ) {
        weights.overload = !weights.overload;
        changed = true;
    }
    if changed {
        app.game.weights[side] = weights;
        app.lab.cheats.weights[side] = Some(weights);
    }
}

// ---- Scenes

const GOALS: [&str; 10] = [
    "Name card",
    "Comic page",
    "Big screen",
    "Front page",
    "Foil card",
    "Landing",
    "Pop art",
    "Lift-off",
    "High score",
    "Concert",
];
const CONCEDED: [&str; 10] = [
    "Name card",
    "Own little cloud",
    "No signal",
    "Sad page",
    "Sinking",
    "Shattered",
    "Blue screen",
    "Silent film",
    "Desert",
    "Game over",
];
const WON: [&str; 3] = ["Line-up", "Parade", "Night sky"];
const LOST: [&str; 3] = ["Lights out", "The coach home", "Here lies"];

pub(crate) fn scenes(app: &mut App) {
    let pools: [(&str, Pool, &[&str]); 4] = [
        ("You score", Pool::Goal, &GOALS),
        ("They score", Pool::Concede, &CONCEDED),
        ("You win", Pool::Win, &WON),
        ("You lose", Pool::Loss, &LOST),
    ];
    let mut picked = None;
    for (column, (title, pool, names)) in pools.into_iter().enumerate() {
        let area = Rect::new(AREA.x + column as f32 * 256.0, AREA.y, 244.0, 480.0);
        let top = titled(area, title);
        for (n, name) in names.iter().enumerate() {
            let place = Rect::new(area.x + 10.0, top + 4.0 + n as f32 * 41.0, 224.0, 38.0);
            if item(&mut app.ui, place, name, SOFT, false) {
                picked = Some((pool, n, false));
            }
        }
        if pool == Pool::Win {
            let place = Rect::new(area.x + 10.0, top + 4.0 + 3.0 * 41.0, 224.0, 38.0);
            if item(&mut app.ui, place, "The title", ACCENT, false) {
                picked = Some((pool, 0, true));
            }
        }
    }
    let line = "Whoever plays up front is the one it is about. A click ends a scene, and you come back here.";
    draw_text(line, AREA.x, AREA.y + 516.0, 18.0, MUTED);
    let Some((pool, scene, title)) = picked else {
        return;
    };
    let game = &mut app.game;
    app.lab.kept = Some(Kept {
        phase: game.phase,
        winner: game.winner,
        stage: game.stage,
        autoplay: game.autoplay,
    });
    if title {
        game.stage = game.length();
    } else if game.is_final() && pool == Pool::Win {
        // The last match always ends with the title.
        game.stage -= 1;
    }
    game.paused = false;
    celebration::rehearse(game, pool, scene);
    app.open(Screen::Match);
}

// ---- Numbers

pub(crate) fn numbers(app: &mut App) {
    play_some(app);
    let left = Rect::new(AREA.x, AREA.y, 580.0, AREA.h);
    let played = app.lab.rematches.as_ref();
    let played = played.filter(|r| !r.played.is_empty());
    let title = match played {
        Some(r) => format!("On average, after {} matches", r.played.len()),
        None => "This match so far".to_owned(),
    };
    let top = titled(left, &title);
    draw_right("You", left.x + 460.0, top - 14.0, SMALL, MUTED);
    draw_right("Them", left.x + 558.0, top - 14.0, SMALL, MUTED);
    let all: Vec<diagnostics::MatchStats> = match played {
        Some(r) => r.played.iter().map(|(_, _, stats)| *stats).collect(),
        None => vec![app.game.stats],
    };
    for (n, (name, sides)) in diagnostics::averages(&all).into_iter().enumerate() {
        let y = top + 12.0 + n as f32 * 18.6;
        let name = name.replace('_', " ").replace("pct", "in percent");
        let name = name[..1].to_uppercase() + &name[1..];
        draw_text(&name, left.x + 18.0, y, SMALL, SOFT);
        for (side, value) in sides.into_iter().enumerate() {
            let right = left.x + 460.0 + side as f32 * 98.0;
            let color = if value > sides[1 - side] { TEXT } else { MUTED };
            draw_right(&format!("{value:.1}"), right, y, SMALL, color);
        }
    }
    let right = Rect::new(AREA.x + 592.0, AREA.y, 420.0, AREA.h);
    let top = titled(right, "Let the computer play it");
    let row = Rect::new(right.x + 18.0, top + 2.0, right.w - 36.0, 44.0);
    let running = app.lab.rematches.as_ref().map_or(0, |r| r.left);
    if running > 0 {
        if app
            .ui
            .button(row, &format!("Stop, {running} to go"), Look::Plain)
        {
            app.lab.rematches = None;
        }
    } else if let Some(pressed) = buttons(&mut app.ui, row, &["This one", "Everybody"]) {
        let everybody = pressed == 1;
        app.lab.rematches = Some(Rematches {
            everybody,
            left: if everybody {
                4 * (TEAMS.len() + BOSSES)
            } else {
                60
            },
            played: Vec::new(),
        });
    }
    let Some(r) = app.lab.rematches.as_ref() else {
        let text = "Plays your five, with the cards, classes and thinking they have now, against the team that waits, or four times against every team there is. Both sides are played by the computer.";
        paragraph(text, right.x + 18.0, top + 82.0, right.w - 36.0, 18.0, SOFT);
        return;
    };
    let wins = |team: Option<usize>| {
        let of = r
            .played
            .iter()
            .filter(|(t, ..)| team.is_none_or(|w| w == *t));
        let (count, won) = of.fold((0, 0), |(count, won), (_, winner, _)| {
            (count + 1, won + (*winner == Some(Side::Home)) as u32)
        });
        (count, won)
    };
    let (count, won) = wins(None);
    let share = 100.0 * won as f32 / count.max(1) as f32;
    let line = format!("You win {won} of {count}, {share:.0} in 100");
    draw_text(&line, right.x + 18.0, top + 76.0, 20.0, TEXT);
    if !r.everybody {
        return;
    }
    for id in 0..TEAMS.len() + BOSSES {
        let (count, won) = wins(Some(id));
        let x = right.x + 18.0 + (id / 13) as f32 * 198.0;
        let y = top + 112.0 + (id % 13) as f32 * 33.0;
        draw_team_face(id, vec2(x + 11.0, y - 6.0), 9.0);
        let name = teams::team(id).name;
        draw_text(name, x + 28.0, y, fit(name, 108.0, SMALL), SOFT);
        let color = match won * 2 {
            _ if count == 0 => MUTED,
            twice if twice > count => GOOD,
            twice if twice < count => BAD,
            _ => TEXT,
        };
        draw_right(&format!("{won}/{count}"), x + 180.0, y, SMALL, color);
    }
}

// One match a frame, so that the window does not freeze.
fn play_some(app: &mut App) {
    let waiting = app.game.fixtures[app.game.stage - 1];
    let Some(r) = app.lab.rematches.as_mut().filter(|r| r.left > 0) else {
        return;
    };
    let count = r.played.len();
    let foe = if r.everybody {
        count % (TEAMS.len() + BOSSES)
    } else {
        waiting
    };
    let other = r.everybody.then_some(foe);
    let (winner, stats) = diagnostics::rematch(&app.game, other, count as u64 + 1);
    r.played.push((foe, winner, stats));
    r.left -= 1;
    // Those matches always use the same luck. Yours should not.
    crate::luck::srand(macroquad::miniquad::date::now().to_bits());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_is_on_the_list() {
        let names = [GOALS.len(), CONCEDED.len(), WON.len(), LOST.len()];
        assert_eq!(celebration::counts(), names);
        assert_eq!(teams::TEAMS.len() + BOSSES, 25);
        assert!(teams::is_boss(24) && !teams::is_boss(15));
    }

    #[test]
    fn matches_for_the_numbers_leave_the_real_one_alone() {
        let mut game = Game::new();
        upgrades::grant(&mut game.players[0], "Chaos Ball");
        game.score = [2, 1];
        let cards = game.players[0].cards.len();
        let (_, stats) = diagnostics::rematch(&game, None, 3);
        assert!(stats.seconds > 5.0);
        let (_, other) = diagnostics::rematch(&game, Some(20), 3);
        assert!(other.seconds > 5.0);
        assert_eq!(game.score, [2, 1]);
        assert_eq!(game.players[0].cards.len(), cards);
        assert!(!game.autoplay && game.phase == Phase::Playing);
    }
}
