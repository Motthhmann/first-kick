//! The pause menu: carry on, look something up or leave, and everything both teams have.
use crate::app::{App, Screen};
use crate::record::rating_of;
use crate::render::{draw_portrait, draw_role_badge, quality_color, role_color};
use crate::results::{MAIN_COLUMNS, Row, draw_table};
use crate::squad::archetype;
use crate::ui::draw_text;
use crate::ui::*;
use crate::*;

const AREA: Rect = Rect::new(368.0, 48.0, 880.0, 720.0);

pub(crate) fn show(app: &mut App) {
    cover(fade(BASE, 0.96));
    let App { ui, game, .. } = app;
    draw_text("Paused", 48.0, 92.0, 48.0, TEXT);
    let seed = game.seed.text();
    let line = format!("{}, seed {seed}", game.round());
    draw_text(&line, 48.0, 124.0, 18.0, SOFT);
    if ui.button(Rect::new(48.0, 160.0, 272.0, 52.0), "Resume", Look::Primary) {
        game.resume();
    }
    let mut y = 232.0;
    let mut entry = |ui: &mut Ui, label: &str| {
        let area = Rect::new(48.0, y, 272.0, 44.0);
        y += 48.0;
        ui.entry(area, label)
    };
    let settings = entry(ui, "Settings");
    let help = entry(ui, "Help");
    let menu = entry(ui, "Main menu");
    let test = game.test;
    let stop = entry(ui, if test { "End the test" } else { "End this run" });
    let lab = app.career.tester && entry(ui, "Test tools");
    paragraph(
        if test {
            "This is a test match. Nothing in it counts, and your real run is waiting."
        } else {
            "The main menu keeps your run. Ending it shows what everyone did so far."
        },
        64.0,
        508.0,
        250.0,
        SMALL,
        MUTED,
    );
    let score = format!("{} - {}", game.score[0], game.score[1]);
    draw_text("Score", 64.0, 700.0, SMALL, MUTED);
    draw_text(&score, 64.0, 738.0, 36.0, TEXT);

    let tabs = Rect::new(AREA.x, AREA.y, 480.0, 44.0);
    let pages = ["This match", "Your cards", "Their cards"];
    if let Some(page) = ui.choice(tabs, &pages, app.pause_page) {
        app.pause_page = page;
        ui.reset();
    }
    match app.pause_page {
        0 => {
            let line = format!("{} against {}", game.team, game.opponent().name);
            draw_text(&line, AREA.x, AREA.y + 88.0, LARGE, SOFT);
            let rows: Vec<Row> = (0..5)
                .map(|i| Row {
                    player: &game.players[i],
                    record: &game.players[i].record,
                    rating: rating_of(game, i),
                })
                .collect();
            let table = Rect::new(AREA.x, AREA.y + 112.0, AREA.w, 432.0);
            draw_table(ui, table, &rows, MAIN_COLUMNS);
        }
        page => team_cards(ui, game, [Side::Home, Side::Away][page - 1]),
    }
    if lab {
        debug::open(app);
    } else if settings {
        app.open(Screen::Settings);
    } else if help {
        app.open(Screen::Help);
    } else if menu {
        app.go_to_menu();
    } else if stop {
        app.game.paused = false;
        app.game.phase = Phase::Summary;
        app.ui.reset();
    }
}

/// One row for everybody: who they are, and every card they have. Each explains itself.
pub(crate) fn team_cards(ui: &mut Ui, game: &Game, side: Side) {
    const ROW: f32 = 114.0;
    let first = 5 * side.idx();
    for (n, p) in game.players[first..first + 5].iter().enumerate() {
        let y = AREA.y + 60.0 + n as f32 * ROW;
        rule(AREA.x, y, AREA.w);
        draw_portrait(p, vec2(AREA.x + 30.0, y + 50.0), 21.0);
        let x = AREA.x + 72.0;
        draw_text(p.name, x, y + 36.0, stage::fit(p.name, 140.0, 22.0), TEXT);
        let about = Rect::new(AREA.x, y + 6.0, 210.0, 34.0);
        ui.explain(about, || tips::of_player(p));
        draw_role_badge(p.role, vec2(x + 9.0, y + 53.0), 8.0);
        let class = archetype(p.role).name;
        draw_text(class, x + 24.0, y + 59.0, SMALL, role_color(p.role));
        let about = Rect::new(x, y + 42.0, 150.0, 22.0);
        ui.explain(about, || tips::of_role(p.role));
        let born = paths::born_with(p);
        tips::names(ui, born, vec2(x, y + 82.0), 190.0, (SMALL, SOFT));
        let cards = Rect::new(AREA.x + 276.0, y + 14.0, AREA.w - 276.0, ROW - 20.0);
        if p.cards.is_empty() {
            draw_text("No cards yet", cards.x, y + 40.0, 18.0, MUTED);
        } else {
            paths::chips(ui, p, cards);
        }
    }
    let y = AREA.y + 60.0 + 5.0 * ROW;
    rule(AREA.x, y, AREA.w);
    let links = synergies::links(&game.players, side);
    draw_text("Synergies", AREA.x, y + 32.0, 18.0, MUTED);
    if links.is_empty() {
        let line = "None yet. Some cards work better with a card a teammate has";
        draw_text(line, AREA.x + 100.0, y + 32.0, 18.0, MUTED);
        return;
    }
    let list = named_links(&game.players, links);
    let look = (18.0, quality_color(3));
    let at = vec2(AREA.x + 100.0, y + 32.0);
    tips::names(ui, list, at, AREA.w - 100.0, look);
}

/// Pairs by name, with a bubble that says who and what.
pub(crate) fn named_links(
    players: &[Player],
    links: Vec<synergies::Link>,
) -> Vec<(String, tips::Tip)> {
    let of = |link: synergies::Link| {
        let who = link.players.map(|i| players[i].name);
        (link.synergy.name.to_owned(), tips::of_link(&link, who))
    };
    links.into_iter().map(of).collect()
}
