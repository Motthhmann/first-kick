//! Everything shown when play stops: a goal, the upgrade picks, the result of a match
//! and the summary of a run.
use crate::cosmetics::Choice;
use crate::gadget_art::draw_trophy;
use crate::record::{Record, best_player, rating_of};
use crate::render::{
    draw_full_figure, draw_portrait, draw_role_badge, quality_color, role_color, stat_list,
    upgrade_color,
};
use crate::squad::{archetype, shift};
use crate::tips::{self, Tip};
use crate::ui::draw_text;
use crate::ui::*;
use crate::upgrades::{Deal, next_match, upgrade_target};
use crate::*;

/// Where a button on these screens leads, beyond the match itself.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Go {
    Stay,
    Menu,
    NewRun,
    /// The same opponents, names and cards once more.
    SameSeed,
    /// The lost match of a season once more.
    Again,
    /// Home, after a season.
    Academy,
}

/// What the screen after a match shows besides the match.
#[derive(Default)]
pub(crate) struct After {
    /// The other team's table is open.
    pub(crate) theirs: bool,
    pub(crate) coins: u32,
    /// What was unlocked.
    pub(crate) prizes: Vec<&'static str>,
}

pub(crate) fn show(ui: &mut Ui, game: &mut Game, after: &mut After) -> Go {
    match game.phase {
        Phase::GoalCelebration => celebration::show(ui, game),
        Phase::ChoosePlayer => player_pick(ui, game),
        Phase::ChooseUpgrade => upgrade_pick(ui, game),
        Phase::FullTime => {
            if !celebration::ending(ui, game) {
                return full_time(ui, game, after);
            }
        }
        Phase::Summary => return summary(ui, game),
        Phase::Playing | Phase::TeamSheet | Phase::Signing | Phase::Route => {}
    }
    Go::Stay
}

fn title_block(title: &str, below: &str) {
    draw_centered(title, W * 0.5, 92.0, 48.0, TEXT);
    draw_centered(below, W * 0.5, 130.0, 24.0, SOFT);
}

// A card that can be pressed: one surface step up when the mouse or keyboard is on it.
fn card(ui: &mut Ui, area: Rect) -> bool {
    let hit = ui.press(area, Cue::Card);
    let on = hit.hover || hit.focus;
    round_rect(area, 14.0, if on { RAISED } else { PANEL });
    let edge = if on { fade(TEXT, 0.45) } else { LINE };
    round_line(area, 14.0, if on { 2.0 } else { 1.0 }, edge);
    focus_ring(area, 14.0, hit);
    hit.clicked
}

/// A player's stats with the archetype's own ones brighter. Each explains itself. With
/// `class`, what their class adds or takes stands next to them.
pub(crate) fn draw_stat_list(ui: &mut Ui, p: &Player, at: Vec2, width: f32, row: f32, class: bool) {
    let x = at.x;
    let extra = if class { 34.0 } else { 0.0 };
    for (n, (stat, name, value)) in stat_list(p).into_iter().enumerate() {
        let y = at.y + n as f32 * row;
        let own = archetype(p.role).favours.contains(&stat);
        let area = Rect::new(x - 8.0, y - 6.0 - row * 0.5, width + 16.0, row);
        if area.contains(ui.mouse) {
            round_rect(area, 6.0, HOVER);
        }
        ui.explain(area, || tips::of_stat(p, stat));
        draw_text(name, x, y, 18.0, if own { TEXT } else { SOFT });
        let color = if own { ACCENT } else { fade(TEXT, 0.55) };
        let room = width - 144.0 - extra;
        meter(x + 104.0, y - 9.0, room, value / 10.0, color);
        draw_right(&format!("{value:.0}"), x + width - extra, y, 19.0, TEXT);
        let by = shift(p.role, stat);
        if class && by.abs() > 0.5 {
            let color = if by > 0.0 { GOOD } else { BAD };
            draw_right(&format!("{by:+.0}"), x + width, y, SMALL, color);
        }
    }
}

