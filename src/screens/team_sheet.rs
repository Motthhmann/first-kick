//! The screen before every match: your line-up on a tactics board, one player in
//! detail, and who is waiting on the other side.
use crate::app::App;
use crate::render::{
    draw_pitch_lines, draw_portrait, draw_team_face, quality_color, role_color, upgrade_color,
};
use crate::results::{draw_fixtures, draw_stat_list};
use crate::squad::{ARCHETYPES, FORMATIONS, ITEM_SLOTS, ITEMS, PLACES, archetype};
use crate::ui::draw_text;
use crate::ui::*;
use crate::upgrades::title_of;
use crate::*;

const BOARD: Rect = Rect::new(32.0, 96.0, 468.0, 456.0);
const CARD: Rect = Rect::new(520.0, 96.0, 376.0, 616.0);
const RIVAL: Rect = Rect::new(916.0, 96.0, 332.0, 616.0);
// The board shows this share of the pitch, from your own goal.
const SHOWN: f32 = 0.62;
const DISC: f32 = 25.0;

/// What is being looked at and dragged on the board.
#[derive(Default)]
pub(crate) struct Board {
    pub(crate) picked: usize,
    pub(crate) drag: Option<usize>,
    /// Shown under the item slots after pressing one.
    pub(crate) items_open: bool,
}

fn spot(formation: usize, place: usize) -> Vec2 {
    let (x, y) = match FORMATIONS[formation].spots.get(place) {
        Some(spot) => *spot,
        None => (0.065, 0.5),
    };
    vec2(BOARD.x + BOARD.w * x / SHOWN, BOARD.y + BOARD.h * y)
}

/// Swaps two places. Players keep their upgrades and their records.
pub(crate) fn swap_places(app: &mut App, a: usize, b: usize) {
    if a == b || a > 3 || b > 3 {
        return;
    }
    app.game.players.swap(a, b);
    if app.game.stage == 1 {
        app.loadout.squad.swap(a, b);
        app.rebuild_squad();
    }
    app.board.picked = b;
}

pub(crate) fn show(app: &mut App) {
    cover(BASE);
    draw_text("Team sheet", 32.0, 68.0, TITLE, TEXT);
    let note = if app.game.stage == 1 {
        "Pick your five for the run"
    } else {
        "Positions can still change"
    };
    draw_right(note, BOARD.x + BOARD.w, 68.0, BODY, SOFT);
    board(app);
    formation(app);
    player(app);
    rival(&app.game);
    let ui = &mut app.ui;
    if ui.button(
        Rect::new(32.0, 728.0, 180.0, 48.0),
        "Main menu",
        Look::Plain,
    ) {
        app.go_to_menu();
    } else if ui.button(
        Rect::new(RIVAL.x, 728.0, RIVAL.w, 48.0),
        "Kick off",
        Look::Primary,
    ) {
        app.save();
        app.game.kick_off();
        app.ui.reset();
    }
}

fn board(app: &mut App) {
    draw_pitch_lines(BOARD, SHOWN);
    let formation = app.game.formations[0];
    let mut dropped = None;
    let App {
        ui, board, game, ..
    } = app;
    if !ui.down {
        dropped = board.drag.take().filter(|_| ui.released);
    }
    let mut under = None;
    for (place, p) in game.players.iter().enumerate().take(5) {
        let at = spot(formation, place);
        let area = Rect::new(at.x - DISC, at.y - DISC, DISC * 2.0, DISC * 2.0);
        let hit = ui.hit(area);
        if hit.clicked {
            board.picked = place;
            board.items_open = false;
            if hit.hover && place < 4 {
                board.drag = Some(place);
            }
        }
        // Let go anywhere near a teammate to swap with them.
        if place < 4 && at.distance(ui.mouse) < DISC * 1.8 {
            under = Some(place);
        }
        let dragged = board.drag == Some(place) && at.distance(ui.mouse) > 8.0;
        let target = board.drag.is_some_and(|d| d != place) && under == Some(place);
        if board.picked == place || target {
            let ring = if target { TEXT } else { ACCENT };
            draw_circle_lines(at.x, at.y, DISC + 7.0, 3.0, ring);
        }
        focus_ring(area, DISC, hit);
        if dragged {
            draw_circle(at.x, at.y, DISC, fade(BASE, 0.45));
        } else {
            draw_portrait(p, at, DISC);
        }
        draw_label(p.name, at.x, at.y + DISC + 26.0, 18.0, TEXT);
    }
    if let Some(from) = board
        .drag
        .filter(|d| spot(formation, *d).distance(ui.mouse) > 8.0)
    {
        draw_portrait(&game.players[from], ui.mouse, DISC * 1.1);
    }
    if let (Some(from), Some(to)) = (dropped, under) {
        swap_places(app, from, to);
    }
}

