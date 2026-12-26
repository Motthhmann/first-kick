//! The main menu, settings, help, credits and the pause menu.
use crate::app::{App, Screen};
use crate::gadget_art::draw_cup;
use crate::record::rating_of;
use crate::render::{
    draw_pitch_and_players, draw_portrait, draw_role_badge, quality_color, role_color,
    upgrade_color,
};
use crate::results::{MAIN_COLUMNS, Row, draw_table};
use crate::seed::Seed;
use crate::settings::{GOALS, LENGTHS, SPEEDS, Settings, VOLUMES};
use crate::squad::{ARCHETYPES, BASE_TOTAL, KEEPER_TOTAL, KEEPERS};
use crate::ui::draw_text;
use crate::ui::*;
use crate::upgrades::CARDS;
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
    let line =
        format!("Win {RUN_LENGTH} matches in a row to lift the Moth Cup. Lose one and it is over.");
    paragraph(&line, 48.0, 214.0, 336.0, 22.0, SOFT);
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
    // What all of it is for.
    let cups = app.settings.cups;
    let shine = Color::new(1.0, 1.0, 1.0, if cups > 0 { 1.0 } else { 0.8 });
    draw_cup(vec2(98.0, 678.0), 104.0, shine);
    draw_text("The Moth Cup", 164.0, 672.0, 24.0, ACCENT);
    let line = match cups {
        0 => "Not yours yet".to_owned(),
        1 => "Won once".to_owned(),
        n => format!("Won {n} times"),
    };
    draw_text(&line, 164.0, 700.0, BODY, SOFT);
    let version = version::GAME_VERSION;
    draw_text(&format!("Version {version}"), 48.0, H - 40.0, SMALL, MUTED);

    let demo = &app.demo;
    let caption = format!(
        "Computer match: {} {} - {} {}",
        demo.team,
        demo.score[0],
        demo.score[1],
        demo.opponent().name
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
        app.new_run(Seed::random());
    } else if let Some(screen) = go {
        app.open(screen);
    }
}