fn player_pick(ui: &mut Ui, game: &mut Game) {
    cover(fade(BASE, 0.90));
    let (title, below) = match game.deal {
        Deal::Goal => (
            "Who gets an upgrade?",
            "Cards lean toward what each class is good at",
        ),
        Deal::Win => (
            "Who gets the winners' card?",
            "Better odds than after a goal",
        ),
        Deal::Rich => (
            "Who gets the big one?",
            "Quality 2 and up, for beating somebody hard",
        ),
        Deal::Training => ("Who trains today?", "Training cards need no slot"),
    };
    title_block(title, below);
    for i in 0..5 {
        let area = Rect::new(38.0 + i as f32 * 242.0, 168.0, 236.0, 528.0);
        let clicked = card(ui, area);
        let p = &game.players[i];
        let middle = area.x + area.w * 0.5;
        draw_portrait(p, vec2(middle, area.y + 60.0), 27.0);
        draw_centered(p.name, middle, area.y + 124.0, 28.0, TEXT);
        let kind = archetype(p.role).name;
        draw_centered(kind, middle, area.y + 148.0, 19.0, role_color(p.role));
        let about = Rect::new(middle - 80.0, area.y + 130.0, 160.0, 26.0);
        ui.explain(about, || tips::of_role(p.role));
        draw_role_badge(p.role, vec2(area.x + 28.0, area.y + 28.0), 12.0);
        let stats = vec2(area.x + 18.0, area.y + 184.0);
        draw_stat_list(ui, p, stats, area.w - 36.0, 24.0, false);
        rule(area.x + 18.0, area.y + 418.0, area.w - 36.0);
        // Where their paths have got to: three, or two and how many more there are.
        let paths = paths::sorted(p);
        let shown = if paths.len() > 3 { 2 } else { 3 };
        let line = |row: usize| {
            let y = area.y + 446.0 + row as f32 * 24.0;
            (y, Rect::new(area.x + 10.0, y - 18.0, area.w - 20.0, 24.0))
        };
        for (row, n) in paths.iter().take(shown).enumerate() {
            let (y, about) = line(row);
            if about.contains(ui.mouse) {
                round_rect(about, 6.0, HOVER);
            }
            let card = &p.cards[*n];
            let resting = upgrades::is_resting(p, *n);
            let color = if resting {
                MUTED
            } else {
                quality_color(card.quality)
            };
            draw_centered(card.title, middle, y, 18.0, color);
            ui.explain(about, || tips::of_owned(p, *n));
        }
        if paths.len() > shown {
            let (y, about) = line(shown);
            let rest = paths.iter().skip(shown);
            let rest: Vec<(String, Color)> =
                rest.map(|n| (p.cards[*n].title.to_owned(), SOFT)).collect();
            let text = format!("and {} more", rest.len());
            draw_centered(&text, middle, y, 18.0, MUTED);
            ui.explain(about, || Tip::list("Also", rest));
        }
        if paths.is_empty() {
            let count = p.cards.len();
            let text = match count {
                0 => "No cards yet".to_owned(),
                1 => "1 training card".to_owned(),
                n => format!("{n} training cards"),
            };
            draw_centered(&text, middle, area.y + 446.0, 18.0, MUTED);
        }
        let (passive, active) = upgrades::slots_used(p);
        let key = if active > 0 { "F taken" } else { "F free" };
        let slots = format!("{passive} of {} slots, {key}", upgrades::PASSIVE_SLOTS);
        draw_centered(&slots, middle, area.y + 514.0, SMALL, MUTED);
        if clicked {
            upgrade_target(game, i);
            ui.reset();
            return;
        }
    }
    let foot = match game.season {
        Some(_) => "Cards stay with a player for the whole season",
        None => "Cards stay with a player for the whole run",
    };
    draw_centered(foot, W * 0.5, 740.0, BODY, MUTED);
}