fn formation(app: &mut App) {
    let names: Vec<&str> = FORMATIONS.iter().map(|f| f.name).collect();
    let current = app.game.formations[0];
    let area = Rect::new(BOARD.x, 568.0, BOARD.w, 44.0);
    if let Some(picked) = app.ui.choice(area, &names, current) {
        app.game.formations[0] = picked;
        app.loadout.formation = picked;
    }
    let detail = FORMATIONS[app.game.formations[0]].detail;
    draw_text(detail, BOARD.x, 644.0, BODY, TEXT);
    let hint = "Drag one player onto another to swap them";
    draw_text(hint, BOARD.x, 672.0, SMALL, MUTED);
}

fn player(app: &mut App) {
    panel(CARD);
    let place = app.board.picked;
    let before_run = app.game.stage == 1;
    let (x, y, width) = (CARD.x + 20.0, CARD.y, CARD.w - 40.0);
    let p = &app.game.players[place];
    let role = p.role;
    draw_portrait(p, vec2(x + 34.0, y + 56.0), 30.0);
    draw_text(p.name, x + 88.0, y + 50.0, 30.0, TEXT);
    draw_text(
        archetype(role).name,
        x + 88.0,
        y + 78.0,
        BODY,
        role_color(role),
    );

    let row = Rect::new(x, y + 112.0, width, 40.0);
    if place < 4 {
        if let Some(to) = app.ui.choice(row, &PLACES[..4], place) {
            swap_places(app, place, to);
            return;
        }
    } else {
        draw_text("Plays in goal", x, y + 138.0, BODY, SOFT);
    }
    if before_run {
        if place < 4 {
            for (n, kind) in ARCHETYPES.iter().enumerate() {
                let half = (width - 8.0) * 0.5;
                let area = Rect::new(
                    x + (n % 2) as f32 * (half + 8.0),
                    y + 164.0 + (n / 2) as f32 * 44.0,
                    half,
                    36.0,
                );
                let look = if kind.role == role {
                    Look::Chosen
                } else {
                    Look::Plain
                };
                if app.ui.button(area, kind.name, look) && kind.role != role {
                    app.loadout.squad[place].role = kind.role;
                    app.rebuild_squad();
                    return;
                }
            }
        }
        let detail = archetype(role).detail;
        paragraph(detail, x, y + 274.0, width, 18.0, SOFT);
    } else {
        run_so_far(&app.game.players[place], x, y + 184.0, width);
    }

    let p = &app.game.players[place];
    draw_stat_list(p, x, y + 326.0, width, 22.0);
    // Which cards they get most, as the colours the cards carry.
    let favours = archetype(role).favours;
    let mut at = x;
    let line = y + 556.0;
    if !favours.is_empty() {
        draw_text("Dealt most", at, line, SMALL, MUTED);
        at += text_width("Dealt most", SMALL) + 14.0;
    }
    for stat in favours {
        let name = stat.name();
        draw_circle(at + 5.0, line - 6.0, 5.0, upgrade_color(*stat));
        draw_text(name, at + 16.0, line, SMALL, SOFT);
        at += text_width(name, SMALL) + 32.0;
    }
    items(app, place, x, y + 568.0);
}

