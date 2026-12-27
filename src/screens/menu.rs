//! Settings, the match balls and the credits, and what their screens are made of.
use crate::app::{App, Screen};
use crate::home::Line;
use crate::settings::{GOALS, LENGTHS, SPEEDS, Settings, VOLUMES};
use crate::ui::draw_text;
use crate::ui::*;
use crate::*;

// Title, and the way back. Returns true when leaving.
pub(crate) fn frame(ui: &mut Ui, title: &str) -> bool {
    cover(BASE);
    draw_text(title, 48.0, 84.0, TITLE, TEXT);
    let back = ui.button(Rect::new(48.0, 728.0, 160.0, 48.0), "Back", Look::Plain);
    back || is_key_pressed(KeyCode::Escape)
}

fn names<const N: usize, T>(list: &[(&'static str, T); N]) -> [&'static str; N] {
    std::array::from_fn(|i| list[i].0)
}

type Setting<'a> = (&'a str, &'a str, &'a [&'a str], usize);

pub(crate) fn settings_screen(app: &mut App) {
    let leave = frame(&mut app.ui, "Settings");
    let pages = ["Match", "Controls", "Sound and screen", "Testing"];
    let tabs = Rect::new(W - 48.0 - 680.0, 52.0, 680.0, 44.0);
    if let Some(page) = app.ui.choice(tabs, &pages, app.settings_page) {
        app.settings_page = page;
        app.password = None;
        app.note.clear();
    }
    if app.settings_page == 3 {
        testing_page(app);
        draw_text(&app.note, 72.0, 376.0, BODY, BAD);
        if leave && app.screen == Screen::Settings {
            app.password = None;
            app.open(app.back);
        }
        return;
    }
    let before = app.settings;
    let ui = &mut app.ui;
    let s = &mut app.settings;
    let on_off = ["Off", "On"];
    let mut show = |rows: &mut [Setting]| {
        const ROW: f32 = 84.0;
        let area = Rect::new(48.0, 116.0, W - 96.0, rows.len() as f32 * ROW);
        panel(area);
        for (n, (label, detail, options, value)) in rows.iter_mut().enumerate() {
            let top = area.y + n as f32 * ROW;
            if n > 0 {
                rule(area.x + 24.0, top, area.w - 48.0);
            }
            draw_text(label, area.x + 24.0, top + 38.0, 23.0, TEXT);
            draw_text(detail, area.x + 24.0, top + 62.0, 18.0, MUTED);
            let width = 124.0 * options.len() as f32;
            let control = Rect::new(area.x + area.w - 24.0 - width, top + 20.0, width, 44.0);
            if let Some(picked) = ui.choice(control, options, *value) {
                *value = picked;
            }
        }
    };
    match app.settings_page {
        0 => {
            let (speeds, lengths, goals) = (names(&SPEEDS), names(&LENGTHS), names(&GOALS));
            let levels = names(&mind::DIFFICULTIES);
            let mut rows: [Setting; 6] = [
                (
                    "Difficulty",
                    "How well the other teams think",
                    &levels,
                    s.difficulty,
                ),
                ("Match speed", "How fast everything moves", &speeds, s.speed),
                ("Match length", "From the next match on", &lengths, s.length),
                (
                    "A match ends at",
                    "Or when the clock runs out",
                    &goals,
                    s.goals,
                ),
                (
                    "Player shouts",
                    "What players call out as they play",
                    &on_off,
                    s.shouts as usize,
                ),
                (
                    "Teammates use abilities",
                    "Whoever you are not playing presses F by themselves",
                    &on_off,
                    s.mates_use as usize,
                ),
            ];
            show(&mut rows);
            s.difficulty = rows[0].3;
            (s.speed, s.length, s.goals) = (rows[1].3, rows[2].3, rows[3].3);
            s.shouts = rows[4].3 == 1;
            s.mates_use = rows[5].3 == 1;
        }
        1 => {
            let mut rows: [Setting; 4] = [
                (
                    "Switch player",
                    "E takes you to the player closest to this",
                    &["Ball", "Mouse"],
                    s.switch_to_cursor as usize,
                ),
                (
                    "Slide tackle",
                    "Where a slide goes when you let go of the right button",
                    &["At the ball", "At the mouse"],
                    s.slide_to_cursor as usize,
                ),
                (
                    "Control hints",
                    "The line at the bottom of a match that says what the mouse does",
                    &on_off,
                    s.hints as usize,
                ),
                (
                    "Ability notes",
                    "Says so when an ability on F is ready again. The ring round the player always shows it",
                    &on_off,
                    s.power_notes as usize,
                ),
            ];
            show(&mut rows);
            s.power_notes = rows[3].3 == 1;
            s.switch_to_cursor = rows[0].3 == 1;
            s.slide_to_cursor = rows[1].3 == 1;
            s.hints = rows[2].3 == 1;
        }
        _ => {
            let volumes = names(&VOLUMES);
            let mut rows: [Setting; 3] = [
                (
                    "Sound effects",
                    "Kicks, whistles, the net and the menus",
                    &volumes,
                    s.effects,
                ),
                (
                    "Crowd",
                    "Gets louder as the ball nears a goal",
                    &volumes,
                    s.crowd,
                ),
                (
                    "Full screen",
                    "Or play in a window of any size",
                    &on_off,
                    s.fullscreen as usize,
                ),
            ];
            show(&mut rows);
            (s.effects, s.crowd) = (rows[0].3, rows[1].3);
            s.fullscreen = rows[2].3 == 1;
        }
    }
    let defaults = Rect::new(224.0, 728.0, 200.0, 48.0);
    if app.ui.button(defaults, "Reset to default", Look::Plain) {
        // Cups are won, not set, and the ball was picked somewhere else.
        app.settings = Settings {
            cups: app.settings.cups,
            ball: app.settings.ball,
            ..Settings::default()
        };
    }
    if app.settings != before {
        if app.settings.fullscreen != before.fullscreen {
            set_fullscreen(app.settings.fullscreen);
        }
        app.apply_settings();
    }
    if leave {
        app.open(app.back);
    }
}

/// Pick what you play with. The big one rolls about so you can see all of it.
pub(crate) fn ball_screen(app: &mut App) {
    let leave = frame(&mut app.ui, "Match ball");
    const ACROSS: usize = 5;
    let (wide, tall) = (148.0, 188.0);
    let mut shown = app.settings.ball;
    for (n, skin) in balls::SKINS.iter().enumerate() {
        let (column, row) = ((n % ACROSS) as f32, (n / ACROSS) as f32);
        let area = Rect::new(
            48.0 + column * (wide + 8.0),
            124.0 + row * (tall + 8.0),
            wide,
            tall,
        );
        let hit = app.ui.hit(area);
        let picked = app.settings.ball == n;
        round_rect(area, 12.0, if hit.hover { RAISED } else { PANEL });
        let (width, edge) = if picked { (2.0, ACCENT) } else { (1.0, LINE) };
        round_line(area, 12.0, width, edge);
        focus_ring(area, 12.0, hit);
        let middle = vec2(area.x + wide * 0.5, area.y + 82.0);
        balls::draw_still(n, middle, 48.0, 0.0);
        let color = if picked { TEXT } else { SOFT };
        draw_centered(skin.name, middle.x, area.y + tall - 20.0, 20.0, color);
        if hit.hover || hit.focus {
            shown = n;
        }
        if hit.clicked {
            app.settings.ball = n;
            app.apply_settings();
        }
    }
    let side = Rect::new(840.0, 124.0, 392.0, 580.0);
    panel(side);
    let time = get_time() as f32;
    let spin = Quat::from_rotation_y(time * 0.9) * Quat::from_rotation_x((time * 0.4).sin() * 0.7);
    let middle = vec2(side.x + side.w * 0.5, side.y + 220.0);
    let shade = Color::from_rgba(0, 0, 0, 70);
    draw_ellipse(middle.x, middle.y + 154.0, 104.0, 15.0, 0.0, shade);
    balls::draw_rolling(shown, middle, 132.0, spin, true);
    let skin = &balls::SKINS[shown];
    draw_text(skin.name, side.x + 48.0, side.y + 440.0, 32.0, TEXT);
    paragraph(
        skin.detail,
        side.x + 48.0,
        side.y + 480.0,
        side.w - 96.0,
        BODY,
        SOFT,
    );
    let note = if shown == app.settings.ball {
        "You are playing with this one"
    } else {
        "Click to play with it"
    };
    draw_text(note, side.x + 48.0, side.y + 548.0, SMALL, MUTED);
    if leave {
        app.open(app.back);
    }
}

pub(crate) fn credits(app: &mut App) {
    let leave = frame(&mut app.ui, "Credits");
    let mut y = 148.0;
    for (what, who) in [
        ("Game", "First Kick, a five-a-side roguelite"),
        ("Made by", "motthhmann on GitHub"),
        (
            "Contributor",
            "Claude, by Anthropic. This game was made with its support",
        ),
        ("Tester", "xxhystericalxx"),
        ("Engine", "Macroquad, by not-fl3 and contributors"),
        ("Typeface", "Barlow, by Jeremy Tribby"),
        ("Looks and trophies", "Modelled in Sculta, or drawn in code"),
        ("Sounds", "Freesound contributors and Kenney"),
    ] {
        draw_text(what, 48.0, y, SMALL, MUTED);
        y = paragraph(who, 48.0, y + 25.0, 380.0, 21.0, TEXT) + 16.0;
    }
    let texts = [
        ("First Kick", include_str!("../../LICENSE")),
        ("Sounds", include_str!("../../assets/licences/SOUNDS.txt")),
        ("Typeface", include_str!("../../assets/licences/OFL.txt")),
        (
            "Libraries",
            include_str!("../../assets/licences/LIBRARIES.txt"),
        ),
    ];
    draw_text("Licences", 480.0, 84.0, LARGE, TEXT);
    let tabs = Rect::new(W - 48.0 - 520.0, 52.0, 520.0, 44.0);
    let titles = names(&texts);
    if let Some(picked) = app.ui.choice(tabs, &titles, app.licence) {
        app.licence = picked;
        app.scroll = 0.0;
    }
    let area = Rect::new(480.0, 112.0, W - 528.0, 592.0);
    panel(area);
    let row = 24.0;
    let mut lines = Vec::new();
    // The licence text comes in short lines, which are joined to fill the panel.
    let text = texts[app.licence].1.replace('\r', "");
    let text = if app.licence == 0 {
        let paragraphs = text.split("\n\n").map(|p| p.replace('\n', " "));
        paragraphs.collect::<Vec<_>>().join("\n\n")
    } else {
        text
    };
    for line in text.lines() {
        let mut parts = wrapped(line, area.w - 64.0, 18.0);
        if parts.is_empty() {
            parts.push(String::new());
        }
        lines.append(&mut parts);
    }
    let visible = ((area.h - 32.0) / row) as usize;
    let furthest = lines.len().saturating_sub(visible) as f32;
    app.scroll = (app.scroll - app.ui.wheel * 3.0).clamp(0.0, furthest);
    let first = app.scroll as usize;
    for (n, line) in lines.iter().skip(first).take(visible).enumerate() {
        draw_text(
            line,
            area.x + 24.0,
            area.y + 36.0 + n as f32 * row,
            18.0,
            SOFT,
        );
    }
    if furthest > 0.0 {
        let track = area.h - 32.0;
        let size = (track * visible as f32 / lines.len() as f32).max(32.0);
        let top = area.y + 16.0 + (track - size) * app.scroll / furthest;
        let bar = Rect::new(area.x + area.w - 16.0, top, 6.0, size);
        round_rect(bar, 3.0, HOVER);
        draw_right("Scroll for more", W - 48.0, 736.0, SMALL, MUTED);
    }
    if leave {
        app.open(app.back);
    }
}

/// A long text in a panel that scrolls.
pub(crate) fn reader(app: &mut App, area: Rect, lines: &[Line]) {
    const ROW: f32 = 26.0;
    panel(area);
    let visible = ((area.h - 32.0) / ROW) as usize;
    let furthest = lines.len().saturating_sub(visible) as f32;
    app.scroll = (app.scroll - app.ui.wheel * 3.0).clamp(0.0, furthest);
    let first = app.scroll as usize;
    for (n, line) in lines.iter().skip(first).take(visible).enumerate() {
        let (x, y) = (area.x + 28.0, area.y + 38.0 + n as f32 * ROW);
        if line.dot {
            draw_circle(x + 5.0, y - 6.0, 3.5, MUTED);
        }
        draw_text(&line.text, x + line.indent, y, line.size, line.color);
    }
    if furthest > 0.0 {
        let track = area.h - 32.0;
        let size = (track * visible as f32 / lines.len() as f32).max(32.0);
        let top = area.y + 16.0 + (track - size) * app.scroll / furthest;
        let bar = Rect::new(area.x + area.w - 16.0, top, 6.0, size);
        round_rect(bar, 3.0, HOVER);
        draw_right(
            "Scroll for more",
            area.x + area.w,
            area.y + area.h + 26.0,
            SMALL,
            MUTED,
        );
    }
}

/// Whether this is the word that opens the test tools. The source is public, so the word
/// itself is not in it.
pub(crate) fn is_the_word(word: &str) -> bool {
    let mut sum: u64 = 0xcbf2_9ce4_8422_2325;
    for _ in 0..20_000 {
        for byte in word.trim().to_lowercase().bytes() {
            sum = (sum ^ byte as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        sum ^= sum >> 29;
    }
    sum == 0xd710_d45a_7292_5180
}

// For people who make or test the game. A password keeps everybody else from spoiling it.
fn testing_page(app: &mut App) {
    let area = Rect::new(48.0, 124.0, W - 96.0, 216.0);
    panel(area);
    let (x, right) = (area.x + 24.0, area.x + area.w - 24.0);
    draw_text("Test tools", x, area.y + 40.0, 23.0, TEXT);
    let line = "Hand out cards, change how teams think, jump to any match or scene. They spoil the game, so they have a password.";
    draw_text(line, x, area.y + 68.0, 18.0, MUTED);
    rule(x, area.y + 92.0, area.w - 48.0);
    if app.career.tester {
        draw_text(
            "They are open. You find them in the main menu too, and F10 opens them anywhere.",
            x,
            area.y + 150.0,
            BODY,
            GOOD,
        );
        let open = Rect::new(right - 424.0, area.y + 122.0, 206.0, 48.0);
        let shut = Rect::new(right - 206.0, area.y + 122.0, 206.0, 48.0);
        if app.ui.button(open, "Open them", Look::Primary) {
            debug::open(app);
        } else if app.ui.button(shut, "Put them away", Look::Plain) {
            app.career.tester = false;
            debug::take_up(app, false);
            app.lab = Default::default();
            app.career.save();
        }
        return;
    }
    draw_text("Password", x, area.y + 150.0, BODY, TEXT);
    let box_ = Rect::new(right - 424.0, area.y + 122.0, 424.0, 48.0);
    let fits = |text: &str, letter: char| {
        (text.len() < 24 && letter.is_ascii_alphanumeric()).then_some(letter)
    };
    let shown = "Press to type";
    let typed = team_sheet::field(
        &mut app.ui,
        box_,
        &mut app.password,
        shown,
        "Type it here",
        fits,
    );
    let Some(word) = typed.filter(|w| !w.is_empty()) else {
        return;
    };
    if is_the_word(&word) {
        app.career.tester = true;
        app.career.save();
        app.ui.cues.push(Cue::Evolve);
        app.note.clear();
    } else {
        app.ui.cues.push(Cue::Deny);
        app.note = "That is not it".to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_every_word_opens_the_test_tools() {
        for word in ["", "password", "first kick", "moth"] {
            assert!(!is_the_word(word));
        }
    }
}