/// Where a card would go if this player took it, and what it would push out.
fn slot_note(p: &Player, card: &upgrades::Upgrade) -> (String, Color) {
    if card.quality == 1 {
        return ("Always counts, needs no slot".to_owned(), MUTED);
    }
    let mut with = p.clone();
    let full = upgrades::take(&mut with, *card);
    let out = with.bench.iter().find(|t| !p.bench.contains(t));
    if let Some(title) = out.filter(|_| full) {
        return (format!("Slots are full: {title} would rest"), ACCENT);
    }
    let (before, after) = (upgrades::slots_used(p), upgrades::slots_used(&with));
    let from = card
        .from
        .iter()
        .find(|t| p.cards.iter().any(|c| c.title == **t));
    let grows = from.filter(|_| after.0 + after.1 <= before.0 + before.1);
    let line = match (grows, card.power) {
        (Some(from), _) => format!("Stays in the slot of {from}"),
        (_, Some(_)) => "Goes on the F key".to_owned(),
        _ => format!("Takes slot {} of {}", after.0, upgrades::PASSIVE_SLOTS),
    };
    (line, SOFT)
}

fn upgrade_pick(ui: &mut Ui, game: &mut Game) {
    cover(fade(BASE, 0.90));
    let target = game.pending_target.unwrap_or(0);
    let p = &game.players[target];
    let kind = archetype(p.role).name;
    let foot = match (game.deal, &game.season) {
        (Deal::Goal, _) => "Then play goes on",
        (_, None) => "Then on to the next team",
        _ => "Then on along the road",
    };
    title_block(&format!("Pick a card for {}", p.name), foot);
    let mut picked = None;
    for (i, c) in game.cards.iter().enumerate() {
        let area = Rect::new(46.0 + i as f32 * 404.0, 160.0, 380.0, 576.0);
        if card(ui, area) {
            picked = Some(*c);
        }
        // The player as they would look with it.
        let mut look = p.clone();
        upgrades::take(&mut look, *c);
        look.outfit[c.look.slot as usize] = Choice::Card(look.cards.len() - 1);
        let middle = area.x + area.w * 0.5;
        let size = 40.0 * cosmetics::snug(&look);
        draw_full_figure(&look, vec2(middle, area.y + 134.0), size);
        if c.look.name != c.title {
            draw_centered(c.look.name, middle, area.y + 218.0, SMALL, MUTED);
        }

        let color = quality_color(c.quality);
        let (x, room) = (area.x + 24.0, area.w - 48.0);
        let right = x + room;
        for pip in 0..c.quality {
            draw_circle(x + 7.0 + pip as f32 * 20.0, area.y + 32.0, 6.0, color);
        }
        let after = x + c.quality as f32 * 20.0 + 6.0;
        let quality = format!("Quality {}", c.quality);
        draw_text(&quality, after, area.y + 38.0, BODY, color);
        let steps = paths::steps(c.title, Some(p));
        let owned = |t: &&str| p.cards.iter().any(|o| o.title == *t);
        let (label, tint) = if c.quality > 1 && c.from.iter().any(owned) {
            ("Next step", ACCENT)
        } else if !c.only.is_empty() {
            (kind, role_color(p.role))
        } else {
            ("", TEXT)
        };
        draw_right(label, right, area.y + 38.0, 18.0, tint);

        let size = stage::fit(c.title, room, 36.0);
        draw_text(c.title, x, area.y + 262.0, size, TEXT);
        round_rect(
            Rect::new(x, area.y + 274.0, 56.0, 4.0),
            2.0,
            upgrade_color(c.stat),
        );
        let mut y = area.y + 306.0;
        let key = tips::on_the_key(c);
        let new = synergies::started_by(&game.players[..5], target, c);
        let pair = new.first().map_or(String::new(), |link| {
            let [a, b] = link.players;
            let mate = if a == target { b } else { a };
            format!("{} with {}", link.synergy.name, game.players[mate].name)
        });
        let texts = [
            (c.detail, SOFT),
            (c.drawback, BAD),
            (&key, TEXT),
            (&pair, GOOD),
        ];
        let lines: usize = texts
            .iter()
            .map(|(t, _)| wrapped(t, room, BODY).len())
            .sum();
        let size = if lines > 5 { 18.0 } else { BODY };
        for (text, color) in texts {
            if !text.is_empty() {
                y = paragraph(text, x, y, room, size, color) + 4.0;
            }
        }
        // From the bottom up: where it goes, its path, and what it does to their numbers.
        let (note, tint) = slot_note(p, c);
        draw_text(
            &note,
            x,
            area.y + area.h - 18.0,
            stage::fit(&note, room, 18.0),
            tint,
        );
        rule(x, area.y + area.h - 42.0, room);
        let mut foot = area.y + area.h - 54.0;
        if steps.len() > 1 {
            let high = (paths::rows(&steps) * 40.0).clamp(46.0, 84.0);
            let strip = Rect::new(x, foot - high, room, high);
            paths::show(ui, Some(p), &steps, strip, 16.0);
            foot -= high + 12.0;
        }
        for (n, (stat, before, after)) in tips::changes(p, c).iter().rev().enumerate() {
            let y = foot - 4.0 - n as f32 * 24.0;
            let about = Rect::new(x - 8.0, y - 18.0, room + 16.0, 24.0);
            if about.contains(ui.mouse) {
                round_rect(about, 6.0, HOVER);
            }
            ui.explain(about, || tips::of_stat(p, *stat));
            draw_text(stat.name(), x, y, 18.0, SOFT);
            let up = after > before;
            let (low, high) = if up { (before, after) } else { (after, before) };
            let bar = Rect::new(x + 104.0, y - 9.0, room - 188.0, 6.0);
            let color = if up { GOOD } else { BAD };
            meter(bar.x, bar.y, bar.w, high / 10.0, color);
            round_rect(Rect::new(bar.x, bar.y, bar.w * low / 10.0, 6.0), 3.0, SOFT);
            draw_right(&format!("{before:.0} to {after:.0}"), right, y, 18.0, color);
        }
    }
    let Some(upgrade) = picked else {
        return;
    };
    let name = p.name;
    let new = synergies::started_by(&game.players[..5], target, &upgrade);
    upgrades::take(&mut game.players[target], upgrade);
    ui.reset();
    if game.deal == Deal::Training {
        game.deal = Deal::Goal;
        game.phase = Phase::Route;
        if let Some(season) = &mut game.season {
            season.go_on();
        }
    } else if game.deal != Deal::Goal {
        next_match(game);
    } else {
        game.selected = target.min(3);
        game.phase = Phase::Playing;
        game.mouse_busy = true;
        game.restart(game.kick_side);
        match new.first() {
            Some(link) => {
                let [a, b] = link.players.map(|i| game.players[i].name);
                game.toast(&format!("{a} and {b}: {}", link.synergy.name));
            }
            None => game.toast(&format!("{name} has {}", upgrade.title)),
        }
    }
}

