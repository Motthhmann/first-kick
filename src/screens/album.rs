//! The sticker album: everything that can be unlocked, what it takes, and how far along
//! you are.
use crate::app::{App, Screen};
use crate::pen::mix;
use crate::render::{draw_role_badge, quality_color, role_color};
use crate::results::draw_prize;
use crate::stage::{disc, fit};
use crate::tips;
use crate::ui::draw_text;
use crate::ui::*;
use crate::unlocks::{Prize, TASKS, Task};
use crate::*;

const PER_SIDE: usize = 12;
const SIDE: Vec2 = Vec2::new(604.0, 508.0);
const TOP: f32 = 92.0;

// Classes first, then cards from plain to rare.
fn sorted() -> Vec<&'static Task> {
    let quality = |t: &Task| match t.prize {
        Prize::Class(_) => 0,
        Prize::Card(title) => upgrades::by_title(title).map_or(9, |c| c.quality),
    };
    let mut all: Vec<&Task> = TASKS.iter().collect();
    all.sort_by_key(|t| (t.secret, quality(t)));
    all
}

pub(crate) fn show(app: &mut App) {
    cover(BASE);
    let tasks = sorted();
    let got = tasks.iter().filter(|t| t.is_done(&app.career)).count();
    draw_text("Album", 32.0, 66.0, TITLE, TEXT);
    let line = format!("{got} of {} stickers", tasks.len());
    draw_text(&line, 164.0, 66.0, BODY, MUTED);
    let pages = tasks.len().div_ceil(PER_SIDE * 2);
    app.album_page = app.album_page.min(pages - 1);
    let names: Vec<String> = (0..pages)
        .map(|n| format!("{}-{}", n * 2 + 1, n * 2 + 2))
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let tabs = Rect::new(
        W - 32.0 - 90.0 * pages as f32,
        32.0,
        90.0 * pages as f32,
        44.0,
    );
    if let Some(page) = app.ui.choice(tabs, &names, app.album_page) {
        app.album_page = page;
    }
    // Two pages of an open book.
    let paper = mix(PAPER, BASE, 0.06);
    let book = Rect::new(32.0, TOP, SIDE.x * 2.0 + 8.0, SIDE.y);
    round_rect(
        Rect::new(book.x - 6.0, book.y - 2.0, book.w + 12.0, book.h + 12.0),
        8.0,
        Color::from_hex(0x7c2f35),
    );
    round_rect(book, 5.0, paper);
    let fold = book.x + book.w * 0.5;
    for n in 0..8 {
        let wide = 5.0 * (n as f32 + 1.0);
        draw_rectangle(fold - wide * 0.5, book.y, wide, book.h, fade(BLACK, 0.022));
    }
    let first = app.album_page * PER_SIDE * 2;
    let mut shown = None;
    for (n, task) in tasks.iter().enumerate().skip(first).take(PER_SIDE * 2) {
        let place = n - first;
        let (side, place) = (place / PER_SIDE, place % PER_SIDE);
        let at = vec2(
            32.0 + side as f32 * (SIDE.x + 8.0) + 82.0 + (place % 4) as f32 * 146.0,
            TOP + 68.0 + (place / 4) as f32 * 164.0,
        );
        let area = Rect::new(at.x - 66.0, at.y - 52.0, 132.0, 146.0);
        let on = area.contains(app.ui.mouse);
        if on {
            round_rect(area, 10.0, fade(BASE, 0.07));
            shown = Some(*task);
        }
        sticker(app, task, n + 1, at);
    }
    foot(app, shown);
    if app.ui.button(
        Rect::new(32.0, 728.0, 180.0, 48.0),
        "Main menu",
        Look::Plain,
    ) || is_key_pressed(KeyCode::Escape)
    {
        app.career.news.clear();
        app.career.save();
        app.open(Screen::Menu);
    }
}

// The name under a sticker, on two lines if it has to be.
fn caption(name: &str, at: Vec2, color: Color) {
    let size = fit(name, 130.0, 18.0);
    if size > 13.5 {
        draw_centered(name, at.x, at.y + 66.0, size, color);
        return;
    }
    for (n, line) in wrapped(name, 130.0, 15.0).iter().enumerate() {
        draw_centered(line, at.x, at.y + 57.0 + n as f32 * 14.0, 15.0, color);
    }
}

