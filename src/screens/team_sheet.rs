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
use crate::squad::{ARCHETYPES, FORMATIONS, KEEPERS, PLACES, REDRAWS, archetype};
use crate::ui::draw_text;
use crate::ui::*;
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
    /// Cards, stats or looks.
    pub(crate) page: usize,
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
    if choosing(app) {
        app.lineup().squad.swap(a, b);
        app.rebuild_squad();
    } else {
        app.game.players.swap(a, b);
    }
    app.board.picked = b;
}

/// Who plays and as what is settled once a season sets off, or once the first card of a
/// cup run is dealt or the run was closed and opened again.
fn choosing(app: &App) -> bool {
    let cards = app.game.players[..5].iter().any(|p| !p.cards.is_empty());
    if app.in_season() {
        app.game.phase == Phase::Signing
    } else {
        app.game.stage == 1 && !cards && app.career.cup.is_none()
    }
}

pub(crate) fn show(app: &mut App) {
    cover(BASE);
    seed(app);
    team_name(app);
    board(app);
    formation(app);
    player(app);
    let signing = app.game.phase == Phase::Signing;
    if signing {
        roster(app);
    } else {
        rival(&mut app.ui, &app.game);
    }
    let ui = &mut app.ui;
    let away = match (app.game.season.is_some(), signing) {
        (true, true) => "Leagues",
        (true, false) => "The road",
        _ => "Main menu",
    };
    let go = if signing { "Set off" } else { "Kick off" };
    if ui.button(Rect::new(32.0, 728.0, 180.0, 48.0), away, Look::Plain) {
        app.board.typing = None;
        app.board.naming = None;
        match away {
            "Leagues" => {
                app.leave_season();
                app.open(app::Screen::Campaign);
            }
            "The road" => {
                app.game.phase = Phase::Route;
                app.ui.reset();
            }
            _ => app.go_to_menu(),
        }
    } else if ball_button(ui, app.settings.ball) {
        app.board.typing = None;
        app.board.naming = None;
        app.open(app::Screen::Ball);
    } else if ui.button(Rect::new(RIVAL.x, 728.0, RIVAL.w, 48.0), go, Look::Primary) {
        app.board.naming = None;
        app.board.typing = None;
        app.save();
        if signing {
            app.set_off();
        } else {
            app.keep_cup();
            app.game.kick_off();
            app.ui.reset();
        }
    }
}

// Everybody at the academy who can play. Pressing one puts them into the picked place.
fn roster(app: &mut App) {
    panel(RIVAL);
    let (x, right) = (RIVAL.x + 20.0, RIVAL.x + RIVAL.w - 20.0);
    draw_text("The academy", x, RIVAL.y + 36.0, 24.0, TEXT);
    let ready = app.career.academy.ready().count();
    draw_right(&format!("{ready} ready"), right, RIVAL.y + 35.0, 18.0, SOFT);
    let place = app.board.picked;
    let line = format!("Press one to play {}", IN_WORDS[place]);
    draw_text(&line, x, RIVAL.y + 62.0, SMALL, MUTED);
    let step = (536.0 / ready.max(1) as f32).min(54.0);
    let mut chosen = None;
    for (n, m) in app.career.academy.ready().enumerate() {
        let area = Rect::new(
            RIVAL.x + 10.0,
            RIVAL.y + 74.0 + n as f32 * step,
            RIVAL.w - 20.0,
            step - 4.0,
        );
        let hit = app.ui.press(area, Cue::Toggle);
        let at = app.five.squad.iter().position(|s| s.id == m.id);
        let fill = if hit.hover { HOVER } else { RAISED };
        if at.is_some() || hit.hover {
            round_rect(area, 8.0, fill);
        }
        focus_ring(area, 8.0, hit);
        let middle = area.y + area.h * 0.5;
        let role = at.map_or(academy::best_class(&m.person), |n| app.five.squad[n].role);
        let p = club::as_player(&m.person, role);
        let r = (area.h * 0.34).min(16.0);
        draw_portrait(&p, vec2(area.x + 26.0, middle), r);
        let tall = area.h > 40.0;
        let y = if tall { middle - 3.0 } else { middle + 6.0 };
        draw_text(p.name, area.x + 54.0, y, 19.0, TEXT);
        draw_role_badge(role, vec2(area.x + area.w - 18.0, middle), 9.0);
        if tall {
            let list = paths::born_with(&p);
            let at = vec2(area.x + 54.0, middle + 17.0);
            tips::names(&mut app.ui, list, at, area.w - 96.0, (SMALL, ACCENT));
        }
        let words = at.map_or("", |n| PLACES[n]);
        draw_right(words, area.x + area.w - 36.0, y, SMALL, SOFT);
        if hit.clicked && at != Some(place) {
            chosen = Some((m.id, m.person.clone(), at));
        }
    }
    let Some((id, person, from)) = chosen else {
        return;
    };
    let best = |person: &traits::Person, place: usize| academy::best_open(person, place == 4);
    let gone = std::mem::replace(
        &mut app.five.squad[place],
        squad::Member {
            id,
            role: best(&person, place),
            person,
        },
    );
    if let Some(from) = from {
        let role = if (from == 4) == gone.role.is_keeper() {
            gone.role
        } else {
            best(&gone.person, from)
        };
        app.five.squad[from] = squad::Member { role, ..gone };
    }
    app.rebuild_squad();
}