// ---- Tables of what players did

pub(crate) struct Column {
    title: &'static str,
    width: f32,
    value: fn(&Record) -> String,
}

fn of(done: u32, tried: u32) -> String {
    if tried == 0 {
        "0".to_owned()
    } else {
        format!("{done}/{tried}")
    }
}

const GOALS: Column = Column {
    title: "Goals",
    width: 72.0,
    value: |r| r.goals.to_string(),
};
const ASSISTS: Column = Column {
    title: "Assists",
    width: 78.0,
    value: |r| r.assists.to_string(),
};
const SHOTS: Column = Column {
    title: "On target",
    width: 92.0,
    value: |r| of(r.on_target, r.shots),
};
const PASSES: Column = Column {
    title: "Passes",
    width: 88.0,
    value: |r| of(r.passes_done, r.passes),
};
const HIGH: Column = Column {
    title: "High passes",
    width: 108.0,
    value: |r| of(r.high_done, r.high),
};
const TACKLES: Column = Column {
    title: "Tackles",
    width: 80.0,
    value: |r| r.tackles.to_string(),
};
const SAVES: Column = Column {
    title: "Saves",
    width: 70.0,
    value: |r| r.saves.to_string(),
};

pub(crate) const ALL_COLUMNS: &[Column] = &[
    GOALS,
    ASSISTS,
    SHOTS,
    PASSES,
    HIGH,
    Column {
        title: "Key passes",
        width: 100.0,
        value: |r| r.key_passes.to_string(),
    },
    TACKLES,
    Column {
        title: "Interceptions",
        width: 116.0,
        value: |r| r.interceptions.to_string(),
    },
    Column {
        title: "Dribbles",
        width: 84.0,
        value: |r| r.dribbles.to_string(),
    },
    SAVES,
];