fn sticker(app: &mut App, task: &Task, number: usize, at: Vec2) {
    let name = task.prize.name();
    let pencil = mix(PAPER, BASE, 0.50);
    if task.is_done(&app.career) {
        draw_prize(&mut app.ui, name, at, 40.0);
        caption(name, at, INK);
        if app.career.news.contains(&name) {
            let red = Color::from_hex(0x9c2f2a);
            round_rect(Rect::new(at.x + 14.0, at.y - 48.0, 46.0, 24.0), 4.0, red);
            draw_centered("New", at.x + 37.0, at.y - 30.0, SMALL, PAPER);
        }
        return;
    }
    // An empty place, with the number of what belongs there.
    for n in 0..26 {
        let turn = |k: f32| Vec2::from_angle((n as f32 + k) * std::f32::consts::TAU / 26.0) * 41.0;
        let (a, b) = (at + turn(0.0), at + turn(0.55));
        draw_line(a.x, a.y, b.x, b.y, 2.0, pencil);
    }
    let label = if task.secret {
        "?".to_owned()
    } else {
        number.to_string()
    };
    draw_centered(&label, at.x, at.y + 11.0, 32.0, fade(pencil, 0.75));
    if task.secret {
        draw_centered("A secret", at.x, at.y + 66.0, 18.0, pencil);
        return;
    }
    caption(name, at, pencil);
    let area = Rect::new(at.x - 42.0, at.y - 42.0, 84.0, 84.0);
    app.ui.explain(area, || match task.prize {
        Prize::Card(title) => upgrades::by_title(title)
            .map_or_else(|| tips::of_role(PlayerRole::Striker), tips::of_card),
        Prize::Class(role) => tips::of_role(role),
    });
    let done = task.progress(&app.career);
    let share = done as f32 / task.need as f32;
    let bar = Rect::new(at.x - 34.0, at.y + 76.0, 68.0, 6.0);
    round_rect(bar, 3.0, fade(BASE, 0.18));
    if share > 0.0 {
        round_rect(
            Rect::new(bar.x, bar.y, (bar.w * share).max(6.0), 6.0),
            3.0,
            INK,
        );
    }
}

// What the sticker under the mouse is, or takes.
fn foot(app: &mut App, task: Option<&Task>) {
    let area = Rect::new(32.0, 624.0, W - 64.0, 88.0);
    panel(area);
    let (x, y) = (area.x + 24.0, area.y);
    let Some(task) = task else {
        let line = "Point at a place to see what it takes. Classes and cards from here can turn up from then on.";
        draw_text(line, x, y + 51.0, BODY, SOFT);
        return;
    };
    let done = task.is_done(&app.career);
    if task.secret && !done {
        draw_text("Nobody knows what belongs here", x, y + 38.0, 24.0, TEXT);
        draw_text("It would have to be found out", x, y + 66.0, 18.0, SOFT);
        return;
    }
    let name = task.prize.name();
    let (color, what) = match task.prize {
        Prize::Class(role) => {
            draw_role_badge(role, vec2(x + 10.0, y + 32.0), 11.0);
            (role_color(role), "Class".to_owned())
        }
        Prize::Card(title) => {
            let quality = upgrades::by_title(title).map_or(1, |c| c.quality);
            disc(x + 10.0, y + 32.0, 8.0, quality_color(quality));
            (quality_color(quality), format!("Quality {quality}"))
        }
    };
    draw_text(name, x + 30.0, y + 40.0, 24.0, color);
    let after = x + 46.0 + text_width(name, 24.0);
    draw_text(&what, after, y + 39.0, 18.0, MUTED);
    draw_text(task.text, x, y + 68.0, 19.0, SOFT);
    let right = area.x + area.w - 24.0;
    if done {
        draw_right("Yours", right, y + 53.0, 24.0, GOOD);
    } else {
        let line = format!("{} of {}", task.progress(&app.career), task.need);
        draw_right(&line, right, y + 53.0, 24.0, TEXT);
    }
}
