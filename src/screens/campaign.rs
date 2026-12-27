//! The leagues: which are open, what waits in them, and the season that is being played.
use crate::app::{App, Screen};
use crate::postcard::Postcard;
use crate::route::{purse, trophy};
use crate::seed::Seed;
use crate::stage::fit;
use crate::ui::draw_text;
use crate::ui::*;
use crate::worlds::{LEAGUES, PER_LEAGUE, ground_of};
use crate::*;

const WIDTH: f32 = 392.0;
const HEIGHT: f32 = 456.0;

pub(crate) fn show(app: &mut App) {
    cover(BASE);
    draw_text("Leagues", 32.0, 66.0, TITLE, TEXT);
    let line = "Three grounds each, and a new road every season";
    draw_text(line, 204.0, 66.0, BODY, MUTED);
    purse(app.career.coins, W - 32.0, 64.0);
    let mut start = None;
    // The hardest one that is open is the one to go for.
    let hardest = (0..LEAGUES.len())
        .rev()
        .find(|n| app.career.league_open(*n));
    for (n, league) in LEAGUES.iter().enumerate() {
        let area = Rect::new(32.0 + n as f32 * (WIDTH + 20.0), 96.0, WIDTH, HEIGHT);
        panel(area);
        let open = app.career.league_open(n);
        for ground in 0..PER_LEAGUE {
            let off = ground as f32 - 1.0;
            let card = Postcard {
                middle: vec2(
                    area.x + WIDTH * 0.5 + off * 88.0,
                    area.y + 114.0 + off.abs() * 7.0,
                ),
                width: 188.0,
                turn: off * 0.10,
            };
            card.draw(ground_of(n, ground), if open { 0.0 } else { 0.80 });
        }
        if !open {
            let middle = vec2(area.x + WIDTH * 0.5, area.y + 104.0);
            stage::disc(middle.x, middle.y, 34.0, PANEL);
            paths::padlock(middle, 19.0);
        }
        let x = area.x + 24.0;
        let won = app.career.count(&format!("league {}", n + 1));
        trophy(
            n,
            vec2(area.x + WIDTH - 54.0, area.y + 276.0),
            92.0,
            won > 0,
        );
        draw_text(
            league.name,
            x,
            area.y + 252.0,
            28.0,
            if open { TEXT } else { SOFT },
        );
        let line = match won {
            0 => "Not won yet".to_owned(),
            1 => "Won once".to_owned(),
            n => format!("Won {n} times"),
        };
        draw_text(
            &line,
            x,
            area.y + 278.0,
            18.0,
            if won > 0 { ACCENT } else { MUTED },
        );
        paragraph(league.detail, x, area.y + 312.0, 260.0, 18.0, SOFT);
        let places: Vec<&str> = (0..PER_LEAGUE)
            .map(|ground| worlds::WORLDS[ground_of(n, ground)].name)
            .collect();
        let places = places.join(", ");
        let size = fit(&places, WIDTH - 48.0, SMALL);
        draw_text(&places, x, area.y + 372.0, size, MUTED);
        let button = Rect::new(area.x + 20.0, area.y + HEIGHT - 66.0, WIDTH - 40.0, 48.0);
        let playing = app.career.season.as_ref().map(|s| s.league);
        let (label, look) = match playing {
            _ if !open => (
                format!("Win the {} first", LEAGUES[n.max(1) - 1].name),
                Look::Disabled,
            ),
            Some(league) if league == n => ("Continue the season".to_owned(), Look::Primary),
            Some(_) => ("One season at a time".to_owned(), Look::Disabled),
            None if app.career.academy.over => {
                ("The academy comes first".to_owned(), Look::Disabled)
            }
            None if hardest == Some(n) => ("Start a season".to_owned(), Look::Primary),
            None => ("Start a season".to_owned(), Look::Plain),
        };
        if app.ui.button(button, &label, look) {
            start = Some(n);
        }
    }
    standing(app);
    let back = app.ui.button(
        Rect::new(32.0, 728.0, 180.0, 48.0),
        "Main menu",
        Look::Plain,
    );
    if let Some(league) = start {
        if app.career.season.is_none() {
            app.new_season(league, Seed::random());
        } else {
            app.resume_season();
        }
    } else if back || is_key_pressed(KeyCode::Escape) {
        app.open(Screen::Menu);
    }
}

// What is going on right now, below the leagues.
fn standing(app: &mut App) {
    let area = Rect::new(32.0, 572.0, W - 64.0, 136.0);
    panel(area);
    let (x, right) = (area.x + 24.0, area.x + area.w - 24.0);
    let button = Rect::new(right - 260.0, area.y + 44.0, 260.0, 48.0);
    if let Some(season) = &app.career.season {
        let line = season.standing();
        draw_text("A season is on", x, area.y + 48.0, 24.0, TEXT);
        draw_text(&line, x, area.y + 78.0, fit(&line, 840.0, BODY), SOFT);
        let label = if app.sure {
            "Yes, bring them home"
        } else {
            "Give it up"
        };
        if app.sure {
            let line = "They have played their season then, and have to retire or coach";
            draw_text(line, x, area.y + 106.0, 18.0, BAD);
        }
        if app.ui.button(button, label, Look::Plain) {
            if app.sure {
                app.give_up();
                app.ui.reset();
            }
            app.sure = !app.sure;
        }
        return;
    }
    let academy = &app.career.academy;
    let ready = academy.ready().count();
    let (title, line, look) = if academy.over {
        let line =
            "Whoever played has to retire or become a coach. Then the next season can begin.";
        ("The season is over", line.to_owned(), Look::Primary)
    } else {
        let line = format!(
            "{ready} players are ready. Five of them get to play a season, and only one each."
        );
        ("Your academy", line, Look::Plain)
    };
    draw_text(title, x, area.y + 48.0, 24.0, TEXT);
    draw_text(&line, x, area.y + 78.0, fit(&line, 860.0, BODY), SOFT);
    if !app.career.academy.trial.is_empty() && app.career.academy.free > 0 {
        let line = "Somebody new could still join for nothing";
        draw_text(line, x, area.y + 106.0, 18.0, ACCENT);
    }
    if app.ui.button(button, "To the academy", look) {
        app.open(Screen::Academy);
    }
}
