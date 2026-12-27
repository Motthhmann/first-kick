//! The main menu with the trophy cabinet, and what is new in which version.
use crate::app::{App, Screen};
use crate::gadget_art::draw_trophy;
use crate::menu::{frame, reader};
use crate::render::draw_pitch_and_players;
use crate::seed::Seed;
use crate::stage::{disc, fit};
use crate::ui::draw_text;
use crate::ui::*;
use crate::worlds::LEAGUES;
use crate::*;

const SIDE: f32 = 460.0;
const LEFT: f32 = 48.0;
const WIDE: f32 = SIDE - LEFT * 2.0;
// Kept free above and below the match, for its score.
const BAND: f32 = 72.0;

pub(crate) const CHANGES: &str = include_str!("../../CHANGELOG.md");

pub(crate) fn main_menu(app: &mut App) {
    // The match beside the menu, small enough to see both goals.
    let (scale, _) = fit_pitch(screen_width(), screen_height());
    let zoom = vec2(2.0 * scale / screen_width(), 2.0 * scale / screen_height());
    let view = vec2(screen_width(), screen_height()) / scale;
    let (small, middle) = beside_the_panel(view);
    let shifted = Camera2D {
        target: vec2(W, H) * 0.5 - (middle - vec2(W, H) * 0.5) / small,
        zoom: zoom * small,
        ..Default::default()
    };
    let usual = Camera2D {
        target: vec2(W, H) * 0.5,
        zoom,
        ..Default::default()
    };
    set_camera(&shifted);
    draw_pitch_and_players(&app.demo);
    set_camera(&usual);
    draw_rectangle(-W * 2.0, -H, W * 2.0 + SIDE, H * 3.0, BASE);

    draw_text("First Kick", LEFT, 126.0, 80.0, TEXT);
    let cup = app.cup_in_progress();
    let line = match &app.career.season {
        Some(season) => season.standing(),
        None => "An academy, three leagues, and a road that is never the same".to_owned(),
    };
    let league = app.career.season.as_ref().map(|s| LEAGUES[s.league].name);
    let title = league.map_or("Leagues".to_owned(), |name| format!("Continue: {name}"));
    let area = Rect::new(LEFT, 160.0, WIDE, 108.0);
    let mut go = None;
    if big(&mut app.ui, area, &title, &line, true) {
        go = Some(Screen::Campaign);
    }
    let area = Rect::new(LEFT, 280.0, WIDE, 88.0);
    let (title, line) = if cup {
        ("Continue: Moth Cup", app.cup_standing())
    } else {
        let line = format!("{RUN_LENGTH} matches, no second chances");
        ("Moth Cup", line)
    };
    if big(&mut app.ui, area, title, &line, false) {
        go = Some(Screen::Match);
    }
    let mut fresh = false;
    let mut y = 380.0;
    if cup {
        fresh = app.ui.entry(Rect::new(LEFT, y, WIDE, 40.0), "New cup run");
        y += 44.0;
    }
    rule(LEFT, y + 6.0, WIDE);
    y += 16.0;
    let news = !app.career.news.is_empty();
    let over = app.career.academy.over;
    let mut entries = vec![
        ("Academy", Some(Screen::Academy), over),
        ("Album", Some(Screen::Album), news),
        ("Settings", Some(Screen::Settings), false),
        ("Help", Some(Screen::Help), false),
        ("What's new", Some(Screen::News), false),
        ("Credits", Some(Screen::Credits), false),
        ("Quit", None, false),
    ];
    if app.career.tester {
        entries.insert(6, ("Test tools", Some(Screen::Lab), false));
    }
    let half = WIDE * 0.5;
    for (n, (label, screen, dot)) in entries.into_iter().enumerate() {
        let x = LEFT + (n % 2) as f32 * half;
        let area = Rect::new(x, y + (n / 2) as f32 * 46.0, half - 4.0, 42.0);
        let pressed = app.ui.entry(area, label);
        if dot {
            // Something is waiting there.
            let on = area.contains(app.ui.mouse);
            let at = x + if on { 62.0 } else { 30.0 } + text_width(label, 24.0);
            disc(at, area.y + 18.0, 5.0, ACCENT);
        }
        match (pressed, screen) {
            (true, Some(screen)) => go = Some(screen),
            (true, None) => app.quit = true,
            _ => {}
        }
    }
    cabinet(app);
    let version = version::GAME_VERSION;
    draw_text(&format!("Version {version}"), LEFT, H - 22.0, SMALL, MUTED);
    scoreboard(&app.demo, middle, H * 0.5 * small);

    match go {
        _ if fresh => app.new_run(Seed::random()),
        Some(Screen::Match) => app.resume_cup(),
        Some(Screen::Lab) => debug::open(app),
        Some(Screen::Campaign) if app.career.season.is_some() => {
            app.resume_season();
        }
        Some(screen) => app.open(screen),
        None => {}
    }
}

