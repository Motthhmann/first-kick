//! The main menu, settings, help, credits and the pause menu.
use crate::app::{App, Screen};
use crate::record::rating_of;
use crate::render::{draw_pitch_and_players, draw_portrait, quality_color, role_color};
use crate::results::{MAIN_COLUMNS, Row, draw_table};
use crate::settings::{GOALS, LENGTHS, SPEEDS, Settings};
use crate::squad::{ARCHETYPES, archetype};
use crate::ui::draw_text;
use crate::ui::*;
use crate::*;

const SIDE: f32 = 432.0;

pub(crate) fn main_menu(app: &mut App) {
    // The match behind the menu, moved over so its middle clears the panel.
    let (scale, _) = fit_pitch(screen_width(), screen_height());
    let zoom = vec2(2.0 * scale / screen_width(), 2.0 * scale / screen_height());
    // It is wider than the room beside the panel, so the view drifts with the ball.
    let slide = (app.demo_view - 0.5) * SIDE;
    let shifted = Camera2D {
        target: vec2(W * 0.5 - SIDE * 0.5 + slide, H * 0.5),
        zoom,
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

    let running = app.game.in_progress();
    draw_text("First Kick", 48.0, 176.0, 76.0, TEXT);
    let line = "Five a side, six matches. Lose one and the run is over.";
    paragraph(line, 48.0, 220.0, 330.0, 22.0, SOFT);
    let ui = &mut app.ui;
    let play = if running { "Continue run" } else { "Play" };
    let width = SIDE - 96.0;
    let mut go = None;
    if ui.button(Rect::new(48.0, 304.0, width, 56.0), play, Look::Primary) {
        go = Some(Screen::Match);
    }
    let mut y = 376.0;
    let mut entry = |ui: &mut Ui, label: &str| {
        let area = Rect::new(48.0, y, width, 44.0);
        y += 48.0;
        ui.entry(area, label)
    };
    let fresh = running && entry(ui, "New run");
    for (label, screen) in [
        ("Settings", Screen::Settings),
        ("Help", Screen::Help),
        ("Credits", Screen::Credits),
    ] {
        if entry(ui, label) {
            go = Some(screen);
        }
    }
    let quit = entry(ui, "Quit");
    let version = version::GAME_VERSION;
    draw_text(&format!("Version {version}"), 48.0, H - 40.0, SMALL, MUTED);

    let demo = &app.demo;
    let caption = format!(
        "Computer match against {}, {} - {}",
        demo.opponent().name,
        demo.score[0],
        demo.score[1]
    );
    let plate = Rect::new(
        SIDE + 24.0,
        H - 64.0,
        text_width(&caption, 18.0) + 32.0,
        36.0,
    );
    round_rect(plate, 9.0, fade(BASE, 0.88));
    draw_text(&caption, plate.x + 16.0, plate.y + 24.0, 18.0, SOFT);

    if quit {
        app.quit = true;
    } else if fresh || (go == Some(Screen::Match) && app.game.phase == Phase::Summary) {
        app.new_run();
    } else if let Some(screen) = go {
        app.open(screen);
    }
}

/// Over the match: carry on, look something up, or leave.
pub(crate) fn pause(app: &mut App) {
    cover(fade(BASE, 0.90));
    let App { ui, game, .. } = app;
    draw_text("Paused", 48.0, 120.0, 56.0, TEXT);
    let line = format!("Match {} of {RUN_LENGTH}", game.stage);
    draw_text(&line, 48.0, 156.0, BODY, SOFT);
    if ui.button(Rect::new(48.0, 200.0, 272.0, 52.0), "Resume", Look::Primary) {
        game.paused = false;
        game.mouse_busy = true;
    }
    let mut y = 268.0;
    let mut entry = |ui: &mut Ui, label: &str| {
        let area = Rect::new(48.0, y, 272.0, 44.0);
        y += 48.0;
        ui.entry(area, label)
    };
    let settings = entry(ui, "Settings");
    let help = entry(ui, "Help");
    let menu = entry(ui, "Main menu");
    let stop = entry(ui, "End this run");
    paragraph(
        "The main menu keeps your run. Ending it shows what everyone did so far.",
        64.0,
        500.0,
        250.0,
        SMALL,
        MUTED,
    );
    let rows: Vec<Row> = (0..5)
        .map(|i| Row {
            player: &game.players[i],
            record: &game.players[i].record,
            rating: rating_of(game, i),
        })
        .collect();
    let score = format!("{} - {}", game.score[0], game.score[1]);
    draw_text("This match", 368.0, 120.0, LARGE, TEXT);
    let line = format!("{score} against {}", game.opponent().name);
    draw_right(&line, W - 32.0, 120.0, LARGE, SOFT);
    draw_table(
        Rect::new(368.0, 144.0, W - 400.0, 432.0),
        &rows,
        MAIN_COLUMNS,
    );
    if settings {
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

// Title, and the way back. Returns true when leaving.
fn frame(ui: &mut Ui, title: &str) -> bool {
    cover(BASE);
    draw_text(title, 48.0, 84.0, TITLE, TEXT);
    let back = ui.button(Rect::new(48.0, 728.0, 160.0, 48.0), "Back", Look::Plain);
    back || is_key_pressed(KeyCode::Escape)
}

fn names<const N: usize, T>(list: &[(&'static str, T); N]) -> [&'static str; N] {
    std::array::from_fn(|i| list[i].0)
}

pub(crate) fn settings_screen(app: &mut App) {
    let leave = frame(&mut app.ui, "Settings");
    let before = app.settings;
    let ui = &mut app.ui;
    let s = &mut app.settings;
    let on_off = ["Off", "On"];
    let mut y = 124.0;
    let mut group = |title: &str, rows: &mut [(&str, &str, &[&str], usize)], ui: &mut Ui| {
        draw_text(title, 48.0, y + 20.0, LARGE, TEXT);
        y += 40.0;
        let area = Rect::new(48.0, y, 880.0, rows.len() as f32 * 64.0);
        panel(area);
        for (n, (label, detail, options, value)) in rows.iter_mut().enumerate() {
            let top = y + n as f32 * 64.0;
            if n > 0 {
                rule(area.x + 20.0, top, area.w - 40.0);
            }
            draw_text(label, area.x + 20.0, top + 28.0, 21.0, TEXT);
            draw_text(detail, area.x + 20.0, top + 50.0, SMALL, MUTED);
            let width = 120.0 * options.len() as f32;
            let control = Rect::new(area.x + area.w - 20.0 - width, top + 12.0, width, 40.0);
            if let Some(picked) = ui.choice(control, options, *value) {
                *value = picked;
            }
        }
        y += area.h + 28.0;
    };
    let (speeds, lengths, goals) = (names(&SPEEDS), names(&LENGTHS), names(&GOALS));
    let mut rows: [(&str, &str, &[&str], usize); 3] = [
        ("Match speed", "How fast everything moves", &speeds, s.speed),
        ("Match length", "From the next match on", &lengths, s.length),
        (
            "A match ends at",
            "Or when the clock runs out",
            &goals,
            s.goals,
        ),
    ];
    group("Match", &mut rows, ui);
    (s.speed, s.length, s.goals) = (rows[0].3, rows[1].3, rows[2].3);
    let targets = ["Ball", "Cursor"];
    let mut rows: [(&str, &str, &[&str], usize); 4] = [
        (
            "Switch player",
            "E picks whoever is nearest to this",
            &targets,
            s.switch_to_cursor as usize,
        ),
        (
            "Control hints",
            "The line at the bottom of a match",
            &on_off,
            s.hints as usize,
        ),
        (
            "Player shouts",
            "What players call out as they play",
            &on_off,
            s.shouts as usize,
        ),
        (
            "Full screen",
            "Or play in a window of any size",
            &on_off,
            s.fullscreen as usize,
        ),
    ];
    group("Screen and controls", &mut rows, ui);
    s.switch_to_cursor = rows[0].3 == 1;
    s.hints = rows[1].3 == 1;
    s.shouts = rows[2].3 == 1;
    s.fullscreen = rows[3].3 == 1;
    let defaults = Rect::new(224.0, 728.0, 200.0, 48.0);
    if app.ui.button(defaults, "Reset to default", Look::Plain) {
        app.settings = Settings::default();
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

pub(crate) fn help(app: &mut App) {
    let leave = frame(&mut app.ui, "Help");
    let pages = ["Controls", "Playing", "Players and cards"];
    let tabs = Rect::new(W - 48.0 - 540.0, 52.0, 540.0, 44.0);
    if let Some(page) = app.ui.choice(tabs, &pages, app.help_page) {
        app.help_page = page;
    }
    match app.help_page {
        0 => controls_page(),
        1 => playing_page(&app.game),
        _ => players_page(),
    }
    if leave {
        app.open(app.back);
    }
}

// A heading with rows of keys and what they do.
fn key_group(title: &str, x: f32, y: f32, rows: &[(&[&str], &str)]) {
    const WIDTH: f32 = 584.0;
    let area = Rect::new(x, y, WIDTH, 60.0 + rows.len() as f32 * 40.0);
    panel(area);
    draw_text(title, x + 20.0, y + 36.0, 22.0, TEXT);
    for (n, (keys, action)) in rows.iter().enumerate() {
        let top = y + 52.0 + n as f32 * 40.0;
        let mut at = x + 20.0;
        for key in *keys {
            at += keycap(key, at, top) + 6.0;
        }
        draw_text(action, x + 208.0, top + 21.0, 19.0, SOFT);
    }
}

fn controls_page() {
    key_group(
        "You have the ball",
        48.0,
        124.0,
        &[
            (&["Left click"], "Hold to aim, let go to kick"),
            (&["at goal"], "Shoots, harder the longer you hold"),
            (&["elsewhere"], "Passes to that spot or teammate"),
            (&["Space"], "Hold while aiming for a high pass"),
            (&["Right click"], "Skill move toward the cursor"),
            (&["Shift", "Right click"], "Knock it ahead and race for it"),
        ],
    );
    key_group(
        "A teammate has the ball",
        48.0,
        444.0,
        &[
            (&["Left click"], "Run to a spot and ask for the ball there"),
            (&["E"], "Take over the player with the ball"),
            (&["Right click"], "Just run there"),
        ],
    );
    key_group(
        "They have the ball",
        648.0,
        124.0,
        &[
            (&["Right click"], "Hold, then let go to slide"),
            (&["E"], "Switch player"),
            (&["V"], "Nearest to the ball or to the cursor"),
        ],
    );
    key_group(
        "Any time",
        648.0,
        324.0,
        &[
            (&["W", "A", "S", "D"], "Move"),
            (&["Shift"], "Sprint, while the green bar lasts"),
            (&["Z", "X"], "Change formation"),
            (&["P", "Esc"], "Pause"),
            (&["F3"], "Team statistics"),
        ],
    );
    let line = "You only control the player with the yellow ring. Hover over anyone to see their abilities.";
    paragraph(line, 668.0, 624.0, 540.0, 19.0, SOFT);
}

fn playing_page(game: &Game) {
    // The pressure bar as it looks in a match, with its parts named.
    let area = Rect::new(48.0, 124.0, 584.0, 300.0);
    panel(area);
    draw_text("The pressure bar", 68.0, 160.0, 22.0, TEXT);
    let text = "Defenders close to the ball fill this bar. When it is full the nearest one takes the ball.";
    paragraph(text, 68.0, 190.0, 544.0, 19.0, SOFT);
    draw_portrait(&game.players[0], vec2(116.0, 316.0), 26.0);
    let bar = Rect::new(176.0, 304.0, 400.0, 22.0);
    round_rect(bar, 4.0, RAISED);
    draw_rectangle(
        bar.x + bar.w * 0.72,
        bar.y,
        bar.w * 0.28,
        bar.h,
        fade(BAD, 0.45),
    );
    draw_rectangle(bar.x, bar.y, bar.w * 0.5, bar.h, Color::from_hex(0xface5c));
    let mark = bar.x + bar.w * 0.72;
    draw_line(mark, bar.y - 8.0, mark, bar.y + bar.h + 8.0, 3.0, TEXT);
    draw_centered("Pressure so far", bar.x + bar.w * 0.25, 290.0, SMALL, SOFT);
    draw_centered("Tackle zone", bar.x + bar.w * 0.86, 290.0, SMALL, SOFT);
    let text = "A slide pushes the bar up. It wins the ball if that reaches the tackle zone.";
    paragraph(text, 176.0, 356.0, 420.0, 19.0, SOFT);

    let block = |x: f32, y: f32, h: f32, title: &str, lines: &[&str]| {
        panel(Rect::new(x, y, 584.0, h));
        draw_text(title, x + 20.0, y + 36.0, 22.0, TEXT);
        let mut at = y + 68.0;
        for line in lines {
            draw_circle(x + 26.0, at - 6.0, 3.0, MUTED);
            at = paragraph(line, x + 42.0, at, 520.0, 19.0, SOFT) + 6.0;
        }
    };
    block(
        48.0,
        440.0,
        264.0,
        "With the ball",
        &[
            "Passes and shots home in a little, more so for better passers and shooters.",
            "Pass before the bar fills up, or beat the defender with a skill move.",
            "High passes fly over everyone and go to whoever is closest when they land.",
            "While a keeper holds the ball, opponents have to back off.",
        ],
    );
    block(
        648.0,
        124.0,
        264.0,
        "A run",
        &[
            "Six matches against six teams. The first defeat ends the run.",
            "Your goals earn an upgrade card. So does winning, with better odds.",
            "Upgrades stay with the player who gets them. Conceding earns nothing.",
            "Teams get stronger and bring more abilities as the run goes on.",
        ],
    );
    block(
        648.0,
        404.0,
        300.0,
        "Match ratings",
        &[
            "Everyone starts on 6.0. Goals, assists, passes that lead to shots, tackles and interceptions push it up.",
            "Misplaced passes, wasted shots and losing the ball bring it down.",
            "Keepers earn theirs with saves and clean sheets, and pay for goals let in.",
            "Seven is good, nine is outstanding.",
        ],
    );
}

fn players_page() {
    let area = Rect::new(48.0, 124.0, 1184.0, 316.0);
    panel(area);
    draw_text("Archetypes", 68.0, 160.0, 22.0, TEXT);
    let line =
        "Any archetype can play anywhere. It sets their stats and which cards they are dealt most.";
    draw_text(line, 200.0, 160.0, 19.0, SOFT);
    for (n, kind) in ARCHETYPES.iter().enumerate() {
        let y = 180.0 + n as f32 * 62.0;
        rule(68.0, y, 1144.0);
        let mut face = Player::new(
            kind.name,
            [9, 10, 7, 4][n],
            Side::Home,
            kind.role,
            Stats::field(),
        );
        face.kit = 0;
        draw_portrait(&face, vec2(92.0, y + 31.0), 18.0);
        draw_text(kind.name, 128.0, y + 38.0, 22.0, role_color(kind.role));
        draw_text(kind.detail, 280.0, y + 38.0, 19.0, SOFT);
        let cards: Vec<&str> = archetype(kind.role)
            .favours
            .iter()
            .map(|s| s.name())
            .collect();
        draw_right(&cards.join(", "), 1212.0, y + 38.0, 19.0, TEXT);
    }
    let area = Rect::new(48.0, 456.0, 1184.0, 248.0);
    panel(area);
    draw_text("Upgrade cards", 68.0, 492.0, 22.0, TEXT);
    let line = "About two in three cards suit the player's archetype. The rest can be anything.";
    draw_text(line, 228.0, 492.0, 19.0, SOFT);
    let rows = [
        (1, "A stat goes up"),
        (2, "A trade between stats, or a small ability"),
        (
            3,
            "An ability that changes how they play, usually at a price",
        ),
        (
            4,
            "What a quality 3 ability grows into once its task is done",
        ),
    ];
    for (n, (quality, text)) in rows.into_iter().enumerate() {
        let y = 512.0 + n as f32 * 46.0;
        rule(68.0, y, 1144.0);
        let color = quality_color(quality);
        for pip in 0..quality {
            draw_circle(76.0 + pip as f32 * 20.0, y + 24.0, 6.0, color);
        }
        draw_text(&format!("Quality {quality}"), 176.0, y + 30.0, BODY, color);
        draw_text(text, 296.0, y + 30.0, 19.0, SOFT);
    }
}

pub(crate) fn credits(app: &mut App) {
    let leave = frame(&mut app.ui, "Credits");
    let mut y = 148.0;
    for (what, who) in [
        ("Game", "First Kick, a five-a-side roguelite"),
        ("Made by", "motthhmann on GitHub"),
        ("Engine", "Macroquad, by not-fl3 and contributors"),
        ("Typeface", "Barlow, by Jeremy Tribby"),
        ("Team looks", "Modelled in Sculta"),
    ] {
        draw_text(what, 48.0, y, SMALL, MUTED);
        y = paragraph(who, 48.0, y + 26.0, 380.0, 21.0, TEXT) + 22.0;
    }
    let texts = [
        ("Typeface", include_str!("../../assets/licences/OFL.txt")),
        (
            "Libraries",
            include_str!("../../assets/licences/LIBRARIES.txt"),
        ),
    ];
    draw_text("Licences", 480.0, 84.0, LARGE, TEXT);
    let tabs = Rect::new(W - 48.0 - 280.0, 52.0, 280.0, 44.0);
    if let Some(picked) = app.ui.choice(tabs, &[texts[0].0, texts[1].0], app.licence) {
        app.licence = picked;
        app.scroll = 0.0;
    }
    let area = Rect::new(480.0, 112.0, W - 528.0, 592.0);
    panel(area);
    let row = 24.0;
    let mut lines = Vec::new();
    for line in texts[app.licence].1.lines() {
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