pub(crate) const MAIN_COLUMNS: &[Column] = &[GOALS, ASSISTS, SHOTS, PASSES, HIGH, TACKLES, SAVES];

fn rating_color(rating: f32) -> Color {
    match rating {
        r if r >= 9.0 => Color::from_hex(0x58b7e8),
        r if r >= 7.0 => GOOD,
        r if r >= 5.5 => Color::from_hex(0xe9b04f),
        _ => BAD,
    }
}

fn draw_rating(rating: f32, middle: f32, y: f32) {
    let chip = Rect::new(middle - 26.0, y, 52.0, 30.0);
    // Coloured by the number on show, so a 7.0 is never amber.
    let shown = (rating * 10.0).round() / 10.0;
    round_rect(chip, 7.0, rating_color(shown));
    draw_centered(&format!("{rating:.1}"), middle, y + 22.0, BODY, INK);
}

/// "Phantom", "Quickstep x2", the furthest along first, and what they do.
fn upgrade_names(p: &Player) -> Vec<(String, Tip)> {
    let mut names: Vec<(String, Tip)> = paths::sorted(p)
        .into_iter()
        .map(|n| (p.cards[n].title.to_owned(), tips::of_owned(p, n)))
        .collect();
    names.extend(paths::training(p).into_iter().map(|(card, count)| {
        let name = match count {
            1 => card.title.to_owned(),
            _ => format!("{} x{count}", card.title),
        };
        (name, tips::of_card(card))
    }));
    names
}

pub(crate) struct Row<'a> {
    pub(crate) player: &'a Player,
    pub(crate) record: &'a Record,
    pub(crate) rating: f32,
}

/// One row per player, with their upgrades underneath. Rows are 76 tall.
pub(crate) fn draw_table(ui: &mut Ui, area: Rect, rows: &[Row], columns: &[Column]) {
    panel(area);
    let numbers: f32 = columns.iter().map(|c| c.width).sum();
    let right = area.x + area.w - 16.0;
    let first = right - numbers;
    let rating_at = first - 16.0;
    let head = area.y + 30.0;
    draw_text("Player", area.x + 20.0, head, SMALL, MUTED);
    draw_centered("Rating", rating_at, head, SMALL, MUTED);
    let mut x = first;
    for column in columns {
        x += column.width;
        draw_right(column.title, x, head, SMALL, MUTED);
    }
    let best = |value: fn(&Record) -> u32| rows.iter().map(|r| value(r.record)).max();
    let most_goals = best(|r| r.goals).unwrap_or(0);
    for (n, row) in rows.iter().enumerate() {
        let y = area.y + 44.0 + n as f32 * 76.0;
        rule(area.x + 16.0, y, area.w - 32.0);
        let p = row.player;
        draw_portrait(p, vec2(area.x + 46.0, y + 40.0), 17.0);
        // Up to the rating, however long the name is.
        let room = rating_at - 26.0 - area.x - 84.0 - 32.0;
        let size = (22.0 * room / text_width(p.name, 22.0)).min(22.0);
        draw_text(p.name, area.x + 84.0, y + 34.0, size, TEXT);
        let after = area.x + 100.0 + text_width(p.name, size);
        draw_role_badge(p.role, vec2(after, y + 27.0), 8.0);
        let badge = Rect::new(after - 12.0, y + 15.0, 24.0, 24.0);
        ui.explain(badge, || tips::of_role(p.role));
        let upgrades = upgrade_names(p);
        let at = vec2(area.x + 84.0, y + 62.0);
        if upgrades.is_empty() {
            draw_text("No cards yet", at.x, at.y, SMALL, MUTED);
        }
        tips::names(ui, upgrades, at, area.w - 110.0, (SMALL, MUTED));
        draw_rating(row.rating, rating_at, y + 12.0);
        let mut x = first;
        for column in columns {
            x += column.width;
            let value = (column.value)(row.record);
            let top = column.title == GOALS.title && row.record.goals == most_goals;
            let color = match value.as_str() {
                "0" => MUTED,
                _ if top => ACCENT,
                _ => TEXT,
            };
            draw_right(&value, x, y + 34.0, 21.0, color);
        }
    }
}