/// How small the pitch has to be to fit next to the panel, and where its middle goes. The
/// view is what the window shows, in the units everything is drawn in.
fn beside_the_panel(view: Vec2) -> (f32, Vec2) {
    let right = W * 0.5 + view.x * 0.5;
    let room = vec2(right - SIDE - 16.0, view.y - 2.0 * BAND);
    let small = (room.x / W).min(room.y / H);
    (small, vec2((SIDE + right) * 0.5, H * 0.5))
}

/// A button with a line below its title. The one that carries the screen is yellow.
fn big(ui: &mut Ui, area: Rect, title: &str, line: &str, first: bool) -> bool {
    let hit = ui.hit(area);
    let on = hit.hover || hit.focus;
    let (fill, ink, small) = match (first, on) {
        (true, false) => (ACCENT, INK, fade(INK, 0.78)),
        (true, true) => (Color::from_hex(0xffe97c), INK, fade(INK, 0.78)),
        (false, true) => (HOVER, TEXT, SOFT),
        (false, false) => (RAISED, TEXT, SOFT),
    };
    round_rect(area, 12.0, fill);
    if !first {
        round_line(area, 12.0, 1.0, LINE);
    }
    focus_ring(area, 12.0, hit);
    let x = area.x + 20.0;
    let room = area.w - 40.0;
    let lines = wrapped(line, room, 18.0);
    let tall = 26.0 + lines.len().min(2) as f32 * 23.0;
    let mut y = area.y + (area.h - tall) * 0.5 + 21.0;
    draw_text(title, x, y, fit(title, room, 27.0), ink);
    y += 27.0;
    for line in lines.iter().take(2) {
        draw_text(line, x, y, 18.0, small);
        y += 23.0;
    }
    hit.clicked
}

// Everything there is to win, on a shelf. What is missing is a shadow.
fn cabinet(app: &mut App) {
    let shelf = H - 66.0;
    let step = WIDE / 4.0;
    round_rect(Rect::new(LEFT - 8.0, shelf, WIDE + 16.0, 7.0), 2.0, RAISED);
    for n in 0..4 {
        let league = (n as usize).checked_sub(1);
        let (won, name) = match league {
            None => (app.settings.cups as u32, "Moth Cup"),
            Some(l) => (
                app.career.count(&format!("league {}", l + 1)),
                LEAGUES[l].name,
            ),
        };
        let x = LEFT + step * (n as f32 + 0.5);
        let tint = if won > 0 {
            WHITE
        } else {
            Color::new(0.24, 0.27, 0.26, 0.75)
        };
        draw_trophy(league, vec2(x, shelf - 42.0), 88.0, tint);
        if won > 1 {
            draw_centered(&format!("x{won}"), x + 32.0, shelf - 6.0, 18.0, ACCENT);
        }
        let area = Rect::new(x - step * 0.5, shelf - 90.0, step, 90.0);
        app.ui.explain(area, || {
            let line = match won {
                0 => "Not won yet".to_owned(),
                1 => "Won once".to_owned(),
                n => format!("Won {n} times"),
            };
            let mut lines = vec![(line, SOFT)];
            if let Some(league) = league {
                let trophy = LEAGUES[league].trophy;
                lines.push((format!("Its winners get {trophy}"), MUTED));
            }
            tips::Tip::list(name, lines)
        });
    }
}

// Who is playing, above the pitch.
fn scoreboard(demo: &Game, middle: Vec2, half: f32) {
    let y = middle.y - half - 24.0;
    let score = format!("{} - {}", demo.score[0], demo.score[1]);
    let wide = text_width(&score, 34.0) + 36.0;
    let plate = Rect::new(middle.x - wide * 0.5, y - 32.0, wide, 44.0);
    round_rect(plate, 9.0, fade(BASE, 0.88));
    draw_centered(&score, middle.x, y, 34.0, TEXT);
    let names = [demo.team.as_str(), demo.opponent().name];
    for (n, name) in names.into_iter().enumerate() {
        let size = fit(name, 230.0, 24.0);
        let long = text_width(name, size) + 28.0;
        let x = if n == 0 {
            plate.x - 8.0 - long
        } else {
            plate.x + wide + 8.0
        };
        round_rect(Rect::new(x, y - 26.0, long, 36.0), 9.0, fade(BASE, 0.88));
        draw_text(name, x + 14.0, y - 1.0, size, SOFT);
    }
}