const IN_WORDS: [&str; 5] = [
    "up front",
    "on the left",
    "on the right",
    "at the back",
    "in goal",
];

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
pub(crate) fn field(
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
        app.five.team = app.loadout.team.clone();
        app.game.team = app.loadout.team_name(&app.game.seed);
    }
}

// The code this run is made from, and before the first match a way to change it.
fn seed(app: &mut App) {
    let App {
        ui, board, game, ..
    } = app;
    draw_text("Seed", CARD.x, 66.0, BODY, SOFT);
    if game.stage > 1 || (game.season.is_some() && game.phase != Phase::Signing) {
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
    let line = if game.season.is_some() {
        "Decides the road, the teams and the cards"
    } else {
        "Decides opponents, names and cards"
    };
    draw_right(line, RIVAL.x + RIVAL.w, 66.0, 18.0, MUTED);
    if let Some(seed) = chosen {
        let picked = board.picked;
        app.reseed(seed);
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
        app.lineup().formation = picked;
    }
    let detail = FORMATIONS[app.game.formations[0]].detail;
    draw_text(detail, BOARD.x, 644.0, BODY, TEXT);
    let players = &app.game.players;
    let links = synergies::links(players, Side::Home);
    let world = app.game.ground.world();
    if app.game.season.is_some() && app.game.phase != Phase::Signing {
        // Where they play matters more than how to use the mouse.
        let width = text_width(world.name, 18.0);
        draw_text(world.name, BOARD.x, 672.0, 18.0, ACCENT);
        let rest = BOARD.w - width - 12.0;
        let size = stage::fit(world.rule, rest, SMALL);
        if size > 14.0 {
            draw_text(world.rule, BOARD.x + width + 12.0, 672.0, size, SOFT);
        } else {
            let mut lines = wrapped(world.rule, rest, SMALL);
            let first = lines.remove(0);
            draw_text(&first, BOARD.x + width + 12.0, 672.0, SMALL, SOFT);
            let rest = lines.join(" ");
            let size = stage::fit(&rest, BOARD.w, SMALL);
            draw_text(&rest, BOARD.x, 692.0, size, SOFT);
        }
    } else {
        let hint = if app.game.stage == 1 {
            "Drag to swap players. Point at a stat to see what it does"
        } else {
            "Drag to swap players. Press one of their cards to rest it"
        };
        draw_text(hint, BOARD.x, 672.0, SMALL, MUTED);
    }
    if !links.is_empty() {
        let list = pause::named_links(players, links);
        let at = vec2(BOARD.x + 84.0, 716.0);
        draw_text("Synergies", BOARD.x, 716.0, SMALL, MUTED);
        tips::names(&mut app.ui, list, at, BOARD.w - 84.0, (18.0, GOOD));
    }
}

fn player(app: &mut App) {
    panel(CARD);
    let place = app.board.picked;
    let (x, y, width) = (CARD.x + 20.0, CARD.y, CARD.w - 40.0);
    let p = &app.game.players[place];
    let role = p.role;
    let choosing = choosing(app);
    let size = 25.0 * cosmetics::snug(p);
    draw_full_figure(p, vec2(x + 34.0, y + 58.0), size);
    let room = if choosing { 124.0 } else { width - 88.0 };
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
    let swap = Rect::new(x + width - 116.0, y + 24.0, 116.0, 36.0);
    if choosing && !app.in_season() {
        let left = REDRAWS - app.loadout.redrawn;
        let look = if left > 0 {
            Look::Plain
        } else {
            Look::Disabled
        };
        let label = if left > 0 {
            format!("Swap, {left} left")
        } else {
            "No swaps".to_owned()
        };
        if app.ui.button(swap, &label, look) {
            let seed = app.game.seed.clone();
            app.loadout.redraw(place, &seed);
            app.rebuild_squad();
            return;
        }
    }

    let row = Rect::new(x, y + 108.0, width, 40.0);
    if place < 4 {
        if let Some(to) = app.ui.choice(row, &PLACES[..4], place) {
            swap_places(app, place, to);
            return;
        }
    } else {
        let line = "Plays in goal, and can be passed back to";
        draw_text(line, x, y + 134.0, 18.0, SOFT);
    }
    if choosing {
        classes(app, place, x, y, width);
        return;
    }
    let tabs = Rect::new(x, y + 156.0, width, 40.0);
    let pages = ["Cards", "Stats", "Looks"];
    if let Some(page) = app.ui.choice(tabs, &pages, app.board.page) {
        app.board.page = page;
    }
    let p = &mut app.game.players[place];
    match app.board.page {
        0 => paths_page(&mut app.ui, p, x, y + 226.0, width),
        1 => {
            born_with(&mut app.ui, p, x, y + 228.0, width);
            draw_stat_list(&mut app.ui, p, vec2(x, y + 264.0), width, 25.0, true);
            draw_text(
                "On the right: what the class adds or takes",
                x,
                y + 528.0,
                SMALL,
                MUTED,
            );
            run_so_far(p, x, y + 590.0);
        }
        _ => {
            let size = 52.0 * cosmetics::snug(p);
            draw_full_figure(p, vec2(x + width * 0.5, y + 310.0), size);
            outfit(&mut app.ui, p, x, y + 426.0, width);
            draw_text(
                "Press something to wear the next, or nothing",
                x,
                y + 590.0,
                SMALL,
                MUTED,
            );
        }
    }
}

fn born_with(ui: &mut Ui, p: &Player, x: f32, y: f32, width: f32) {
    draw_text("Born with", x, y, SMALL, MUTED);
    let at = x + text_width("Born with", SMALL) + 12.0;
    let list = paths::born_with(p);
    if list.is_empty() {
        draw_text("nothing special", at, y, 18.0, SOFT);
    }
    tips::names(ui, list, vec2(at, y), width - (at - x), (18.0, ACCENT));
}

// The archetypes by their signs, the four for the goal with their names. The one under the
// mouse is described.
fn classes(app: &mut App, place: usize, x: f32, y: f32, width: f32) {
    let role = app.game.players[place].role;
    let mut described = archetype(role);
    let (kinds, across) = if place < 4 {
        (&ARCHETYPES[..], 5)
    } else {
        (&KEEPERS[..], 2)
    };
    let mut picked = None;
    for (n, kind) in kinds.iter().enumerate() {
        let step = (width + 6.0) / across as f32;
        let area = Rect::new(
            x + (n % across) as f32 * step,
            y + 158.0 + (n / across) as f32 * 46.0,
            step - 6.0,
            40.0,
        );
        let hit = app.ui.press(area, Cue::Toggle);
        let chosen = kind.role == role;
        let open = squad::is_open(kind.role);
        let fill = match (chosen, hit.hover && open) {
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
        if !open {
            round_rect(area, 9.0, fade(PANEL, 0.72));
            paths::padlock(vec2(area.x + area.w - 14.0, area.y + area.h - 13.0), 8.0);
        }
        if hit.hover || hit.focus {
            described = kind;
        }
        if hit.clicked && !chosen {
            picked = Some(kind.role);
        }
    }
    if let Some(role) = picked {
        if squad::is_open(role) {
            app.lineup().squad[place].role = role;
            app.rebuild_squad();
            return;
        }
        app.ui.cues.push(Cue::Deny);
    }
    let color = role_color(described.role);
    draw_text(described.name, x, y + 272.0, 19.0, color);
    draw_right(described.build(), x + width, y + 272.0, SMALL, MUTED);
    if squad::is_open(described.role) {
        draw_text(described.detail, x, y + 295.0, SMALL, SOFT);
        draw_text(described.trait_text, x, y + 317.0, SMALL, SOFT);
    } else {
        draw_text("Not unlocked yet", x, y + 295.0, SMALL, ACCENT);
        let task = squad::how_to_open(described.role);
        draw_text(&task, x, y + 317.0, SMALL, SOFT);
    }
    let p = &app.game.players[place];
    rule(x, y + 330.0, width);
    born_with(&mut app.ui, p, x, y + 354.0, width);
    draw_stat_list(&mut app.ui, p, vec2(x, y + 382.0), width, 20.0, true);
    // Which cards they get most, as the colours the cards carry.
    let favours = archetype(role).favours;
    let mut at = x;
    let line = y + 598.0;
    let label = if favours.is_empty() {
        "Dealt cards of every kind alike"
    } else {
        "Dealt most"
    };
    draw_text(label, at, line, SMALL, MUTED);
    at += text_width("Dealt most", SMALL) + 14.0;
    for stat in favours {
        let name = stat.name();
        draw_circle(at + 5.0, line - 6.0, 5.0, upgrade_color(*stat));
        draw_text(name, at + 16.0, line, SMALL, SOFT);
        at += text_width(name, SMALL) + 32.0;
    }
}

// Their paths, each in its slot. Pressing one lets it rest, or gets it back.
fn paths_page(ui: &mut Ui, p: &mut Player, x: f32, y: f32, width: f32) {
    let (passive, active) = upgrades::slots_used(p);
    draw_text("Slots", x, y, SMALL, MUTED);
    for n in 0..upgrades::PASSIVE_SLOTS {
        let color = if n < passive { TEXT } else { HOVER };
        draw_circle(x + 54.0 + n as f32 * 18.0, y - 6.0, 6.0, color);
    }
    let key = vec2(x + 132.0, y - 6.0);
    paths::small_key("F", key, 10.0, active > 0);
    draw_right("Press one to rest it", x + width, y, SMALL, MUTED);
    let list = paths::sorted(p);
    let step = (296.0 / list.len().max(1) as f32).min(46.0);
    let mut pressed = None;
    for (row, n) in list.iter().enumerate() {
        let card = &p.cards[*n];
        let resting = upgrades::is_resting(p, *n);
        let area = Rect::new(x, y + 14.0 + row as f32 * step, width, step - 6.0);
        let hit = ui.press(area, Cue::Toggle);
        round_rect(area, 10.0, if hit.hover { HOVER } else { RAISED });
        focus_ring(area, 10.0, hit);
        let middle = area.y + area.h * 0.5;
        let reach = if resting {
            paths::Reach::Open
        } else {
            paths::Reach::Owned
        };
        let r = (area.h * 0.42).min(15.0);
        paths::sticker(card, vec2(area.x + 24.0, middle), r, reach);
        let color = if resting {
            MUTED
        } else {
            quality_color(card.quality)
        };
        draw_text(card.title, area.x + 50.0, middle + 6.0, BODY, color);
        if resting {
            draw_right("Rests", area.x + area.w - 14.0, middle + 6.0, SMALL, MUTED);
        } else if card.power.is_some() {
            let key = vec2(area.x + area.w - 24.0, middle);
            paths::small_key("F", key, 11.0, true);
        }
        ui.explain(area, || tips::of_owned(p, *n));
        if hit.clicked {
            pressed = Some(*n);
        }
    }
    if list.is_empty() {
        let line = "No paths yet. Cards of quality 2 and up take a slot. The next steps of their path stay in it.";
        paragraph(line, x, y + 36.0, width, 18.0, SOFT);
    }
    let trained: Vec<_> = paths::training(p)
        .into_iter()
        .map(|(card, count)| {
            let name = match count {
                1 => card.title.to_owned(),
                _ => format!("{} x{count}", card.title),
            };
            (name, tips::of_card(card))
        })
        .collect();
    rule(x, y + 326.0, width);
    draw_text("Training, always counts", x, y + 350.0, SMALL, MUTED);
    if trained.is_empty() {
        draw_text("None yet", x, y + 374.0, 18.0, SOFT);
    }
    tips::names(ui, trained, vec2(x, y + 374.0), width, (18.0, SOFT));
    if let Some(n) = pressed {
        upgrades::toggle(p, n);
    }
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
                ui.explain(area, || tips::of_card(card));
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

fn rival(ui: &mut Ui, game: &Game) {
    panel(RIVAL);
    let team = game.opponent();
    let kit = game.fixtures[game.stage - 1];
    let (x, y) = (RIVAL.x + 20.0, RIVAL.y);
    let middle = RIVAL.x + RIVAL.w * 0.5;
    draw_text(&game.round(), x, y + 34.0, 18.0, SOFT);
    let title = match &game.season {
        Some(season) => worlds::LEAGUES[season.league].name,
        None => "Moth Cup",
    };
    let left = match game.length() - game.stage {
        0 => format!("Win it for the {title}"),
        n if game.season.is_some() => format!("{} wins to the title", n + 1),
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
        draw_team_face(kit, vec2(middle + side * 84.0, y + 96.0), 22.0);
    }
    draw_portrait(&game.players[5], vec2(middle, y + 94.0), 36.0);
    draw_text(team.name, x, y + 170.0, 28.0, TEXT);
    draw_text(team.style, x, y + 194.0, 18.0, team.color);
    let mut y = paragraph(team.detail, x, y + 217.0, RIVAL.w - 40.0, 18.0, SOFT) + 4.0;
    for habit in team.habits {
        draw_circle(x + 5.0, y - 6.0, 4.0, team.color);
        draw_text(habit, x + 20.0, y, 19.0, TEXT);
        y += 23.0;
    }
    // Who they are, by the same signs they carry on the pitch.
    for (n, p) in game.players[5..].iter().enumerate() {
        let y = RIVAL.y + 345.0 + n as f32 * 42.0;
        rule(x, y - 19.0, RIVAL.w - 40.0);
        draw_role_badge(p.role, vec2(x + 10.0, y - 6.0), 9.0);
        draw_text(p.name, x + 28.0, y, 18.0, TEXT);
        draw_right(archetype(p.role).name, right, y, SMALL, role_color(p.role));
        let about = Rect::new(right - 90.0, y - 17.0, 90.0, 22.0);
        ui.explain(about, || tips::of_role(p.role));
        let mut cards: Vec<_> = paths::sorted(p)
            .into_iter()
            .map(|n| (p.cards[n].title.to_owned(), tips::of_owned(p, n)))
            .collect();
        cards.extend(paths::born_with(p));
        let look = (SMALL, quality_color(3));
        let room = RIVAL.w - 68.0;
        tips::names(ui, cards, vec2(x + 28.0, y + 17.0), room, look);
    }
    let gap = (RIVAL.w - 72.0) / game.fixtures.len() as f32;
    draw_fixtures(game, x + 12.0, RIVAL.y + RIVAL.h - 48.0, gap, 10.0);
}
