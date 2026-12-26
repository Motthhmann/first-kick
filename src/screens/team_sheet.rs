//! The screen before every match: your line-up on a tactics board, one player in
//! detail, and who is waiting on the other side. The run's seed can be changed here.
use crate::app::App;
use crate::cosmetics::{SLOTS, change, options, worn};
use crate::render::{
    draw_full_figure, draw_pitch_lines, draw_portrait, draw_role_badge, draw_team_face,
    quality_color, role_color, upgrade_color,
};
use crate::results::{draw_fixtures, draw_stat_list};
use crate::seed::{LONGEST, Seed};
use crate::squad::{
    ARCHETYPES, BASE_TOTAL, FORMATIONS, ITEM_SLOTS, ITEMS, KEEPER_TOTAL, KEEPERS, PLACES, archetype,
};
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
    /// The seed being typed in, while its field is open.
    pub(crate) typing: Option<String>,
    /// The same for the name of the team.
    pub(crate) naming: Option<String>,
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
    seed(app);
    team_name(app);
    board(app);
    formation(app);
    player(app);
    rival(&mut app.ui, &app.game);
    let ui = &mut app.ui;
    if ui.button(
        Rect::new(32.0, 728.0, 180.0, 48.0),
        "Main menu",
        Look::Plain,
    ) {
        app.board.typing = None;
        app.board.naming = None;
        app.go_to_menu();
    } else if ball_button(ui, app.settings.ball) {
        app.board.typing = None;
        app.board.naming = None;
        app.open(app::Screen::Ball);
    } else if ui.button(
        Rect::new(RIVAL.x, 728.0, RIVAL.w, 48.0),
        "Kick off",
        Look::Primary,
    ) {
        app.board.naming = None;
        app.save();
        app.game.kick_off();
        app.ui.reset();
    }
}

// What they will play with, next to the way out.
fn ball_button(ui: &mut Ui, ball: usize) -> bool {
    let area = Rect::new(224.0, 728.0, 276.0, 48.0);
    let pressed = ui.button(area, "", Look::Plain);
    balls::draw_still(ball, vec2(area.x + 30.0, area.y + 24.0), 14.0, 0.0);
    draw_text("Ball", area.x + 56.0, area.y + 31.0, BODY, MUTED);
    let name = balls::SKINS[ball].name;
    draw_right(name, area.x + area.w - 18.0, area.y + 31.0, BODY, TEXT);
    pressed
}