/// The teams of the run with the scores so far, and the cup behind the last of them. The
/// next one has a ring.
pub(crate) fn draw_fixtures(game: &Game, x: f32, y: f32, gap: f32, radius: f32) {
    for (n, team) in game.fixtures.iter().enumerate() {
        let center = vec2(x + n as f32 * gap, y);
        let result = game.results.get(n);
        let decided = n < game.stage || teams::is_boss(*team);
        if game.season.is_some() && !decided {
            // Nobody knows yet who that will be.
            draw_circle(center.x, center.y, radius * 0.4, fade(TEXT, 0.25));
            continue;
        }
        if n == game.results.len()
            && game.winner != Some(Side::Away)
            && game.phase != Phase::Summary
        {
            draw_circle_lines(center.x, center.y, radius + 5.0, 2.0, ACCENT);
        }
        render::draw_team_face(*team, center, radius);
        if result.is_none() {
            let shade = if n == game.results.len() { 0.0 } else { 0.62 };
            draw_circle(center.x, center.y, radius * 1.9, fade(PANEL, shade));
        }
        if let Some([ours, theirs]) = result {
            let color = if ours > theirs { TEXT } else { BAD };
            let score = format!("{ours}-{theirs}");
            draw_centered(&score, center.x, center.y + radius + 26.0, SMALL, color);
        }
    }
    let won = game.results.iter().filter(|[a, b]| a > b).count() == game.length();
    let tint = Color::new(1.0, 1.0, 1.0, if won { 1.0 } else { 0.55 });
    let end = x + game.fixtures.len() as f32 * gap;
    let league = game.season.as_ref().map(|s| s.league);
    draw_trophy(league, vec2(end, y - radius * 0.2), radius * 3.6, tint);
}