fn run_so_far(p: &Player, x: f32, y: f32, width: f32) {
    let r = &p.run;
    let line = format!(
        "Goals {}, assists {}, average rating {:.1}",
        r.goals,
        r.assists,
        r.average()
    );
    draw_text(&line, x, y, 18.0, TEXT);
    let names: Vec<&str> = p.cards.iter().map(|c| c.title).collect();
    let text = if names.is_empty() {
        "No upgrades yet".to_owned()
    } else {
        names.join(", ")
    };
    let lines = wrapped(&text, width, 18.0);
    let hidden = lines.len().saturating_sub(4);
    for (n, line) in lines.iter().skip(hidden).enumerate() {
        draw_text(line, x, y + 28.0 + n as f32 * 23.0, 18.0, SOFT);
    }
}

fn items(app: &mut App, place: usize, x: f32, y: f32) {
    let worn = app.game.players[place].items;
    for (slot, item) in worn.iter().enumerate() {
        let area = Rect::new(x + slot as f32 * 44.0, y, 36.0, 36.0);
        let hit = app.ui.hit(area);
        round_rect(area, 8.0, if hit.hover { HOVER } else { RAISED });
        round_line(area, 8.0, 1.0, fade(TEXT, 0.22));
        focus_ring(area, 8.0, hit);
        let letter = item
            .and_then(|i| ITEMS.get(i))
            .map_or("+", |i| &i.name[..1]);
        draw_centered(letter, area.x + 18.0, area.y + 25.0, 22.0, MUTED);
        if hit.clicked {
            app.board.items_open = true;
            // Pressing a slot goes through what fits: nothing, then each item.
            if app.game.stage == 1 && !ITEMS.is_empty() {
                let next = item.map_or(0, |i| i + 1);
                app.loadout.squad[place].items[slot] = Some(next).filter(|i| *i < ITEMS.len());
                app.rebuild_squad();
            }
        }
    }
    let text = match worn.iter().flatten().filter_map(|i| ITEMS.get(*i)).next() {
        Some(item) => item.detail,
        None if app.board.items_open => "No items in the game yet",
        None => "Item slots",
    };
    let after = x + ITEM_SLOTS as f32 * 44.0 + 8.0;
    draw_text(text, after, y + 24.0, 18.0, MUTED);
}

fn rival(game: &Game) {
    panel(RIVAL);
    let team = game.opponent();
    let kit = game.fixtures[game.stage - 1];
    let (x, y) = (RIVAL.x + 20.0, RIVAL.y);
    let middle = RIVAL.x + RIVAL.w * 0.5;
    let line = format!("Match {} of {RUN_LENGTH}", game.stage);
    draw_text(&line, x, y + 34.0, 18.0, SOFT);
    for side in [-1.0, 1.0] {
        draw_team_face(kit, vec2(middle + side * 92.0, y + 142.0), 26.0);
    }
    draw_team_face(kit, vec2(middle, y + 142.0), 46.0);
    draw_text(team.name, x, y + 246.0, 30.0, TEXT);
    let mut y = paragraph(team.detail, x, y + 274.0, RIVAL.w - 40.0, 18.0, SOFT) + 10.0;
    for habit in team.habits {
        draw_circle(x + 5.0, y - 6.0, 4.0, team.color);
        draw_text(habit, x + 20.0, y, 19.0, TEXT);
        y += 26.0;
    }
    y += 16.0;
    draw_text("Abilities", x, y, SMALL, MUTED);
    y += 26.0;
    for p in &game.players[5..] {
        for ability in &p.abilities {
            draw_text(p.name, x, y, 18.0, SOFT);
            let color = quality_color(3);
            draw_right(title_of(*ability), RIVAL.x + RIVAL.w - 20.0, y, 18.0, color);
            y += 23.0;
        }
    }
    draw_fixtures(game, x + 16.0, RIVAL.y + RIVAL.h - 52.0, 52.0, 12.0);
}