/// A line of text that can be typed over. Pressing it opens it. Enter or a press anywhere
/// else is done, which returns what was typed. Escape leaves everything as it was.
fn field(
    ui: &mut Ui,
    area: Rect,
    typing: &mut Option<String>,
    shown: &str,
    invitation: &str,
    fits: fn(&str, char) -> Option<char>,
) -> Option<String> {
    let mut done = None;
    // Read the keys before the field reacts, so Enter is not a press as well.
    if let Some(text) = typing {
        while let Some(letter) = get_char_pressed() {
            text.extend(fits(text, letter));
        }
        if is_key_pressed(KeyCode::Backspace) {
            text.pop();
        }
        let control = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        if control && is_key_pressed(KeyCode::V) {
            let pasted = macroquad::miniquad::window::clipboard_get().unwrap_or_default();
            text.clear();
            for letter in pasted.chars() {
                text.extend(fits(text, letter));
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            *typing = None;
        } else if ui.enter || (ui.pressed && !area.contains(ui.mouse)) {
            done = typing.take();
        }
        ui.enter = false;
        ui.step = 0;
    }
    let hit = ui.hit(area);
    let open = typing.is_some();
    round_rect(area, 9.0, if hit.hover { HOVER } else { RAISED });
    let (width, edge) = if open { (2.0, ACCENT) } else { (1.0, LINE) };
    round_line(area, 9.0, width, edge);
    focus_ring(area, 9.0, hit);
    let (x, y) = (area.x + 14.0, area.y + 30.0);
    match typing {
        Some(text) => {
            let size = (22.0 * (area.w - 32.0) / text_width(text, 22.0).max(1.0)).min(22.0);
            draw_text(text, x, y, size, TEXT);
            let caret = x + text_width(text, size) + 3.0;
            if (get_time() * 2.0).fract() < 0.6 {
                draw_rectangle(caret, area.y + 11.0, 2.0, 22.0, ACCENT);
            }
            if text.is_empty() {
                draw_text(invitation, x + 10.0, y, 18.0, MUTED);
            }
        }
        None => {
            let size = (22.0 * (area.w - 28.0) / text_width(shown, 22.0)).min(22.0);
            draw_text(shown, x, y, size, TEXT);
        }
    }
    if hit.clicked && !open && done.is_none() {
        *typing = Some(String::new());
        // Forget whatever was pressed before the field opened.
        while get_char_pressed().is_some() {}
    }
    done
}

// What the team is called. A name of your own stays for every run until you clear it.
fn team_name(app: &mut App) {
    let App {
        ui, board, game, ..
    } = app;
    draw_text("Team", 32.0, 66.0, BODY, SOFT);
    let area = Rect::new(88.0, 36.0, 284.0, 44.0);
    let fits = |text: &str, letter: char| {
        let room = text.chars().count() < names::LONGEST_CLUB;
        (room && names::fits_club(letter)).then_some(letter)
    };
    let hint = "Type a name";
    let mut chosen = field(ui, area, &mut board.naming, &game.team, hint, fits);
    let another = Rect::new(area.x + area.w + 8.0, 36.0, 120.0, 44.0);
    if ui.button(another, "New name", Look::Plain) {
        chosen = Some(names::club(&Seed::random().stream("team", 0)));
    }
    if let Some(name) = chosen {
        app.loadout.name_team(&name);
        app.game.team = app.loadout.team_name(&app.game.seed);
    }
}

// The code this run is made from, and before the first match a way to change it.
fn seed(app: &mut App) {
    let App {
        ui, board, game, ..
    } = app;
    draw_text("Seed", CARD.x, 66.0, BODY, SOFT);
    if game.stage > 1 {
        draw_text(game.seed.text(), CARD.x + 56.0, 67.0, LARGE, TEXT);
        return;
    }
    let area = Rect::new(CARD.x + 52.0, 36.0, 204.0, 44.0);
    let fits = |text: &str, letter: char| {
        let usable = letter.is_ascii_alphanumeric() && text.len() < LONGEST;
        usable.then_some(letter.to_ascii_uppercase())
    };
    let shown = game.seed.text();
    let hint = "Type a seed";
    let typed = field(ui, area, &mut board.typing, shown, hint, fits);
    let mut chosen = typed.and_then(|text| Seed::typed(&text));
    let another = Rect::new(area.x + area.w + 8.0, 36.0, 112.0, 44.0);
    if ui.button(another, "New seed", Look::Plain) {
        chosen = Some(Seed::random());
        board.typing = None;
    }
    let line = "Decides opponents, names and cards";
    draw_right(line, RIVAL.x + RIVAL.w, 66.0, 18.0, MUTED);
    if let Some(seed) = chosen {
        let picked = board.picked;
        app.new_run(seed);
        app.board.picked = picked;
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
            draw_role_badge(p.role, at + vec2(-DISC * 0.92, DISC * 0.66), 9.0);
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
    let hint = if app.game.stage == 1 {
        "Drag to swap players. Point at a stat to see what it does"
    } else {
        "Drag to swap players. Press what they wear to change it"
    };
    draw_text(hint, BOARD.x, 672.0, SMALL, MUTED);
}

fn player(app: &mut App) {
    panel(CARD);
    let place = app.board.picked;
    let before_run = app.game.stage == 1;
    let (x, y, width) = (CARD.x + 20.0, CARD.y, CARD.w - 40.0);
    let p = &app.game.players[place];
    let role = p.role;
    draw_full_figure(p, vec2(x + 34.0, y + 58.0), 25.0);
    let room = if before_run { 130.0 } else { width - 88.0 };
    let size = (30.0 * room / text_width(p.name, 30.0)).min(30.0);
    draw_text(p.name, x + 88.0, y + 50.0, size, TEXT);
    draw_role_badge(role, vec2(x + 98.0, y + 73.0), 9.0);
    draw_text(
        archetype(role).name,
        x + 116.0,
        y + 80.0,
        BODY,
        role_color(role),
    );
    let about = Rect::new(x + 88.0, y + 60.0, 150.0, 28.0);
    app.ui.explain(about, || tips::of_role(role));
    let rename = Rect::new(x + width - 108.0, y + 24.0, 108.0, 36.0);
    if before_run && app.ui.button(rename, "New name", Look::Plain) {
        app.loadout.rename(place);
        app.rebuild_squad();
        return;
    }

    let row = Rect::new(x, y + 112.0, width, 40.0);
    if place < 4 {
        if let Some(to) = app.ui.choice(row, &PLACES[..4], place) {
            swap_places(app, place, to);
            return;
        }
    } else {
        let line = "Plays in goal, and can be passed back to";
        draw_text(line, x, y + 138.0, 18.0, SOFT);
    }
    if before_run {
        // The archetypes by their signs, the four for the goal with their names. The one
        // under the mouse is described.
        let mut described = archetype(role);
        let (kinds, across) = if place < 4 {
            (&ARCHETYPES[..], 5)
        } else {
            (&KEEPERS[..], 2)
        };
        for (n, kind) in kinds.iter().enumerate() {
            let step = (width + 6.0) / across as f32;
            let area = Rect::new(
                x + (n % across) as f32 * step,
                y + 164.0 + (n / across) as f32 * 46.0,
                step - 6.0,
                40.0,
            );
            let hit = app.ui.press(area, Cue::Toggle);
            let chosen = kind.role == role;
            let fill = match (chosen, hit.hover) {
                (true, _) => TEXT,
                (_, true) => HOVER,
                _ => RAISED,
            };
            round_rect(area, 9.0, fill);
            focus_ring(area, 9.0, hit);
            let middle = vec2(area.x + area.w * 0.5, area.y + area.h * 0.5);
            if place < 4 {
                draw_role_badge(kind.role, middle, 12.0);
            } else {
                draw_role_badge(kind.role, vec2(area.x + 24.0, middle.y), 11.0);
                let ink = if chosen { INK } else { TEXT };
                draw_text(kind.name, area.x + 48.0, middle.y + 6.0, BODY, ink);
            }
            if hit.hover || hit.focus {
                described = kind;
            }
            if hit.clicked && !chosen {
                app.loadout.squad[place].role = kind.role;
                app.rebuild_squad();
                return;
            }
        }
        draw_text(
            described.name,
            x,
            y + 278.0,
            19.0,
            role_color(described.role),
        );
        // Everybody has the same number of points. Where they went is the choice.
        let total = if place < 4 { BASE_TOTAL } else { KEEPER_TOTAL };
        let build = format!("{}, {total:.0} points", described.build());
        draw_right(&build, x + width, y + 278.0, SMALL, MUTED);
        draw_text(described.detail, x, y + 301.0, SMALL, SOFT);
        draw_text(described.trait_text, x, y + 323.0, SMALL, SOFT);
    } else {
        run_so_far(&app.game.players[place], x, y + 180.0);
        outfit(
            &mut app.ui,
            &mut app.game.players[place],
            x,
            y + 196.0,
            width,
        );
    }

    let p = &app.game.players[place];
    draw_stat_list(&mut app.ui, p, x, y + 354.0, width, 20.0);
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

// One button for each place on the body. Pressing it goes through what they own.
fn outfit(ui: &mut Ui, p: &mut Player, x: f32, y: f32, width: f32) {
    let half = (width - 8.0) * 0.5;
    for (n, (slot, name)) in SLOTS.into_iter().enumerate() {
        let area = Rect::new(
            x + (n % 2) as f32 * (half + 8.0),
            y + (n / 2) as f32 * 44.0,
            half,
            38.0,
        );
        let owned = options(p, slot).len();
        let text = worn(p, slot).map_or(if owned > 0 { "Nothing" } else { name }, |c| c.look.name);
        let ink = if owned > 0 { TEXT } else { MUTED };
        if owned > 0 {
            let hit = ui.press(area, Cue::Toggle);
            round_rect(area, 9.0, if hit.hover { HOVER } else { RAISED });
            focus_ring(area, 9.0, hit);
            if let Some(card) = worn(p, slot) {
                ui.explain(area, || match card.ability {
                    Some(ability) => tips::of_ability(p, ability),
                    None => tips::of_card(card),
                });
            }
            if hit.clicked {
                change(p, slot);
            }
        } else {
            round_line(area, 9.0, 1.0, LINE);
        }
        let size = (18.0 * (half - 20.0) / text_width(text, 18.0)).min(18.0);
        draw_centered(text, area.x + half * 0.5, area.y + 25.0, size, ink);
    }
}

fn run_so_far(p: &Player, x: f32, y: f32) {
    let r = &p.run;
    let line = format!(
        "Goals {}, assists {}, average rating {:.1}",
        r.goals,
        r.assists,
        r.average()
    );
    draw_text(&line, x, y, SMALL, SOFT);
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

fn rival(ui: &mut Ui, game: &Game) {
    panel(RIVAL);
    let team = game.opponent();
    let kit = game.fixtures[game.stage - 1];
    let (x, y) = (RIVAL.x + 20.0, RIVAL.y);
    let middle = RIVAL.x + RIVAL.w * 0.5;
    draw_text(&game.round(), x, y + 34.0, 18.0, SOFT);
    let left = match RUN_LENGTH - game.stage {
        0 => "Win it for the Moth Cup".to_owned(),
        n => format!("{} wins to the cup", n + 1),
    };
    let right = RIVAL.x + RIVAL.w - 20.0;
    draw_right(
        &left,
        right,
        y + 34.0,
        18.0,
        if game.is_final() { ACCENT } else { MUTED },
    );
    for side in [-1.0, 1.0] {
        draw_team_face(kit, vec2(middle + side * 84.0, y + 106.0), 22.0);
    }
    draw_portrait(&game.players[5], vec2(middle, y + 104.0), 38.0);
    draw_text(team.name, x, y + 196.0, 28.0, TEXT);
    let mut y = paragraph(team.detail, x, y + 221.0, RIVAL.w - 40.0, 18.0, SOFT) + 6.0;
    for habit in team.habits {
        draw_circle(x + 5.0, y - 6.0, 4.0, team.color);
        draw_text(habit, x + 20.0, y, 19.0, TEXT);
        y += 24.0;
    }
    // Who they are, by the same signs they carry on the pitch.
    for (n, p) in game.players[5..].iter().enumerate() {
        let y = RIVAL.y + 352.0 + n as f32 * 39.0;
        rule(x, y - 18.0, RIVAL.w - 40.0);
        draw_role_badge(p.role, vec2(x + 10.0, y - 6.0), 9.0);
        draw_text(p.name, x + 28.0, y, 18.0, TEXT);
        draw_right(archetype(p.role).name, right, y, SMALL, role_color(p.role));
        let about = Rect::new(right - 90.0, y - 17.0, 90.0, 22.0);
        ui.explain(about, || tips::of_role(p.role));
        let abilities = p.abilities.iter();
        let abilities = abilities.map(|a| (title_of(*a).to_owned(), tips::of_ability(p, *a)));
        let look = (SMALL, quality_color(3));
        let room = RIVAL.w - 68.0;
        tips::names(
            ui,
            abilities.collect(),
            vec2(x + 28.0, y + 18.0),
            room,
            look,
        );
    }
    draw_fixtures(game, x + 12.0, RIVAL.y + RIVAL.h - 48.0, 33.5, 10.0);
}