fn full_time(ui: &mut Ui, game: &mut Game, after: &mut After) -> Go {
    cover(BASE);
    let won = game.winner == Some(Side::Home);
    let team = game.opponent();
    let title = match (won, game.is_final()) {
        (true, true) if game.season.is_some() => "The league is yours",
        (true, true) => "The cup is yours",
        (true, false) => "Full time: won",
        _ => "Full time: lost",
    };
    draw_text(title, 32.0, 68.0, TITLE, TEXT);
    let below = match game.season {
        Some(_) => format!("{} at {}", team.name, game.ground.world().name),
        None => format!("{} against {}", game.round(), team.name),
    };
    draw_text(&below, 32.0, 100.0, BODY, SOFT);

    // The score, with both sides' faces.
    let middle = W * 0.5;
    draw_portrait(&game.players[0], vec2(middle - 128.0, 76.0), 30.0);
    draw_portrait(&game.players[5], vec2(middle + 128.0, 76.0), 30.0);
    let score = format!("{} - {}", game.score[0], game.score[1]);
    draw_centered(&score, middle, 98.0, 64.0, TEXT);

    let best = best_player(game);
    let p = &game.players[best];
    let side = Rect::new(W - 352.0, 32.0, 320.0, 88.0);
    panel(side);
    draw_portrait(p, vec2(side.x + 52.0, side.y + 46.0), 22.0);
    draw_text(
        "Player of the match",
        side.x + 100.0,
        side.y + 34.0,
        SMALL,
        SOFT,
    );
    draw_text(p.name, side.x + 100.0, side.y + 64.0, 24.0, TEXT);
    draw_rating(rating_of(game, best), side.x + 278.0, side.y + 40.0);

    let tabs = Rect::new(32.0, 144.0, 440.0, 44.0);
    if let Some(tab) = ui.choice(tabs, &[&game.team, team.name], after.theirs as usize) {
        after.theirs = tab == 1;
    }
    let first = if after.theirs { 5 } else { 0 };
    let rows: Vec<Row> = (first..first + 5)
        .map(|i| Row {
            player: &game.players[i],
            record: &game.players[i].record,
            rating: rating_of(game, i),
        })
        .collect();
    let table = Rect::new(32.0, 204.0, W - 64.0, 432.0);
    draw_table(ui, table, &rows, ALL_COLUMNS);
    let gap = if game.season.is_some() { 56.0 } else { 64.0 };
    draw_fixtures(game, 60.0, 700.0, gap, 16.0);
    unlocked(ui, &after.prizes, vec2(692.0, 674.0));

    let again = game.season.as_ref().filter(|s| s.again && !won);
    let label = match (&again, game.deal, &game.season) {
        (Some(_), ..) => "Play it again",
        (_, Deal::Goal, None) => "See the whole run",
        (_, Deal::Goal, Some(_)) => "See the whole season",
        _ => "Pick an upgrade",
    };
    let button = Rect::new(W - 292.0, 712.0, 260.0, 52.0);
    if let Some(season) = again {
        let line = match season.replays {
            0 => "That was the last replay".to_owned(),
            n => format!("{n} more after this one"),
        };
        draw_right(&line, W - 32.0, 690.0, 18.0, ACCENT);
    } else if after.coins > 0 {
        draw_right(
            &format!("+{} coins", after.coins),
            W - 32.0,
            690.0,
            BODY,
            ACCENT,
        );
    }
    let playing_again = again.is_some();
    if ui.button(button, label, Look::Primary) {
        ui.reset();
        if playing_again {
            return Go::Again;
        }
        game.phase = match game.deal {
            Deal::Goal => Phase::Summary,
            _ => Phase::ChoosePlayer,
        };
    }
    Go::Stay
}

