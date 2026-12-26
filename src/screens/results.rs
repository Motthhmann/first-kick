//! Everything shown when play stops: a goal, the upgrade picks, the result of a match
//! and the summary of a run.
use crate::abilities::evolution;
use crate::cosmetics::Choice;
use crate::gadget_art::draw_still_cup;
use crate::record::{Record, best_player, rating_of};
use crate::render::{
    ability_line, draw_full_figure, draw_portrait, draw_role_badge, quality_color, role_color,
    stat_list, upgrade_color,
};
use crate::squad::archetype;
use crate::tips::{self, Tip};
use crate::ui::draw_text;
use crate::ui::*;
use crate::upgrades::{card_of, is_favoured, next_match, upgrade_apply, upgrade_target};
use crate::*;

/// Where a button on these screens leads, beyond the match itself.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Go {
    Stay,
    Menu,
    NewRun,
    /// The same opponents, names and cards once more.
    SameSeed,
}

pub(crate) fn show(ui: &mut Ui, game: &mut Game, theirs: &mut bool) -> Go {
    match game.phase {
        Phase::GoalCelebration => celebration::show(ui, game),
        Phase::ChoosePlayer => player_pick(ui, game),
        Phase::ChooseUpgrade => upgrade_pick(ui, game),
        Phase::FullTime => {
            if !celebration::ending(ui, game) {
                full_time(ui, game, theirs);
            }
        }
        Phase::Summary => return summary(ui, game),
        Phase::Playing | Phase::TeamSheet => {}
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

/// A player's stats with the archetype's own ones brighter. Each explains itself.
pub(crate) fn draw_stat_list(ui: &mut Ui, p: &Player, x: f32, y: f32, width: f32, row: f32) {
    for (n, (stat, name, value)) in stat_list(p).into_iter().enumerate() {
        let y = y + n as f32 * row;
        let own = archetype(p.role).favours.contains(&stat);
        let area = Rect::new(x - 8.0, y - 6.0 - row * 0.5, width + 16.0, row);
        if area.contains(ui.mouse) {
            round_rect(area, 6.0, HOVER);
        }
        ui.explain(area, || tips::of_stat(p, stat));
        draw_text(name, x, y, 18.0, if own { TEXT } else { SOFT });
        let color = if own { ACCENT } else { fade(TEXT, 0.55) };
        meter(x + 104.0, y - 9.0, width - 144.0, value / 10.0, color);
        draw_right(&format!("{value:.0}"), x + width, y, 19.0, TEXT);
    }
}

fn player_pick(ui: &mut Ui, game: &mut Game) {
    cover(fade(BASE, 0.90));
    if game.win_pick {
        title_block(
            "Who gets the winners' card?",
            "Better odds than after a goal",
        );
    } else {
        title_block(
            "Who gets an upgrade?",
            "Cards lean toward what each archetype is good at",
        );
    }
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
        draw_stat_list(ui, p, area.x + 18.0, area.y + 188.0, area.w - 36.0, 25.0);
        rule(area.x + 18.0, area.y + 432.0, area.w - 36.0);
        // The newest three, or two and how many more there are.
        let shown = if p.abilities.len() > 3 { 2 } else { 3 };
        let line = |row: usize| {
            let y = area.y + 460.0 + row as f32 * 24.0;
            (y, Rect::new(area.x + 10.0, y - 18.0, area.w - 20.0, 24.0))
        };
        for (row, ability) in p.abilities.iter().rev().take(shown).enumerate() {
            let (y, about) = line(row);
            if about.contains(ui.mouse) {
                round_rect(about, 6.0, HOVER);
            }
            let color = quality_color(card_of(*ability).quality);
            draw_centered(&ability_line(p, *ability), middle, y, 18.0, color);
            ui.explain(about, || tips::of_ability(p, *ability));
        }
        if p.abilities.len() > shown {
            let (y, about) = line(shown);
            let rest = p.abilities.iter().rev().skip(shown);
            let rest: Vec<(String, Color)> = rest.map(|a| (ability_line(p, *a), SOFT)).collect();
            let text = format!("and {} more", rest.len());
            draw_centered(&text, middle, y, 18.0, MUTED);
            ui.explain(about, || Tip::list("Also", rest));
        }
        if p.abilities.is_empty() {
            draw_centered("No abilities yet", middle, area.y + 460.0, 18.0, MUTED);
        }
        if clicked {
            upgrade_target(game, i);
            ui.reset();
            return;
        }
    }
    let foot = "Upgrades stay with a player for the whole run";
    draw_centered(foot, W * 0.5, 740.0, BODY, MUTED);
}

fn upgrade_pick(ui: &mut Ui, game: &mut Game) {
    cover(fade(BASE, 0.90));
    let target = game.pending_target.unwrap_or(0);
    let p = &game.players[target];
    let kind = archetype(p.role).name;
    let foot = if game.win_pick {
        "Then on to the next team"
    } else {
        "Then play goes on"
    };
    title_block(&format!("Pick a card for {}", p.name), foot);
    let mut picked = None;
    for (i, c) in game.cards.iter().enumerate() {
        let area = Rect::new(46.0 + i as f32 * 404.0, 168.0, 380.0, 540.0);
        if card(ui, area) {
            picked = Some(*c);
        }
        let color = quality_color(c.quality);
        let x = area.x + 24.0;
        for pip in 0..c.quality {
            draw_circle(x + 7.0 + pip as f32 * 20.0, area.y + 32.0, 6.0, color);
        }
        let after = x + c.quality as f32 * 20.0 + 6.0;
        let changes = tips::changes(p, c);
        let quality = format!("Quality {}", c.quality);
        draw_text(&quality, after, area.y + 38.0, BODY, color);
        if is_favoured(p.role, c) {
            let label = format!("{kind} card");
            let right = area.x + area.w - 24.0;
            draw_right(&label, right, area.y + 38.0, 18.0, role_color(p.role));
        }
        // The player as they would look with it.
        let mut look = p.clone();
        look.outfit[c.look.slot as usize] = Choice::Card(look.cards.len());
        look.cards.push(*c);
        let middle = area.x + area.w * 0.5;
        draw_full_figure(&look, vec2(middle, area.y + 156.0), 46.0);
        draw_centered(c.look.name, middle, area.y + 254.0, 18.0, MUTED);

        draw_text(c.title, x, area.y + 306.0, 38.0, TEXT);
        let stripe = Rect::new(x, area.y + 320.0, 56.0, 4.0);
        round_rect(stripe, 2.0, upgrade_color(c.stat));
        let mut y = area.y + 358.0;
        for (text, color) in [(c.detail, SOFT), (c.drawback, BAD)] {
            y = paragraph(text, x, y, area.w - 48.0, 23.0, color) + 6.0;
        }
        if let Some(next) = c.ability.and_then(evolution) {
            let line = format!("Evolves when you {}", next.task);
            let bottom = area.y + area.h - 24.0;
            let size = stage::fit(&line, area.w - 48.0, 18.0);
            draw_text(&line, x, bottom, size, quality_color(4));
            let about = Rect::new(x - 8.0, bottom - 22.0, area.w - 32.0, 32.0);
            ui.explain(about, || tips::of_card(card_of(next.into)));
        }
        // What it does to their numbers, from the bottom up.
        let foot = area.y + area.h
            - if c.ability.and_then(evolution).is_some() {
                54.0
            } else {
                24.0
            };
        for (n, (stat, before, after)) in changes.iter().rev().enumerate() {
            let y = foot - n as f32 * 26.0;
            let about = Rect::new(x - 8.0, y - 19.0, area.w - 32.0, 26.0);
            if about.contains(ui.mouse) {
                round_rect(about, 6.0, HOVER);
            }
            ui.explain(about, || tips::of_stat(p, *stat));
            draw_text(stat.name(), x, y, 18.0, SOFT);
            let up = after > before;
            let (low, high) = if up { (before, after) } else { (after, before) };
            let bar = Rect::new(x + 104.0, y - 9.0, area.w - 48.0 - 188.0, 6.0);
            let color = if up { GOOD } else { BAD };
            meter(bar.x, bar.y, bar.w, high / 10.0, color);
            round_rect(Rect::new(bar.x, bar.y, bar.w * low / 10.0, 6.0), 3.0, SOFT);
            let change = format!("{before} to {after}");
            draw_right(&change, area.x + area.w - 24.0, y, 18.0, color);
        }
    }
    let Some(upgrade) = picked else {
        return;
    };
    let name = p.name;
    upgrade_apply(&mut game.players[target], upgrade);
    ui.reset();
    if game.win_pick {
        next_match(game);
    } else {
        game.selected = target.min(3);
        game.phase = Phase::Playing;
        game.mouse_busy = true;
        game.restart(game.kick_side);
        game.toast(&format!("{name} has {}", upgrade.title));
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

/// "Phantom", "Quickstep x2", in the order they were picked up, and what they do.
fn upgrade_names(p: &Player) -> Vec<(String, Tip)> {
    let cards: Vec<&upgrades::Upgrade> = if p.side == Side::Home {
        p.cards.iter().collect()
    } else {
        p.abilities.iter().map(|a| card_of(*a)).collect()
    };
    let mut names: Vec<(&upgrades::Upgrade, u32)> = Vec::new();
    for card in cards {
        match names.iter_mut().find(|(c, _)| c.title == card.title) {
            Some((_, count)) => *count += 1,
            None => names.push((card, 1)),
        }
    }
    let text = |(card, count): (&upgrades::Upgrade, u32)| {
        let tip = match card.ability {
            Some(ability) => tips::of_ability(p, ability),
            None => tips::of_card(card),
        };
        if count > 1 {
            (format!("{} x{count}", card.title), tip)
        } else {
            (card.title.to_owned(), tip)
        }
    };
    names.into_iter().map(text).collect()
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
        let none = if p.side == Side::Home {
            "No upgrades yet"
        } else {
            "No abilities"
        };
        let at = vec2(area.x + 84.0, y + 62.0);
        if upgrades.is_empty() {
            draw_text(none, at.x, at.y, SMALL, MUTED);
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
    let won = game.results.iter().filter(|[a, b]| a > b).count() == RUN_LENGTH;
    let tint = Color::new(1.0, 1.0, 1.0, if won { 1.0 } else { 0.55 });
    let end = x + game.fixtures.len() as f32 * gap;
    draw_still_cup(vec2(end, y - radius * 0.2), radius * 3.6, tint);
}

fn full_time(ui: &mut Ui, game: &mut Game, theirs: &mut bool) {
    cover(BASE);
    let won = game.winner == Some(Side::Home);
    let team = game.opponent();
    let title = match (won, game.is_final()) {
        (true, true) => "The cup is yours",
        (true, false) => "Full time: won",
        _ => "Full time: lost",
    };
    draw_text(title, 32.0, 68.0, TITLE, TEXT);
    let below = format!("{} against {}", game.round(), team.name);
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
    if let Some(tab) = ui.choice(tabs, &[&game.team, team.name], *theirs as usize) {
        *theirs = tab == 1;
    }
    let first = if *theirs { 5 } else { 0 };
    let rows: Vec<Row> = (first..first + 5)
        .map(|i| Row {
            player: &game.players[i],
            record: &game.players[i].record,
            rating: rating_of(game, i),
        })
        .collect();
    let table = Rect::new(32.0, 204.0, W - 64.0, 432.0);
    draw_table(ui, table, &rows, ALL_COLUMNS);
    draw_fixtures(game, 60.0, 700.0, 68.0, 16.0);

    let label = if game.win_pick {
        "Pick an upgrade"
    } else {
        "See the whole run"
    };
    if ui.button(
        Rect::new(W - 292.0, 712.0, 260.0, 52.0),
        label,
        Look::Primary,
    ) {
        game.phase = if game.win_pick {
            Phase::ChoosePlayer
        } else {
            Phase::Summary
        };
        ui.reset();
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
    let complete = won == RUN_LENGTH;
    let title = if complete {
        "Moth Cup winners"
    } else {
        "Run over"
    };
    draw_text(
        title,
        32.0,
        68.0,
        TITLE,
        if complete { ACCENT } else { TEXT },
    );
    let below = match game.winner {
        _ if complete => format!("{} beat all {RUN_LENGTH} teams", game.team),
        Some(Side::Away) => {
            let (foe, round) = (game.opponent().name, game.round().to_lowercase());
            let the = if round.ends_with("-final") {
                "the "
            } else {
                ""
            };
            let short = RUN_LENGTH - won;
            format!("Lost to {foe} in {the}{round}, {short} short of the cup")
        }
        _ => format!("{} won {won} of {RUN_LENGTH} matches", game.team),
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