// ---- What's new

/// The parts of the changelog: a version each, with its text.
pub(crate) fn versions() -> Vec<(&'static str, &'static str)> {
    CHANGES
        .split("\n## ")
        .skip(1)
        .filter_map(|part| part.split_once('\n'))
        .map(|(version, text)| (version.trim(), text))
        .collect()
}

/// The list of versions on the left and the picked one on the right.
pub(crate) fn changes(app: &mut App, area: Rect) {
    let versions = versions();
    app.news_page = app.news_page.min(versions.len() - 1);
    let mut picked = None;
    for (n, (version, _)) in versions.iter().enumerate() {
        let area = Rect::new(area.x, area.y + n as f32 * 48.0, 150.0, 42.0);
        let hit = app.ui.press(area, Cue::Toggle);
        let on = n == app.news_page;
        if on || hit.hover {
            round_rect(area, 9.0, if on { TEXT } else { RAISED });
        }
        focus_ring(area, 9.0, hit);
        draw_text(
            version,
            area.x + 18.0,
            area.y + 28.0,
            21.0,
            if on { INK } else { SOFT },
        );
        if n == 0 {
            let right = area.x + area.w + 116.0;
            draw_right("You have this", right, area.y + 28.0, SMALL, MUTED);
        }
        if hit.clicked {
            picked = Some(n);
        }
    }
    if let Some(n) = picked {
        app.news_page = n;
        app.scroll = 0.0;
    }
    let page = Rect::new(area.x + 288.0, area.y, area.w - 288.0, area.h);
    reader(app, page, &told(versions[app.news_page].1, page.w - 64.0));
}

/// One line of a longer text, with how it is written.
pub(crate) struct Line {
    pub(crate) text: String,
    pub(crate) color: Color,
    pub(crate) size: f32,
    pub(crate) indent: f32,
    pub(crate) dot: bool,
}

// What the changelog says, without the marks it is written with.
fn told(text: &str, width: f32) -> Vec<Line> {
    let mut lines = Vec::new();
    let blank = || Line {
        text: String::new(),
        color: SOFT,
        size: 18.0,
        indent: 0.0,
        dot: false,
    };
    for raw in text.lines().skip_while(|l| l.trim().is_empty()) {
        let plain = raw.replace("**", "").replace('`', "");
        if raw.trim().is_empty() {
            continue;
        }
        if raw.starts_with("**") {
            lines.push(blank());
            lines.push(Line {
                text: plain,
                color: ACCENT,
                size: 21.0,
                ..blank()
            });
            continue;
        }
        let (body, dot) = match plain.strip_prefix("- ") {
            Some(rest) => (rest, true),
            None => (plain.as_str(), false),
        };
        let indent = if dot { 22.0 } else { 0.0 };
        for (n, part) in wrapped(body, width - indent, 19.0).into_iter().enumerate() {
            lines.push(Line {
                text: part,
                color: if dot { SOFT } else { TEXT },
                size: 19.0,
                indent,
                dot: dot && n == 0,
            });
        }
    }
    lines
}

pub(crate) fn news(app: &mut App) {
    let leave = frame(&mut app.ui, "What's new");
    changes(app, Rect::new(48.0, 124.0, W - 96.0, 588.0));
    if leave {
        app.open(app.back);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_match_beside_the_menu_shows_the_whole_pitch() {
        for view in [
            (1280.0, 800.0),
            (1422.0, 800.0),
            (1920.0, 800.0),
            (1280.0, 1024.0),
        ] {
            let (small, middle) = beside_the_panel(vec2(view.0, view.1));
            let half = vec2(W, H) * 0.5 * small;
            assert!(small > 0.55 && middle.x - half.x > SIDE);
            assert!(middle.x + half.x < (W + view.0) * 0.5);
            assert!(half.y + BAND <= view.1 * 0.5 + 0.1);
        }
    }

    #[test]
    fn the_changelog_begins_with_this_version_and_every_part_says_something() {
        let versions = versions();
        assert!(versions.len() >= 5);
        assert!(
            version::GAME_VERSION.starts_with(versions[0].0),
            "{}",
            versions[0].0
        );
        assert!(versions.iter().all(|(_, text)| text.contains("- ")));
    }
}