/// What was just unlocked, as it looks in the album.
fn unlocked(ui: &mut Ui, prizes: &[&'static str], at: Vec2) {
    const SHOWN: usize = 5;
    if prizes.is_empty() {
        return;
    }
    draw_text("New in the album", at.x, at.y, SMALL, MUTED);
    for (n, name) in prizes.iter().enumerate().take(SHOWN) {
        let middle = at + vec2(24.0 + n as f32 * 54.0, 42.0);
        draw_prize(ui, name, middle, 20.0);
    }
    if prizes.len() == 1 {
        draw_text(prizes[0], at.x + 56.0, at.y + 48.0, BODY, TEXT);
    } else if prizes.len() > SHOWN {
        let rest = format!("+{}", prizes.len() - SHOWN);
        draw_text(&rest, at.x + 272.0, at.y + 48.0, 18.0, SOFT);
    }
}

/// A class or a card that can be unlocked, and what it is.
pub(crate) fn draw_prize(ui: &mut Ui, name: &str, middle: Vec2, r: f32) {
    let about = Rect::new(middle.x - r, middle.y - r, r * 2.0, r * 2.0);
    if let Some(card) = upgrades::by_title(name) {
        paths::sticker(card, middle, r, paths::Reach::Owned);
        ui.explain(about, || tips::of_card(card));
    } else if let Some(kind) = squad::by_name(name) {
        draw_role_badge(kind.role, middle, r * 0.8);
        ui.explain(about, || tips::of_role(kind.role));
    }
}

// A number, what it counts, and whose it is.
fn award(x: f32, label: &str, value: String, p: &Player) {
    let area = Rect::new(x, 160.0, 292.0, 96.0);
    panel(area);
    draw_text(label, x + 20.0, area.y + 32.0, SMALL, SOFT);
    draw_text(&value, x + 20.0, area.y + 74.0, 38.0, TEXT);
    let size = (22.0 * 120.0 / text_width(p.name, 22.0)).min(22.0);
    draw_right(p.name, x + 206.0, area.y + 72.0, size, TEXT);
    draw_portrait(p, vec2(x + 246.0, area.y + 58.0), 16.0);
}

fn summary(ui: &mut Ui, game: &Game) -> Go {
    cover(BASE);
    let won = game
        .results
        .iter()
        .filter(|[ours, theirs]| ours > theirs)
        .count();
    let all = game.length();
    let complete = won == all;
    let league = game.season.as_ref().map(|s| worlds::LEAGUES[s.league].name);
    let title = match (complete, league) {
        (true, None) => "Moth Cup winners".to_owned(),
        (true, Some(name)) => format!("{name} winners"),
        (false, None) => "Run over".to_owned(),
        (false, Some(_)) => "Season over".to_owned(),
    };
    draw_text(
        &title,
        32.0,
        68.0,
        TITLE,
        if complete { ACCENT } else { TEXT },
    );
    let below = match game.winner {
        _ if complete => format!("{} beat all {all} teams", game.team),
        Some(Side::Away) => {
            let (foe, round) = (game.opponent().name, game.round().to_lowercase());
            let the = if round.ends_with("-final") {
                "the "
            } else {
                ""
            };
            let short = all - won;
            let prize = if league.is_some() { "title" } else { "cup" };
            format!("Lost to {foe} in {the}{round}, {short} short of the {prize}")
        }
        _ => format!("{} won {won} of {all} matches", game.team),
    };
    draw_text(&below, 32.0, 100.0, BODY, SOFT);
    draw_fixtures(game, 700.0, 58.0, 64.0, 17.0);

    let five = &game.players[..5];
    let most = |value: fn(&Record) -> f32| {
        five.iter()
            .max_by(|a, b| value(&a.run).total_cmp(&value(&b.run)))
            .unwrap_or(&five[0])
    };
    let scorer = most(|r| r.goals as f32);
    let maker = most(|r| r.assists as f32);
    let winner = most(|r| (r.tackles + r.interceptions) as f32);
    let best = most(|r| r.average());
    award(32.0, "Top scorer", scorer.run.goals.to_string(), scorer);
    award(340.0, "Most assists", maker.run.assists.to_string(), maker);
    let taken = winner.run.tackles + winner.run.interceptions;
    award(648.0, "Won the ball most", taken.to_string(), winner);
    award(
        956.0,
        "Best average rating",
        format!("{:.1}", best.run.average()),
        best,
    );

    let rows: Vec<Row> = five
        .iter()
        .map(|player| Row {
            player,
            record: &player.run,
            rating: player.run.average(),
        })
        .collect();
    let table = Rect::new(32.0, 276.0, W - 64.0, 432.0);
    draw_table(ui, table, &rows, ALL_COLUMNS);
    if ui.button(
        Rect::new(32.0, 728.0, 180.0, 48.0),
        "Main menu",
        Look::Plain,
    ) {
        return Go::Menu;
    }
    if let Some(season) = &game.season {
        let line = format!("The season made {} coins", season.earned);
        draw_text(&line, 244.0, 758.0, BODY, SOFT);
        let home = Rect::new(W - 332.0, 728.0, 300.0, 48.0);
        if ui.button(home, "Back to the academy", Look::Primary) {
            return Go::Academy;
        }
        return Go::Stay;
    }
    draw_text("Seed", 244.0, 758.0, SMALL, MUTED);
    let seed = game.seed.text();
    draw_text(seed, 286.0, 760.0, LARGE, TEXT);
    let after = 306.0 + text_width(seed, LARGE);
    if ui.button(Rect::new(after, 728.0, 112.0, 48.0), "Copy", Look::Plain) {
        macroquad::miniquad::window::clipboard_set(seed);
    }
    if ui.button(
        Rect::new(W - 520.0, 728.0, 212.0, 48.0),
        "Same seed again",
        Look::Plain,
    ) {
        return Go::SameSeed;
    }
    if ui.button(
        Rect::new(W - 292.0, 728.0, 260.0, 48.0),
        "New run",
        Look::Primary,
    ) {
        return Go::NewRun;
    }
    Go::Stay
}
