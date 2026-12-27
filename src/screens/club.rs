//! The academy: everybody who lives there on one photo, the coaches and whom they raise,
//! the buildings, and the club's newsletter when a season begins.
use crate::academy::{
    self, BUILDINGS, COACHES, DORMITORY, PHYSIO, PITCHES, PRICES, SCOUTS, Status, best_class,
    strengths,
};
use crate::app::{App, Screen};
use crate::pen::{mix, placed};
use crate::render::{draw_full_figure, draw_portrait, draw_role_badge, role_color};
use crate::results::draw_stat_list;
use crate::route::{coin, purse};
use crate::squad::{ARCHETYPES, KEEPERS, archetype};
use crate::stage::{disc, fit, ring};
use crate::tips;
use crate::traits::Person;
use crate::ui::draw_text;
use crate::ui::*;
use crate::*;

const PHOTO: Rect = Rect::new(32.0, 96.0, 716.0, 428.0);
const TRIAL: Rect = Rect::new(32.0, 544.0, 716.0, 168.0);
const SHEET: Rect = Rect::new(764.0, 96.0, 484.0, 616.0);
const NEXT: Rect = Rect::new(764.0, 728.0, 484.0, 48.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Who {
    Member(u32),
    /// Somebody at the trial, by their place in the row.
    Newcomer(usize),
}

/// What this screen remembers.
#[derive(Default)]
pub(crate) struct Desk {
    page: usize,
    picked: Option<Who>,
    /// The class they are looked at in, if not the best one.
    class: Option<PlayerRole>,
    /// Asked once whether somebody should really go.
    sure: bool,
    news: Vec<String>,
}

/// Somebody from the academy as they would look in a class.
pub(crate) fn as_player(person: &Person, role: PlayerRole) -> Player {
    let mut p = squad::fresh(person.clone(), role, archetype(role).numbers[0], Side::Home);
    upgrades::rebuild(&mut p);
    p
}

pub(crate) fn show(app: &mut App) {
    cover(BASE);
    if !app.club.news.is_empty() {
        newsletter(app);
        return;
    }
    draw_text("Academy", 32.0, 66.0, TITLE, TEXT);
    let pages = ["Players", "Coaches", "Buildings"];
    let tabs = Rect::new(216.0, 34.0, 380.0, 44.0);
    if let Some(page) = app.ui.choice(tabs, &pages, app.club.page) {
        app.club.page = page;
        app.club.sure = false;
    }
    purse(app.career.coins, W - 32.0, 64.0);
    match app.club.page {
        0 => players(app),
        1 => coaches(app),
        _ => buildings(app),
    }
    let ui = &mut app.ui;
    let back = Rect::new(32.0, 728.0, 180.0, 48.0);
    if ui.button(back, "Main menu", Look::Plain) || is_key_pressed(KeyCode::Escape) {
        app.career.save();
        app.open(Screen::Menu);
        return;
    }
    let waiting = app.career.academy.done().count();
    if !app.career.academy.over {
        if app.ui.button(NEXT, "To the leagues", Look::Primary) {
            app.career.save();
            app.open(Screen::Campaign);
        }
        return;
    }
    let line = match waiting {
        0 => "Everybody has decided".to_owned(),
        1 => "1 player has not decided and would retire".to_owned(),
        n => format!("{n} players have not decided and would retire"),
    };
    draw_right(
        &line,
        NEXT.x - 16.0,
        758.0,
        18.0,
        if waiting == 0 { SOFT } else { ACCENT },
    );
    if app.ui.button(NEXT, "Open the next season", Look::Primary) {
        let news = app.career.academy.next_season(&mut app.career.coins);
        let trial = app.career.academy.trial.len();
        app.club = Desk {
            news,
            ..Desk::default()
        };
        app.club
            .news
            .push(format!("{trial} newcomers are waiting at the trial"));
        app.career.save();
        app.ui.reset();
    }
}

// ---- Players

// Where somebody stands on the photo.
fn standing(n: usize) -> Vec2 {
    let (row, place) = (n / 7, n % 7);
    let shift = if row == 1 { 0.0 } else { -4.0 };
    vec2(
        PHOTO.x + 62.0 + place as f32 * 98.6 + shift,
        PHOTO.y + 86.0 + row as f32 * 112.0,
    )
}

fn photo(beds: usize, caption: &str) {
    let middle = vec2(PHOTO.x + PHOTO.w * 0.5, PHOTO.y + PHOTO.h * 0.5);
    placed(middle, -0.004, Vec2::ONE, || {
        let (x, y) = (-PHOTO.w * 0.5, -PHOTO.h * 0.5);
        round_rect(
            Rect::new(x + 3.0, y + 6.0, PHOTO.w, PHOTO.h),
            5.0,
            fade(BLACK, 0.38),
        );
        round_rect(Rect::new(x, y, PHOTO.w, PHOTO.h), 3.0, PAPER);
        let (x, y, w, h) = (x + 12.0, y + 12.0, PHOTO.w - 24.0, PHOTO.h - 58.0);
        // The clubhouse in the background, on a day like any other.
        draw_rectangle(x, y, w, h, Color::from_hex(0x7f9a94));
        let wall = Color::from_hex(0x6d5442);
        draw_rectangle(x, y + 26.0, w, 120.0, wall);
        for n in 0..9 {
            draw_rectangle(x, y + 34.0 + n as f32 * 13.0, w, 1.5, mix(wall, BASE, 0.25));
        }
        draw_rectangle(x, y + 14.0, w, 14.0, Color::from_hex(0x4a3a32));
        for n in 0..5 {
            let left = x + 40.0 + n as f32 * 138.0;
            draw_rectangle(left, y + 44.0, 60.0, 44.0, Color::from_hex(0xd8c9a3));
            draw_rectangle(left + 4.0, y + 48.0, 52.0, 36.0, Color::from_hex(0x2f4148));
            draw_rectangle(left + 28.0, y + 48.0, 4.0, 36.0, Color::from_hex(0xd8c9a3));
        }
        let grass = Color::from_hex(0x3f6b3f);
        draw_rectangle(x, y + 146.0, w, h - 146.0, grass);
        for n in (0..8).step_by(2) {
            let wide = w / 8.0;
            let lawn = mix(grass, BASE, 0.10);
            draw_rectangle(x + n as f32 * wide, y + 146.0, wide, h - 146.0, lawn);
        }
        for row in 0..beds.div_ceil(7) {
            let y = y + 92.0 + row as f32 * 112.0;
            let count = (beds - row * 7).min(7) as f32;
            let plank = Rect::new(x + 14.0, y, count * 98.6 - 28.0, 9.0);
            draw_rectangle(plank.x, y + 7.0, plank.w, 5.0, fade(BLACK, 0.28));
            round_rect(plank, 2.0, Color::from_hex(0x9a7850));
        }
        draw_text(caption, x + 4.0, PHOTO.h * 0.5 - 15.0, 23.0, INK);
    });
}

fn players(app: &mut App) {
    let App {
        ui, career, club, ..
    } = app;
    let academy = &career.academy;
    let beds = academy.beds();
    let caption = format!(
        "Season {}, {} of {beds} beds taken",
        academy.seasons + 1,
        academy.members.len()
    );
    photo(beds, &caption);
    let mut order: Vec<&academy::Member> = academy.members.iter().collect();
    order.sort_by_key(|m| match m.status {
        Status::Done => 0,
        Status::Ready => 1,
        Status::Coach { .. } => 2,
    });
    if club.picked.is_none() {
        club.picked = order.first().map(|m| Who::Member(m.id));
    }
    for n in 0..beds {
        let at = standing(n);
        let Some(m) = order.get(n) else {
            // Room for one more.
            disc(at.x, at.y, 22.0, fade(BASE, 0.20));
            continue;
        };
        let area = Rect::new(at.x - 46.0, at.y - 32.0, 92.0, 82.0);
        let hit = ui.press(area, Cue::Toggle);
        let picked = club.picked == Some(Who::Member(m.id));
        if picked || hit.hover || hit.focus {
            let color = if picked { ACCENT } else { PAPER };
            ring(at.x, at.y, 31.0, 3.0, color);
        }
        let p = as_player(&m.person, m.role);
        draw_portrait(&p, at, 24.0);
        let size = fit(p.name, 86.0, 18.0);
        let half = text_width(p.name, size) * 0.5 + 6.0;
        round_rect(
            Rect::new(at.x - half, at.y + 32.0, half * 2.0, 22.0),
            5.0,
            fade(BASE, 0.80),
        );
        draw_centered(p.name, at.x, at.y + 48.0, size, TEXT);
        badge(m.status, at + vec2(21.0, -20.0));
        if hit.clicked {
            club.picked = Some(Who::Member(m.id));
            (club.class, club.sure) = (None, false);
        }
    }
    trial(app);
    sheet(app);
}

// A corner mark for whoever does not simply play.
fn badge(status: Status, at: Vec2) {
    let (letter, color) = match status {
        Status::Ready => return,
        Status::Done => ("?", ACCENT),
        Status::Coach { .. } => ("C", GOOD),
    };
    disc(at.x, at.y, 11.0, BASE);
    disc(at.x, at.y, 9.5, color);
    draw_centered(letter, at.x, at.y + 5.5, SMALL, INK);
}

fn trial(app: &mut App) {
    let App {
        ui, career, club, ..
    } = app;
    let academy = &career.academy;
    panel(TRIAL);
    draw_text("On trial", TRIAL.x + 20.0, TRIAL.y + 32.0, 22.0, TEXT);
    let line = match (academy.free, academy.has_room()) {
        (_, false) => "No bed is free".to_owned(),
        (0, _) => format!("Everyone else costs {}", academy::SIGNING),
        (1, _) => "One more may join for nothing".to_owned(),
        (n, _) => format!("{n} may join for nothing"),
    };
    draw_right(&line, TRIAL.x + TRIAL.w - 20.0, TRIAL.y + 31.0, 18.0, SOFT);
    if academy.trial.is_empty() {
        let line = "Nobody else today. The next trial is before the next season";
        draw_text(line, TRIAL.x + 20.0, TRIAL.y + 96.0, BODY, MUTED);
    }
    for (n, person) in academy.trial.iter().enumerate() {
        let at = vec2(TRIAL.x + 70.0 + n as f32 * 115.0, TRIAL.y + 84.0);
        let area = Rect::new(at.x - 54.0, at.y - 40.0, 108.0, 116.0);
        let hit = ui.press(area, Cue::Toggle);
        let picked = club.picked == Some(Who::Newcomer(n));
        if picked || hit.hover || hit.focus {
            round_rect(area, 10.0, RAISED);
        }
        if picked {
            ring(at.x, at.y, 31.0, 3.0, ACCENT);
        }
        let role = best_class(person);
        draw_portrait(&as_player(person, role), at, 24.0);
        draw_centered(
            person.name,
            at.x,
            at.y + 48.0,
            fit(person.name, 100.0, 18.0),
            TEXT,
        );
        draw_centered(
            archetype(role).name,
            at.x,
            at.y + 68.0,
            SMALL,
            role_color(role),
        );
        if hit.clicked {
            club.picked = Some(Who::Newcomer(n));
            (club.class, club.sure) = (None, false);
        }
    }
}

/// The class badges in a row. Returns the one that was pressed.
fn class_row(ui: &mut Ui, x: f32, y: f32, shown: PlayerRole) -> Option<PlayerRole> {
    let mut pressed = None;
    for (n, kind) in ARCHETYPES.iter().chain(&KEEPERS).enumerate() {
        let gap = if n >= ARCHETYPES.len() { 14.0 } else { 0.0 };
        let at = vec2(x + 14.0 + n as f32 * 31.0 + gap, y);
        let area = Rect::new(at.x - 15.0, at.y - 16.0, 30.0, 32.0);
        let open = squad::is_open(kind.role);
        let hit = ui.press(area, Cue::Toggle);
        if kind.role == shown {
            round_rect(area, 8.0, TEXT);
        } else if hit.hover || hit.focus {
            round_rect(area, 8.0, HOVER);
        }
        draw_role_badge(kind.role, at, 10.5);
        if !open {
            disc(at.x, at.y, 11.5, fade(PANEL, 0.78));
            paths::padlock(at, 6.0);
        }
        ui.explain(area, || {
            let tip = tips::of_role(kind.role);
            if open {
                tip
            } else {
                tip.line(squad::how_to_open(kind.role), ACCENT)
            }
        });
        if hit.clicked {
            pressed = Some(kind.role);
        }
    }
    pressed
}

/// "Speed +2, Shot +1", or that there is nothing to tell.
fn known_for(person: &Person, keeper: bool) -> String {
    let list: Vec<String> = strengths(person, keeper)
        .iter()
        .take(3)
        .map(|(stat, by)| format!("{} +{by}", stat.name()))
        .collect();
    if list.is_empty() {
        "Average at everything".to_owned()
    } else {
        list.join(", ")
    }
}

// Whoever is picked, in full, and what can be done with them.
fn sheet(app: &mut App) {
    panel(SHEET);
    let (x, y, width) = (SHEET.x + 20.0, SHEET.y, SHEET.w - 40.0);
    let academy = &app.career.academy;
    let found = match app.club.picked {
        Some(Who::Member(id)) => academy.get(id).map(|m| (m.person.clone(), Some(m.clone()))),
        Some(Who::Newcomer(n)) => academy.trial.get(n).map(|p| (p.clone(), None)),
        None => None,
    };
    let Some((person, member)) = found else {
        app.club.picked = None;
        draw_text(
            "Pick somebody to see what they can do",
            x,
            y + 44.0,
            BODY,
            MUTED,
        );
        return;
    };
    let best = best_class(&person);
    let usual = member.as_ref().map_or(best, |m| match m.status {
        Status::Ready => best,
        _ => m.role,
    });
    let role = app.club.class.unwrap_or(usual);
    let p = as_player(&person, role);
    draw_full_figure(&p, vec2(x + 38.0, y + 64.0), 28.0);
    draw_text(
        p.name,
        x + 96.0,
        y + 48.0,
        fit(p.name, width - 96.0, 30.0),
        TEXT,
    );
    let kind = archetype(role);
    draw_role_badge(role, vec2(x + 105.0, y + 70.0), 9.0);
    let line = match (&member, role == best) {
        (Some(m), _) if m.status != Status::Ready && role == m.role => {
            format!("Played as {}", kind.name)
        }
        (_, true) => format!("Best as {}", kind.name),
        _ => format!("As {}", kind.name),
    };
    draw_text(&line, x + 122.0, y + 77.0, BODY, role_color(role));
    let from = member
        .as_ref()
        .map_or("Turned up today", |m| m.from.as_str());
    draw_text(
        from,
        x + 96.0,
        y + 102.0,
        fit(from, width - 96.0, 18.0),
        MUTED,
    );
    if let Some(class) = class_row(&mut app.ui, x, y + 134.0, role) {
        app.club.class = Some(class);
    }
    draw_text("Born with", x, y + 180.0, SMALL, MUTED);
    let at = vec2(x + 84.0, y + 180.0);
    tips::names(
        &mut app.ui,
        paths::born_with(&p),
        at,
        width - 84.0,
        (19.0, ACCENT),
    );
    rule(x, y + 196.0, width);
    draw_stat_list(&mut app.ui, &p, vec2(x, y + 224.0), width, 26.0, true);
    rule(x, y + 474.0, width);

    let away = member.as_ref().is_some_and(|m| {
        let season = app.career.season.as_ref();
        season.is_some_and(|s| s.has(m.id))
    });
    let text = match (&member, app.club.sure) {
        (None, _) => "Newcomers play for you, and may coach one day.".to_owned(),
        (Some(_), true) => "Really? They will not come back.".to_owned(),
        (Some(m), _) => match m.status {
            Status::Ready if away => {
                "On the road with the team. They come home when the season is over.".to_owned()
            }
            Status::Ready => {
                "Can be picked for the next season. They get to play one, so choose it well."
                    .to_owned()
            }
            Status::Done => format!(
                "Played {} matches and scored {}. As a coach they raise a new player every season, who gets some of what they had. Retiring makes a few coins.",
                m.matches, m.goals
            ),
            Status::Coach { pitch, left } => {
                let more = if left == 1 {
                    "1 more season".to_owned()
                } else {
                    format!("{left} more seasons")
                };
                format!("Coaches on pitch {} for {more}.", pitch + 1)
            }
        },
    };
    paragraph(&text, x, y + 498.0, width, SMALL, SOFT);
    let half = (width - 12.0) * 0.5;
    let left = Rect::new(x, y + 554.0, half, 46.0);
    let right = Rect::new(x + half + 12.0, y + 554.0, half, 46.0);
    let both = Rect::new(x, y + 554.0, width, 46.0);
    let career = &mut app.career;
    let Some(member) = member else {
        let price = career.academy.price();
        let (label, look) = match (career.academy.has_room(), price) {
            (false, _) => ("No bed is free".to_owned(), Look::Disabled),
            (_, 0) => ("Sign for nothing".to_owned(), Look::Primary),
            (_, n) if n > career.coins => (format!("Costs {n} coins"), Look::Disabled),
            (_, n) => (format!("Sign for {n}"), Look::Primary),
        };
        if app.ui.button(both, &label, look)
            && let Some(Who::Newcomer(n)) = app.club.picked
            && career.academy.sign(n, &mut career.coins)
        {
            app.club.picked = career.academy.members.last().map(|m| Who::Member(m.id));
            app.ui.cues.push(Cue::Card);
            career.save();
        }
        return;
    };
    let id = member.id;
    let mut goes = false;
    match member.status {
        Status::Done => {
            let label = if app.club.sure {
                "Yes, retire"
            } else {
                "Retire"
            };
            goes = app.ui.button(left, label, Look::Plain);
            let pitch = career.academy.free_pitch();
            let (label, look) = match pitch {
                Some(_) => ("Become a coach", Look::Primary),
                None => ("No pitch is free", Look::Disabled),
            };
            if app.ui.button(right, label, look)
                && let Some(pitch) = pitch
            {
                career.academy.make_coach(id, pitch);
                app.ui.cues.push(Cue::Evolve);
                app.club.sure = false;
                career.save();
            }
        }
        Status::Coach { .. } => {
            let label = if app.club.sure {
                "Yes, retire"
            } else {
                "Retire"
            };
            goes = app.ui.button(both, label, Look::Plain);
        }
        Status::Ready if away => {
            app.ui.button(both, "Playing this season", Look::Disabled);
        }
        Status::Ready if career.academy.can_spare() => {
            let label = if app.club.sure {
                "Yes, send home"
            } else {
                "Send home"
            };
            goes = app.ui.button(both, label, Look::Plain);
        }
        Status::Ready => {
            app.ui.button(both, "You need five to play", Look::Disabled);
        }
    }
    if !goes {
        return;
    }
    if !app.club.sure {
        app.club.sure = true;
        return;
    }
    if let Some(farewell) = career.academy.retire(id) {
        career.coins += farewell.coins;
        app.club.news.push(farewell.line);
    }
    app.club.picked = None;
    app.club.sure = false;
    career.save();
    app.ui.reset();
}

// ---- Coaches

fn coaches(app: &mut App) {
    let App {
        ui, career, club, ..
    } = app;
    let academy = &career.academy;
    for pitch in 0..3 {
        let area = Rect::new(32.0 + pitch as f32 * 412.0, 96.0, 392.0, 468.0);
        panel(area);
        let x = area.x + 20.0;
        let open = pitch < academy.pitches();
        let ink = if open { TEXT } else { MUTED };
        draw_text(&format!("Pitch {}", pitch + 1), x, area.y + 38.0, 24.0, ink);
        let field = Rect::new(x, area.y + 56.0, area.w - 40.0, 132.0);
        round_rect(
            field,
            8.0,
            if open {
                Color::from_hex(0x2c6b45)
            } else {
                RAISED
            },
        );
        let line = fade(PAPER, if open { 0.5 } else { 0.08 });
        round_line(
            Rect::new(field.x + 10.0, field.y + 10.0, field.w - 20.0, 112.0),
            3.0,
            2.0,
            line,
        );
        draw_rectangle(
            field.x + field.w * 0.5 - 1.0,
            field.y + 10.0,
            2.0,
            112.0,
            line,
        );
        ring(field.x + field.w * 0.5, field.y + 66.0, 24.0, 2.0, line);
        if !open {
            paths::padlock(vec2(field.x + field.w * 0.5, field.y + 66.0), 18.0);
            let line = "Comes with a better training pitch. See the buildings.";
            paragraph(line, x, area.y + 222.0, area.w - 40.0, 18.0, MUTED);
            continue;
        }
        let here = academy.coaches(pitch);
        for place in 0..COACHES {
            let at = vec2(
                field.x + field.w * (0.27 + 0.46 * place as f32),
                field.y + 64.0,
            );
            let y = area.y + 222.0 + place as f32 * 112.0;
            let Some(m) = here.get(place) else {
                ring(at.x, at.y, 26.0, 2.0, fade(PAPER, 0.35));
                draw_text("Nobody yet", x, y, 21.0, MUTED);
                let line = "Whoever has played a season can coach";
                draw_text(line, x, y + 24.0, SMALL, MUTED);
                continue;
            };
            let p = as_player(&m.person, m.role);
            draw_portrait(&p, at, 27.0);
            let card = Rect::new(x - 8.0, y - 26.0, area.w - 24.0, 104.0);
            let hit = ui.press(card, Cue::Toggle);
            if hit.hover || hit.focus {
                round_rect(card, 10.0, RAISED);
            }
            draw_text(p.name, x, y, fit(p.name, 220.0, 21.0), TEXT);
            let left = match m.status {
                Status::Coach { left: 1, .. } => "Last season".to_owned(),
                Status::Coach { left, .. } => format!("{left} seasons left"),
                _ => String::new(),
            };
            draw_right(&left, area.x + area.w - 24.0, y, SMALL, SOFT);
            draw_text("Good at", x, y + 26.0, SMALL, MUTED);
            let good = known_for(&m.person, m.role.is_keeper());
            draw_text(&good, x + 76.0, y + 26.0, fit(&good, 270.0, 18.0), GOOD);
            draw_text("Born with", x, y + 52.0, SMALL, MUTED);
            let at = vec2(x + 84.0, y + 52.0);
            tips::names(ui, paths::born_with(&p), at, 262.0, (18.0, ACCENT));
            if hit.clicked {
                club.picked = Some(Who::Member(m.id));
                club.page = 0;
                club.class = None;
            }
        }
        let next = if here.is_empty() {
            "Nobody is raised here without a coach"
        } else {
            "Raises somebody for the next season"
        };
        draw_text(
            next,
            x,
            area.y + area.h - 20.0,
            18.0,
            if here.is_empty() { MUTED } else { TEXT },
        );
    }
    let x = 32.0;
    for (n, (title, text)) in [
        ("What they pass on", "Most of what the better of the two was good at, and good traits more often than bad ones."),
        ("How long they stay", "Three seasons. Then they leave, and the place is free again."),
        ("Two coaches are better", "With two different ones on a pitch, somebody can get the best of both."),
    ]
    .into_iter()
    .enumerate()
    {
        let x = x + n as f32 * 412.0 + 20.0;
        draw_text(title, x, 606.0, BODY, TEXT);
        paragraph(text, x, 632.0, 352.0, SMALL, SOFT);
    }
}

// ---- Buildings

fn buildings(app: &mut App) {
    let App { ui, career, .. } = app;
    // One street, with the lights on.
    let street = Rect::new(32.0, 96.0, W - 64.0, 340.0);
    panel(street);
    let ground = street.y + street.h - 34.0;
    draw_rectangle(
        street.x + 1.0,
        ground,
        street.w - 2.0,
        33.0,
        Color::from_hex(0x23301f),
    );
    draw_rectangle(
        street.x + 1.0,
        ground + 14.0,
        street.w - 2.0,
        8.0,
        Color::from_hex(0x3a4038),
    );
    let mut wanted = None;
    for (n, building) in BUILDINGS.iter().enumerate() {
        let x = 32.0 + n as f32 * 243.2;
        let level = career.academy.level(n);
        house(n, level, x + 121.0, ground);
        let area = Rect::new(x, 452.0, 232.0, 260.0);
        panel(area);
        let (left, width) = (x + 16.0, area.w - 32.0);
        draw_text(building.name, left, area.y + 34.0, 22.0, TEXT);
        for step in 0..3 {
            let color = if step < level { ACCENT } else { HOVER };
            disc(
                area.x + area.w - 20.0 - (2 - step) as f32 * 15.0,
                area.y + 27.0,
                5.0,
                color,
            );
        }
        let mut y = paragraph(
            building.levels[level],
            left,
            area.y + 62.0,
            width,
            18.0,
            SOFT,
        );
        let button = Rect::new(left, area.y + area.h - 58.0, width, 42.0);
        let Some(price) = PRICES.get(level) else {
            draw_text("As good as it gets", left, button.y + 27.0, 18.0, GOOD);
            continue;
        };
        y += 8.0;
        draw_text("Next", left, y, SMALL, MUTED);
        paragraph(
            building.levels[level + 1],
            left,
            y + 22.0,
            width,
            18.0,
            TEXT,
        );
        let look = if *price <= career.coins {
            Look::Plain
        } else {
            Look::Disabled
        };
        if ui.button(button, "", look) {
            wanted = Some(n);
        }
        let ink = if look == Look::Plain { TEXT } else { MUTED };
        draw_text("Extend", button.x + 16.0, button.y + 27.0, BODY, ink);
        let right = button.x + button.w - 16.0;
        let text = price.to_string();
        draw_right(
            &text,
            right,
            button.y + 27.0,
            BODY,
            if look == Look::Plain { ACCENT } else { MUTED },
        );
        coin(
            vec2(right - text_width(&text, BODY) - 14.0, button.y + 20.0),
            9.0,
        );
    }
    if let Some(n) = wanted
        && career.academy.upgrade(n, &mut career.coins)
    {
        ui.cues.push(Cue::Evolve);
        career.save();
    }
}

/// One of the buildings, a storey higher for every level. `at` is the middle of its door.
fn house(which: usize, level: usize, at: f32, ground: f32) {
    let colors: [(u32, u32); 5] = [
        (0x8a5a44, 0x5b3a3a),
        (0x4e7a52, 0x2f5138),
        (0x5a6f86, 0x37475c),
        (0x9a7b4a, 0x5e4a30),
        (0xb9b4a6, 0x8c4038),
    ];
    let (wall, roof) = colors[which.min(4)];
    let (wall, roof) = (Color::from_hex(wall), Color::from_hex(roof));
    let glass = Color::from_hex(0xf2d991);
    let frame = mix(wall, BASE, 0.45);
    if which == PITCHES {
        // No house but floodlights, a fence and as many goals as there are pitches.
        for n in 0..(level + 1).min(3) {
            let x = at - 82.0 + n as f32 * 56.0;
            draw_rectangle(x, ground - 34.0, 46.0, 3.0, PAPER);
            draw_rectangle(x, ground - 34.0, 3.0, 34.0, PAPER);
            draw_rectangle(x + 43.0, ground - 34.0, 3.0, 34.0, PAPER);
            for k in 1..5 {
                let net = fade(PAPER, 0.25);
                draw_rectangle(x + k as f32 * 9.0, ground - 31.0, 1.0, 31.0, net);
                draw_rectangle(x + 3.0, ground - 31.0 + k as f32 * 7.0, 40.0, 1.0, net);
            }
        }
        let high = 96.0 + level as f32 * 26.0;
        for side in [-1.0, 1.0] {
            let x = at + side * 96.0;
            draw_rectangle(x - 2.0, ground - high, 4.0, high, MUTED);
            round_rect(
                Rect::new(x - 15.0, ground - high - 16.0, 30.0, 18.0),
                3.0,
                frame,
            );
            for n in 0..3 {
                disc(x - 9.0 + n as f32 * 9.0, ground - high - 7.0, 3.4, glass);
            }
        }
        return;
    }
    let (wide, storey) = (150.0, 46.0);
    let floors = level as f32 + 1.0;
    let high = floors * storey + 18.0;
    let left = at - wide * 0.5;
    draw_rectangle(left, ground - high, wide, high, wall);
    draw_rectangle(left, ground - high, 10.0, high, mix(wall, WHITE, 0.08));
    let top = ground - high;
    if which == DORMITORY {
        draw_triangle(
            vec2(left - 12.0, top),
            vec2(left + wide + 12.0, top),
            vec2(at, top - 46.0),
            roof,
        );
    } else {
        draw_rectangle(left - 8.0, top - 12.0, wide + 16.0, 14.0, roof);
    }
    for floor in 0..=level {
        let y = ground - 18.0 - (floor as f32 + 1.0) * storey + 8.0;
        for n in 0..3 {
            if floor == 0 && n == 1 {
                continue;
            }
            let x = left + 18.0 + n as f32 * 42.0;
            draw_rectangle(x - 2.0, y - 2.0, 34.0, 30.0, frame);
            // Somebody is always still up.
            let lit = !(floor + n + which).is_multiple_of(3);
            draw_rectangle(
                x,
                y,
                30.0,
                26.0,
                if lit { glass } else { mix(wall, BASE, 0.7) },
            );
            draw_rectangle(x + 14.0, y, 2.0, 26.0, frame);
        }
    }
    draw_rectangle(at - 13.0, ground - 40.0, 26.0, 40.0, frame);
    disc(at + 7.0, ground - 19.0, 2.0, glass);
    if which == SCOUTS {
        // The telescope on the roof.
        let base = vec2(at + 30.0, top - 12.0);
        draw_line(base.x, base.y, base.x, base.y - 20.0, 4.0, MUTED);
        placed(base - vec2(0.0, 22.0), -0.5, Vec2::ONE, || {
            draw_rectangle(-16.0, -6.0, 30.0, 12.0, Color::from_hex(0xb58a24));
            draw_rectangle(14.0, -8.0, 14.0, 16.0, ACCENT);
        });
    } else if which == PHYSIO {
        let sign = Rect::new(at - 14.0, top - 44.0, 28.0, 28.0);
        round_rect(sign, 5.0, PAPER);
        let red = Color::from_hex(0xc8443c);
        draw_rectangle(at - 3.5, top - 40.0, 7.0, 20.0, red);
        draw_rectangle(at - 10.0, top - 33.5, 20.0, 7.0, red);
    } else if which == DORMITORY {
        draw_rectangle(at + 34.0, top - 48.0, 14.0, 28.0, frame);
    } else {
        // Boots on a line, drying.
        draw_line(left, top - 26.0, left + wide, top - 26.0, 2.0, MUTED);
        for n in 0..3 + level {
            let x = left + 16.0 + n as f32 * 23.0;
            let boot = [ACCENT, BAD, GOOD][n % 3];
            draw_rectangle(x, top - 26.0, 7.0, 11.0, mix(boot, BASE, 0.25));
            round_rect(
                Rect::new(x, top - 19.0, 14.0, 6.0),
                2.0,
                mix(boot, BASE, 0.25),
            );
        }
    }
}

// ---- The newsletter

fn newsletter(app: &mut App) {
    let news = &app.club.news;
    let lines: Vec<Vec<String>> = news.iter().map(|n| wrapped(n, 560.0, 21.0)).collect();
    let rows: usize = lines.iter().map(Vec::len).sum();
    let high = (188.0 + rows as f32 * 28.0 + lines.len() as f32 * 12.0).min(600.0);
    let middle = vec2(W * 0.5, 372.0);
    let season = app.career.academy.seasons + 1;
    placed(middle, -0.012, Vec2::ONE, || {
        let sheet = Rect::new(-330.0, -high * 0.5, 660.0, high);
        round_rect(
            Rect::new(sheet.x + 5.0, sheet.y + 8.0, sheet.w, high),
            4.0,
            fade(BLACK, 0.4),
        );
        round_rect(sheet, 2.0, PAPER);
        let mut y = sheet.y + 62.0;
        draw_centered("The Touchline", 0.0, y, 46.0, INK);
        y += 16.0;
        draw_rectangle(-290.0, y, 580.0, 3.0, INK);
        draw_text(&format!("Season {season}"), -290.0, y + 26.0, 18.0, INK);
        draw_right("Free, and worth it", 290.0, y + 26.0, 18.0, INK);
        draw_rectangle(-290.0, y + 38.0, 580.0, 1.0, INK);
        y += 78.0;
        for item in &lines {
            disc(-282.0, y - 7.0, 4.0, Color::from_hex(0x9c2f2a));
            for line in item {
                draw_text(line, -262.0, y, 21.0, INK);
                y += 28.0;
            }
            y += 12.0;
        }
    });
    let button = Rect::new(W * 0.5 - 130.0, 728.0, 260.0, 48.0);
    if app.ui.button(button, "Back to work", Look::Primary) || is_key_pressed(KeyCode::Escape) {
        app.club.news.clear();
        app.ui.reset();
    }
}