/// Over the match: carry on, look something up, or leave.
pub(crate) fn pause(app: &mut App) {
    cover(fade(BASE, 0.90));
    let App { ui, game, .. } = app;
    draw_text("Paused", 48.0, 120.0, 56.0, TEXT);
    let seed = game.seed.text();
    let line = format!("{}, seed {seed}", game.round());
    draw_text(&line, 48.0, 156.0, 18.0, SOFT);
    if ui.button(Rect::new(48.0, 200.0, 272.0, 52.0), "Resume", Look::Primary) {
        game.resume();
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
    let line = format!("{} {score} {}", game.team, game.opponent().name);
    draw_right(&line, W - 32.0, 120.0, LARGE, SOFT);
    let table = Rect::new(368.0, 144.0, W - 400.0, 432.0);
    draw_table(ui, table, &rows, MAIN_COLUMNS);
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

type Setting<'a> = (&'a str, &'a str, &'a [&'a str], usize);

pub(crate) fn settings_screen(app: &mut App) {
    let leave = frame(&mut app.ui, "Settings");
    let pages = ["Match", "Controls", "Sound and screen"];
    let tabs = Rect::new(W - 48.0 - 540.0, 52.0, 540.0, 44.0);
    if let Some(page) = app.ui.choice(tabs, &pages, app.settings_page) {
        app.settings_page = page;
    }
    let before = app.settings;
    let ui = &mut app.ui;
    let s = &mut app.settings;
    let on_off = ["Off", "On"];
    let mut show = |rows: &mut [Setting]| {
        const ROW: f32 = 84.0;
        let area = Rect::new(48.0, 124.0, W - 96.0, rows.len() as f32 * ROW);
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
            let mut rows: [Setting; 4] = [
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
            ];
            show(&mut rows);
            (s.speed, s.length, s.goals) = (rows[0].3, rows[1].3, rows[2].3);
            s.shouts = rows[3].3 == 1;
        }
        1 => {
            let mut rows: [Setting; 3] = [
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
            ];
            show(&mut rows);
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

pub(crate) fn help(app: &mut App) {
    let leave = frame(&mut app.ui, "Help");
    let pages = ["Controls", "Playing", "Players", "Cards"];
    let tabs = Rect::new(W - 48.0 - 540.0, 52.0, 540.0, 44.0);
    if let Some(page) = app.ui.choice(tabs, &pages, app.help_page) {
        app.help_page = page;
    }
    match app.help_page {
        0 => controls_page(),
        1 => playing_page(&app.game),
        2 => players_page(&mut app.ui),
        _ => cards_page(&mut app.ui),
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
            (&["Space"], "Hold while aiming to kick it high"),
            (&["Q"], "Sends a teammate running to the mouse"),
            (&["Right click"], "Skill move toward the cursor"),
            (&["Shift", "Right click"], "Knock it ahead and race for it"),
        ],
    );
    key_group(
        "A teammate has the ball",
        48.0,
        484.0,
        &[
            (&["Left click"], "Run to a spot and ask for the ball there"),
            (&["Q"], "Sends somebody else to the mouse"),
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
            (&["E"], "Switch to the closest player to the ball"),
            (&["V"], "Switch by closest to ball or mouse"),
        ],
    );
    key_group(
        "Any time",
        648.0,
        324.0,
        &[
            (&["Left click"], "Hold under a high ball to head it"),
            (&["W", "A", "S", "D"], "Move"),
            (&["Shift"], "Sprint, while the ring round you lasts"),
            (&["Z", "X"], "Change formation"),
            (&["P", "Esc"], "Pause"),
            (&["F3"], "Team statistics"),
        ],
    );
    let line = "You only control the player with the yellow ring. Hover over anyone to see their abilities.";
    paragraph(line, 668.0, 660.0, 540.0, 19.0, SOFT);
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
            "The ball leaves somewhere in the cone round your aim. More Shot or Pass makes it narrower, and pressure makes it wider.",
            "High shots go over defenders, and sometimes over the bar.",
            "A high ball can be headed once its trail turns yellow.",
            "You can pass back to your keeper. They clear it by themselves, but they can be tackled.",
        ],
    );
    block(
        648.0,
        124.0,
        284.0,
        "A run",
        &[
            "Eight matches against eight of sixteen teams. Win them all, the final last, and the Moth Cup is yours. One defeat ends the run.",
            "Your goals earn an upgrade card. So does winning, with better odds.",
            "The seed decides opponents, names and cards. Type one on the team sheet to play the same run again.",
        ],
    );
    block(
        648.0,
        424.0,
        280.0,
        "Match ratings",
        &[
            "Everyone starts on 6.0. Goals, assists, passes that lead to shots, tackles and interceptions push it up.",
            "Misplaced passes, wasted shots and losing the ball bring it down.",
            "Keepers earn theirs with saves and clean sheets, and pay for goals let in.",
            "Seven is good, nine is outstanding.",
        ],
    );
}

fn players_page(ui: &mut Ui) {
    let area = Rect::new(48.0, 124.0, 1184.0, 480.0);
    panel(area);
    draw_text("Archetypes", 68.0, 160.0, 22.0, TEXT);
    let line = format!(
        "All start with {BASE_TOTAL:.0} points of stats and can play anywhere. The last four go in goal and get {KEEPER_TOTAL:.0}."
    );
    draw_text(&line, 200.0, 160.0, 19.0, SOFT);
    for (n, kind) in ARCHETYPES.iter().chain(&KEEPERS).enumerate() {
        // Ten in two columns, and the keepers below them.
        let (column, row) = if n < 10 {
            (n / 5, n % 5)
        } else {
            ((n - 10) / 2, 5 + n % 2)
        };
        let x = 68.0 + column as f32 * 584.0;
        let y = 178.0 + row as f32 * 60.0;
        rule(x, y, 560.0);
        draw_role_badge(kind.role, vec2(x + 18.0, y + 31.0), 14.0);
        draw_text(kind.name, x + 48.0, y + 28.0, 22.0, role_color(kind.role));
        draw_text(kind.build(), x + 48.0, y + 50.0, SMALL, MUTED);
        draw_text(kind.detail, x + 158.0, y + 27.0, 18.0, SOFT);
        draw_text(kind.trait_text, x + 158.0, y + 50.0, SMALL, MUTED);
    }
    let area = Rect::new(48.0, 616.0, 1184.0, 96.0);
    panel(area);
    draw_text("Stats", 68.0, 650.0, 22.0, TEXT);
    draw_text("Point at one", 68.0, 682.0, SMALL, MUTED);
    use UpgradeStat::*;
    for (row, (label, stats)) in [
        (
            "On the pitch",
            &[
                Shot, Composure, Dribble, Speed, Stamina, Pass, Vision, Iq, Tackle, Physique,
            ][..],
        ),
        ("In goal", &[Dive, Hands, Height, Agility, Reaction][..]),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 650.0 + row as f32 * 34.0;
        draw_text(label, 200.0, y, SMALL, MUTED);
        let mut x = 320.0;
        for stat in stats {
            let width = text_width(stat.name(), 19.0);
            let area = Rect::new(x - 10.0, y - 21.0, width + 32.0, 30.0);
            if area.contains(ui.mouse) {
                round_rect(area, 8.0, HOVER);
            }
            draw_circle(x + 5.0, y - 6.0, 5.0, upgrade_color(*stat));
            draw_text(stat.name(), x + 16.0, y, 19.0, SOFT);
            ui.explain(area, || tips::about_stat(*stat));
            x += width + 31.0;
        }
    }
}

fn cards_page(ui: &mut Ui) {
    let area = Rect::new(48.0, 124.0, 1184.0, 200.0);
    panel(area);
    draw_text("Upgrade cards", 68.0, 158.0, 22.0, TEXT);
    let line = "Each comes with something to wear. The best shows, and you can change it on the team sheet.";
    draw_text(line, 228.0, 158.0, 19.0, SOFT);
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
        let y = 172.0 + n as f32 * 37.0;
        rule(68.0, y, 1144.0);
        let color = quality_color(quality);
        for pip in 0..quality {
            draw_circle(76.0 + pip as f32 * 20.0, y + 19.0, 6.0, color);
        }
        draw_text(&format!("Quality {quality}"), 176.0, y + 25.0, BODY, color);
        draw_text(text, 296.0, y + 25.0, 19.0, SOFT);
    }
    // Every card there is, by who gets it and how good it is.
    let area = Rect::new(48.0, 336.0, 1184.0, 376.0);
    panel(area);
    const COLUMN: f32 = 162.0;
    const ROWS: usize = 14;
    let mut column = 0;
    for (label, keeper) in [("All cards, point at one", false), ("For keepers", true)] {
        let x = 68.0 + column as f32 * COLUMN;
        draw_text(label, x, 366.0, SMALL, MUTED);
        let mut cards: Vec<_> = CARDS.iter().filter(|c| c.keeper == keeper).collect();
        cards.sort_by_key(|c| c.quality);
        for (n, card) in cards.iter().enumerate() {
            let x = x + (n / ROWS) as f32 * COLUMN;
            let y = 391.0 + (n % ROWS) as f32 * 23.0;
            let area = Rect::new(x - 8.0, y - 17.0, COLUMN - 8.0, 23.0);
            if area.contains(ui.mouse) {
                round_rect(area, 6.0, HOVER);
            }
            draw_text(card.title, x, y, SMALL, quality_color(card.quality));
            ui.explain(area, || tips::of_card(card));
        }
        column += cards.len().div_ceil(ROWS);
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
        ("Engine", "Macroquad, by not-fl3 and contributors"),
        ("Typeface", "Barlow, by Jeremy Tribby"),
        ("Team looks", "Modelled in Sculta"),
        ("Sounds", "Freesound contributors and Kenney"),
    ] {
        draw_text(what, 48.0, y, SMALL, MUTED);
        y = paragraph(who, 48.0, y + 26.0, 380.0, 21.0, TEXT) + 22.0;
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
