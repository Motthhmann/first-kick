//! The road through a season: three grounds as postcards with the stops drawn on them, what
//! waits at each, and the stops themselves.
use crate::app::App;
use crate::events::{self, EVENTS};
use crate::gadget_art::draw_trophy;
use crate::pen::{mix, placed};
use crate::postcard::Postcard;
use crate::render::{draw_portrait, draw_role_badge, draw_team_face, home_color, quality_color};
use crate::season::{self, REROLL, STEPS, Season, Stop, Visit, Ware};
use crate::squad::archetype;
use crate::stage::{disc, ease, fit, ring};
use crate::tips::{self, Tip};
use crate::traits::TRAITS;
use crate::ui::draw_text;
use crate::ui::*;
use crate::worlds::{LEAGUES, PER_LEAGUE, WORLDS, ground_of};
use crate::*;

const CARD_W: f32 = 392.0;
const TOP: f32 = 98.0;
const INFO: Rect = Rect::new(32.0, 424.0, 764.0, 288.0);
const FIVE: Rect = Rect::new(812.0, 424.0, 436.0, 288.0);
// The whole width, while a stop is open.
const DESK: Rect = Rect::new(32.0, 424.0, 1216.0, 288.0);
const BUTTON: Rect = Rect::new(812.0, 728.0, 436.0, 48.0);

/// What this screen remembers.
#[derive(Default)]
pub(crate) struct Road {
    /// The option that is picked, and at which step.
    picked: (usize, usize),
    /// Where the bus is, and where it left from and how long ago.
    bus: Option<(Vec2, Vec2, f32)>,
    /// What the physio just did.
    note: String,
}

fn postcards() -> [Postcard; PER_LEAGUE] {
    std::array::from_fn(|n| {
        let x = 32.0 + CARD_W * 0.5 + n as f32 * (CARD_W + 20.0);
        let mut card = Postcard {
            middle: Vec2::ZERO,
            width: CARD_W,
            turn: [-0.012, 0.009, -0.006][n],
        };
        card.middle = vec2(x, TOP + card.height() * 0.5);
        card
    })
}

/// Where an option of a step is on the screen.
fn spot(cards: &[Postcard], season: &Season, step: usize, option: usize) -> Vec2 {
    let count = season.route[step].len();
    let x = [0.10, 0.295, 0.49, 0.685, 0.88][step % STEPS];
    let gap = if count == 3 { 0.27 } else { 0.36 };
    let y = 0.5 + (option as f32 - (count as f32 - 1.0) * 0.5) * gap;
    cards[step / STEPS].at(x, y)
}

fn size(stop: Stop) -> f32 {
    if stop == Stop::Boss { 25.0 } else { 19.0 }
}

pub(crate) fn show(app: &mut App) {
    cover(BASE);
    heading(app);
    let looked_at = map(app);
    let visiting = app.game.season.as_ref().is_some_and(|s| s.visit.is_some());
    if visiting {
        visit(app);
    } else {
        plan(app, looked_at);
    }
    if app.ui.button(
        Rect::new(32.0, 728.0, 180.0, 48.0),
        "Main menu",
        Look::Plain,
    ) || is_key_pressed(KeyCode::Escape)
    {
        app.go_to_menu();
    }
}

/// Coins as they are written everywhere: a coin and a number. `x` is the right edge.
pub(crate) fn purse(coins: u32, right: f32, y: f32) -> f32 {
    let text = coins.to_string();
    let left = right - text_width(&text, LARGE);
    draw_text(&text, left, y, LARGE, ACCENT);
    coin(vec2(left - 18.0, y - 9.0), 11.0);
    left - 30.0
}

pub(crate) fn coin(at: Vec2, r: f32) {
    disc(at.x, at.y, r, Color::from_hex(0xb58a24));
    disc(at.x, at.y, r * 0.86, ACCENT);
    ring(at.x, at.y, r * 0.55, r * 0.14, Color::from_hex(0xb58a24));
}

fn heading(app: &App) {
    let Some(season) = &app.game.season else {
        return;
    };
    let league = &LEAGUES[season.league];
    draw_text(league.name, 32.0, 66.0, TITLE, TEXT);
    let x = 32.0 + text_width(league.name, TITLE) + 16.0;
    draw_text(&format!("Season {}", season.number), x, 66.0, BODY, MUTED);
    let left = purse(app.career.coins, W - 32.0, 64.0);
    let replays = match season.replays {
        0 => "No replays left".to_owned(),
        1 => "1 replay left".to_owned(),
        n => format!("{n} replays left"),
    };
    draw_right(
        &replays,
        left - 20.0,
        63.0,
        BODY,
        if season.replays == 0 { BAD } else { SOFT },
    );
}

// ---- The map

// Dots from one place to another, leaving both free.
fn trail(from: Vec2, to: Vec2, clear: f32, color: Color) {
    let way = to - from;
    let (length, way) = (way.length(), way.normalize_or_zero());
    let mut far = clear;
    while far < length - clear + 2.0 {
        let p = from + way * far;
        disc(p.x, p.y, 2.3, color);
        far += 9.0;
    }
}

/// Draws all of it, and returns the option that is under the mouse, or else picked.
fn map(app: &mut App) -> usize {
    let App { ui, game, road, .. } = app;
    let Some(season) = &game.season else {
        return 0;
    };
    let cards = postcards();
    let now = season.at.min(season.route.len() - 1);
    for (n, card) in cards.iter().enumerate() {
        let place = ground_of(season.league, n);
        card.draw(place, 0.30);
        if season.at >= (n + 1) * STEPS {
            let result = game.results.get(n * 3 + 2);
            let score = result.map_or(String::new(), |[a, b]| format!(" {a}-{b}"));
            card.stamp(&format!("Won{score}"));
        }
        let name = Rect::new(card.middle.x - 180.0, card.middle.y + 96.0, 360.0, 48.0);
        let world = &WORLDS[place];
        ui.explain(name, || {
            Tip::list(world.name, vec![(world.rule.to_owned(), SOFT)])
        });
    }
    let taken = |step: usize| season.path.get(step).copied();
    let bright = fade(PAPER, 0.95);
    let dim = fade(PAPER, 0.32);
    // The way that was walked, the ways that are open, and a hint of what comes after.
    for step in 1..season.route.len() {
        if step % STEPS == 0 {
            continue;
        }
        for to in 0..season.route[step].len() {
            for from in 0..season.route[step - 1].len() {
                let walked = taken(step) == Some(to) && taken(step - 1) == Some(from);
                let open = step == now && taken(step - 1) == Some(from);
                let ahead = step > now;
                if walked || open || ahead {
                    let (a, b) = (
                        spot(&cards, season, step - 1, from),
                        spot(&cards, season, step, to),
                    );
                    trail(a, b, 27.0, if ahead { dim } else { bright });
                }
            }
        }
    }
    if road.picked.0 != season.at {
        road.picked = (season.at, 0);
    }
    let mut looked_at = road.picked.1;
    let mut chosen = None;
    let playing = season.visit.is_none();
    for (step, options) in season.route.iter().enumerate() {
        for (option, stop) in options.iter().enumerate() {
            let at = spot(&cards, season, step, option);
            let mut r = size(*stop);
            let open = step == season.at && playing;
            let mut looks = Looks::Ahead;
            if step < season.at {
                looks = if taken(step) == Some(option) {
                    Looks::Done
                } else {
                    Looks::Missed
                };
            }
            if open {
                let area = Rect::new(at.x - r - 4.0, at.y - r - 4.0, r * 2.0 + 8.0, r * 2.0 + 8.0);
                let hit = ui.press(area, Cue::Toggle);
                if hit.hover || hit.focus {
                    looked_at = option;
                    r += 2.0;
                }
                if hit.clicked {
                    chosen = Some(option);
                }
                looks = Looks::Open;
                if road.picked.1 == option {
                    ring(at.x, at.y, r + 6.0, 3.0, ACCENT);
                }
            } else {
                let area = Rect::new(at.x - r, at.y - r, r * 2.0, r * 2.0);
                ui.explain(area, || about(season, step / STEPS, *stop));
            }
            node(season.opponent_at(step / STEPS, *stop), *stop, at, r, looks);
        }
    }
    if let Some(option) = chosen {
        road.picked.1 = option;
    }
    // The bus waits next to the last stop, or at the edge of the first postcard.
    let stands = match season.at.checked_sub(1) {
        Some(step) if step % STEPS != STEPS - 1 || season.is_won() => {
            spot(&cards, season, step, season.path[step]) + vec2(0.0, 31.0)
        }
        _ => cards[season.ground()].at(0.10, 0.76),
    };
    let (from, to, left) = road.bus.get_or_insert((stands, stands, 0.0));
    if to.distance(stands) > 1.0 {
        (*from, *to, *left) = (*to, stands, 1.0);
    }
    *left = (*left - get_frame_time() / 0.9).max(0.0);
    let t = ease(1.0 - *left);
    let driving = *left > 0.0;
    let hop = if driving {
        (get_time() as f32 * 22.0).sin() * 1.2
    } else {
        0.0
    };
    bus(from.lerp(*to, t) + vec2(0.0, hop), to.x < from.x - 4.0);
    looked_at
}

#[derive(Clone, Copy, PartialEq)]
enum Looks {
    Done,
    Missed,
    Open,
    Ahead,
}

fn node(team: Option<usize>, stop: Stop, at: Vec2, r: f32, looks: Looks) {
    let (paper, light) = match looks {
        Looks::Open => (PAPER, 1.0),
        Looks::Done => (mix(PAPER, BASE, 0.12), 1.0),
        Looks::Ahead => (mix(PAPER, BASE, 0.45), 0.72),
        Looks::Missed => (mix(PAPER, BASE, 0.72), 0.3),
    };
    disc(at.x, at.y + 2.5, r + 1.0, fade(BLACK, 0.35));
    let derby = matches!(stop, Stop::Match { derby: true, .. });
    let rim = if derby {
        mix(BAD, BASE, 1.0 - light)
    } else {
        paper
    };
    disc(at.x, at.y, r, rim);
    disc(
        at.x,
        at.y,
        r - 3.0,
        if derby { paper } else { mix(paper, BASE, 0.06) },
    );
    sign(team, stop, at, r);
    if light < 1.0 {
        disc(at.x, at.y, r, fade(BASE, (1.0 - light) * 0.72));
    }
    if looks == Looks::Done {
        let badge = at + vec2(r * 0.74, -r * 0.74);
        disc(badge.x, badge.y, 8.5, BASE);
        disc(badge.x, badge.y, 7.0, GOOD);
        draw_line(
            badge.x - 3.5,
            badge.y,
            badge.x - 1.0,
            badge.y + 3.0,
            2.0,
            INK,
        );
        draw_line(
            badge.x - 1.0,
            badge.y + 3.0,
            badge.x + 4.0,
            badge.y - 3.0,
            2.0,
            INK,
        );
    }
}

/// What a stop is, as a small drawing on a paper disc of radius `r`.
fn sign(team: Option<usize>, stop: Stop, at: Vec2, r: f32) {
    let ink = Color::from_hex(0x39423c);
    match stop {
        Stop::Match { .. } | Stop::Boss => {
            if let Some(team) = team {
                draw_team_face(team, at + vec2(0.0, r * 0.06), r * 0.56);
            }
        }
        Stop::Training => placed(at, 0.0, Vec2::splat(r / 19.0), || {
            // A traffic cone, as on every training pitch.
            let orange = Color::from_hex(0xe07b2f);
            round_rect(Rect::new(-10.0, 6.0, 20.0, 4.0), 1.5, orange);
            draw_triangle(vec2(-7.0, 6.0), vec2(7.0, 6.0), vec2(0.0, -12.0), orange);
            let band = |y: f32, half: f32| {
                draw_rectangle(-half, y, half * 2.0, 3.4, PAPER);
            };
            band(-3.0, 3.3);
            band(2.0, 5.2);
        }),
        Stop::KitMan => placed(at, 0.0, Vec2::splat(r / 19.0), || {
            let shirt = home_color();
            draw_triangle(vec2(-6.0, -9.0), vec2(-13.0, -2.0), vec2(-8.0, 2.0), shirt);
            draw_triangle(vec2(6.0, -9.0), vec2(13.0, -2.0), vec2(8.0, 2.0), shirt);
            round_rect(Rect::new(-7.0, -9.0, 14.0, 19.0), 2.0, shirt);
            disc(0.0, -9.0, 3.4, PAPER);
        }),
        Stop::Physio => placed(at, 0.0, Vec2::splat(r / 19.0), || {
            let red = Color::from_hex(0xc8443c);
            round_rect(Rect::new(-3.4, -10.0, 6.8, 20.0), 1.5, red);
            round_rect(Rect::new(-10.0, -3.4, 20.0, 6.8), 1.5, red);
        }),
        Stop::Event(_) => draw_centered("?", at.x, at.y + r * 0.44, r * 1.35, ink),
    }
}

/// The team bus. `back` turns it round.
fn bus(at: Vec2, back: bool) {
    let way = if back { -1.0 } else { 1.0 };
    placed(at, 0.0, vec2(way, 1.0), || {
        let body = home_color();
        round_rect(Rect::new(-19.0, -8.0, 38.0, 17.0), 4.0, fade(BLACK, 0.35));
        round_rect(Rect::new(-19.0, -10.0, 38.0, 17.0), 4.0, PAPER);
        round_rect(Rect::new(-17.5, -8.5, 35.0, 14.0), 3.0, body);
        draw_rectangle(-17.5, 1.0, 35.0, 2.0, PAPER);
        for n in 0..4 {
            draw_rectangle(-15.0 + n as f32 * 7.0, -6.0, 5.4, 5.0, BASE);
        }
        draw_rectangle(12.8, -6.0, 4.0, 7.0, Color::from_hex(0xcfe9f2));
        for x in [-10.0, 10.0] {
            disc(x, 7.0, 4.0, BASE);
            disc(x, 7.0, 1.7, MUTED);
        }
    });
}

// ---- What waits there

fn name_of(team: Option<usize>, stop: Stop) -> String {
    let team = team.map_or("", |t| teams::team(t).name);
    match stop {
        Stop::Match { derby: true, .. } => format!("Derby: {team}"),
        Stop::Match { .. } | Stop::Boss => team.to_owned(),
        Stop::Training => "Extra training".to_owned(),
        Stop::KitMan => "The kit man".to_owned(),
        Stop::Physio => "The physio".to_owned(),
        Stop::Event(_) => "Something on the road".to_owned(),
    }
}

fn says(team: Option<usize>, stop: Stop) -> &'static str {
    match stop {
        Stop::Match { .. } | Stop::Boss => team.map_or("", |t| teams::team(t).detail),
        Stop::Training => {
            "Pick a player and one of three training cards. Those need no slot and always count."
        }
        Stop::KitMan => {
            "Sells three cards, each made to measure for one of your players. Coins you keep are worth something at the academy."
        }
        Stop::Physio => "Rids one player of a flaw for good. Whoever has none gets fitter instead.",
        Stop::Event(_) => "Nobody knows what. One of your players will have to deal with it.",
    }
}

fn about(season: &Season, ground: usize, stop: Stop) -> Tip {
    let team = season.opponent_at(ground, stop);
    let mut lines = vec![(says(team, stop).to_owned(), SOFT)];
    match stop {
        Stop::Boss => lines.push((
            format!("Owns {}.", WORLDS[ground_of(season.league, ground)].name),
            TEXT,
        )),
        Stop::Match { derby: true, .. } => {
            lines.push(("A derby: harder, and worth more.".to_owned(), TEXT))
        }
        _ => {}
    }
    Tip::list(&name_of(team, stop), lines)
}

fn prize(season: &Season, stop: Stop) -> String {
    let coins = season.pay(stop);
    match stop {
        Stop::Match { derby: true, .. } => {
            format!("Harder than usual. Worth {coins} coins and cards of quality 2 and up.")
        }
        Stop::Boss => format!("Worth {coins} coins and cards of quality 2 and up."),
        _ => format!("Worth {coins} coins and a card."),
    }
}

/// The road is clear: the picked option, your five, and the button that goes there.
fn plan(app: &mut App, option: usize) {
    let App { ui, game, .. } = app;
    let Some(season) = &game.season else {
        return;
    };
    let Some(stop) = season.options().get(option).copied() else {
        return;
    };
    panel(INFO);
    let (x, y) = (INFO.x + 24.0, INFO.y);
    let face = vec2(INFO.x + INFO.w - 86.0, y + 92.0);
    disc(face.x, face.y + 4.0, 62.0, fade(BLACK, 0.3));
    disc(face.x, face.y, 62.0, PAPER);
    disc(face.x, face.y, 56.0, mix(PAPER, BASE, 0.10));
    let foe = season.opponent(stop);
    sign(foe, stop, face, 58.0);
    let room = INFO.w - 200.0;
    let title = name_of(foe, stop);
    draw_text(&title, x, y + 44.0, fit(&title, room, 30.0), TEXT);
    let mut line = y + 72.0;
    if let Some(team) = foe.map(teams::team) {
        draw_text(team.style, x, line, BODY, team.color);
        let from = x + text_width(team.style, BODY) + 16.0;
        // Five footballs' worth of trouble.
        let threat = if stop == Stop::Boss { 5.0 } else { team.threat };
        for n in 0..5 {
            let on = (n as f32) + 0.5 <= threat;
            disc(
                from + n as f32 * 15.0,
                line - 6.5,
                5.0,
                if on { TEXT } else { HOVER },
            );
        }
        line += 30.0;
        line = paragraph(says(foe, stop), x, line, room, BODY, SOFT) + 4.0;
        for habit in team.habits {
            disc(x + 5.0, line - 6.0, 4.0, team.color);
            draw_text(habit, x + 20.0, line, 19.0, TEXT);
            line += 25.0;
        }
        draw_text(
            &prize(season, stop),
            x,
            INFO.y + INFO.h - 48.0,
            18.0,
            ACCENT,
        );
    } else {
        paragraph(says(foe, stop), x, line + 6.0, room, BODY, SOFT);
    }
    let world = &WORLDS[season.place()];
    let last = INFO.y + INFO.h - 20.0;
    let moody = match season.tilt {
        t if t > 0.005 => Some(("The next team has heard about you and will be harder", BAD)),
        t if t < -0.005 => Some((
            "The next team is not ready for you and will be easier",
            GOOD,
        )),
        _ => None,
    };
    match moody {
        Some((text, color)) => draw_text(text, x, last, 18.0, color),
        None => {
            let text = format!("{}: {}", world.name, world.rule);
            draw_text(&text, x, last, fit(&text, INFO.w - 48.0, 18.0), MUTED);
        }
    }
    five(ui, game);
    let label = match stop {
        Stop::Match { .. } | Stop::Boss => "To the team sheet",
        Stop::Event(_) => "See what it is",
        _ => "Go there",
    };
    if ui.button(BUTTON, label, Look::Primary) {
        season::choose(&mut app.game, option);
        let twice = app.career.academy.level(academy::PHYSIO) >= 2;
        let visit = app.game.season.as_mut().and_then(|s| s.visit.as_mut());
        if let Some(Visit::Physio { left }) = visit {
            *left += twice as u8;
        }
        app.ui.reset();
    }
}

/// Everything about somebody that fits in a bubble.
pub(crate) fn whole_player(p: &Player) -> Tip {
    let mut tip = tips::of_player(p);
    let list = |names: Vec<String>| names.join(", ");
    let traits = paths::born_with(p)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let mut cards: Vec<String> = paths::sorted(p)
        .into_iter()
        .map(|n| p.cards[n].title.to_owned())
        .collect();
    cards.extend(
        paths::training(p)
            .into_iter()
            .map(|(c, _)| c.title.to_owned()),
    );
    tip = tip.line(list(traits), ACCENT);
    tip.line(list(cards), TEXT)
}

fn five(ui: &mut Ui, game: &Game) {
    panel(FIVE);
    let x = FIVE.x + 20.0;
    draw_text(
        &game.team,
        x,
        FIVE.y + 38.0,
        fit(&game.team, 250.0, 24.0),
        TEXT,
    );
    let won = game.results.iter().filter(|[a, b]| a > b).count();
    let line = format!("{won} of {} won", game.length());
    draw_right(&line, FIVE.x + FIVE.w - 20.0, FIVE.y + 38.0, 18.0, SOFT);
    let step = (FIVE.w - 32.0) / 5.0;
    for (n, p) in game.players.iter().enumerate().take(5) {
        let middle = FIVE.x + 16.0 + step * (n as f32 + 0.5);
        let area = Rect::new(middle - step * 0.5, FIVE.y + 56.0, step, 168.0);
        if area.contains(ui.mouse) {
            round_rect(area, 10.0, RAISED);
        }
        draw_portrait(p, vec2(middle, FIVE.y + 106.0), 24.0);
        draw_centered(
            p.name,
            middle,
            FIVE.y + 166.0,
            fit(p.name, step - 8.0, 18.0),
            TEXT,
        );
        draw_role_badge(p.role, vec2(middle, FIVE.y + 186.0), 9.0);
        // A dot in the colour of its quality for every path.
        let paths = paths::sorted(p);
        let from = middle - (paths.len() as f32 - 1.0) * 6.0;
        for (k, card) in paths.into_iter().enumerate() {
            let color = quality_color(p.cards[card].quality);
            disc(from + k as f32 * 12.0, FIVE.y + 210.0, 4.0, color);
        }
        ui.explain(area, || whole_player(p));
    }
    let links = synergies::links(&game.players, Side::Home);
    let y = FIVE.y + FIVE.h - 24.0;
    if links.is_empty() {
        draw_text("No synergies yet", x, y, SMALL, MUTED);
        return;
    }
    draw_text("Synergies", x, y, SMALL, MUTED);
    let list = pause::named_links(&game.players, links);
    tips::names(ui, list, vec2(x + 84.0, y), FIVE.w - 124.0, (18.0, GOOD));
}

// ---- The stops

fn visit(app: &mut App) {
    panel(DESK);
    let Some(visit) = app.game.season.as_ref().and_then(|s| s.visit.clone()) else {
        return;
    };
    let done = match visit {
        Visit::Shop { wares, rolls } => shop(app, &wares, rolls),
        Visit::Physio { left } => physio(app, left),
        Visit::Event { n, who, outcome } => match outcome {
            Some((text, changes)) => happened(app, n, who, &text, &changes),
            None => event(app, n, who),
        },
    };
    if !done {
        return;
    }
    app.road.note.clear();
    if let Some(season) = &mut app.game.season {
        // Events move on as soon as somebody decided.
        if !matches!(season.visit, Some(Visit::Event { .. })) {
            season.go_on();
        }
        season.visit = None;
    }
    app.keep_season();
    app.ui.reset();
}

fn desk_title(title: &str, below: &str) {
    draw_text(title, DESK.x + 24.0, DESK.y + 42.0, 28.0, TEXT);
    draw_text(below, DESK.x + 24.0, DESK.y + 68.0, 18.0, SOFT);
}

fn shop(app: &mut App, wares: &[Ware], rolls: usize) -> bool {
    desk_title(
        "The kit man",
        "Everything is made to measure, so no swapping",
    );
    let coins = app.career.coins;
    let mut bought = None;
    for (n, ware) in wares.iter().enumerate() {
        let area = Rect::new(
            DESK.x + 24.0 + n as f32 * 394.0,
            DESK.y + 84.0,
            380.0,
            184.0,
        );
        round_rect(area, 12.0, RAISED);
        let card = &ware.card;
        let p = &app.game.players[ware.who];
        let reach = if ware.sold {
            paths::Reach::Open
        } else {
            paths::Reach::Owned
        };
        let at = vec2(area.x + 48.0, area.y + 52.0);
        paths::sticker(card, at, 29.0, reach);
        app.ui
            .explain(Rect::new(area.x, area.y, area.w, 130.0), || {
                tips::of_card(card)
            });
        let x = area.x + 94.0;
        let color = quality_color(card.quality);
        draw_text(
            card.title,
            x,
            area.y + 36.0,
            fit(card.title, 220.0, 22.0),
            color,
        );
        for pip in 0..card.quality {
            disc(x + 5.0 + pip as f32 * 13.0, area.y + 54.0, 4.0, color);
        }
        draw_portrait(p, vec2(area.x + area.w - 34.0, area.y + 38.0), 15.0);
        let whom = format!("For {}", p.name);
        draw_text(&whom, x + 74.0, area.y + 60.0, SMALL, SOFT);
        let detail = wrapped(card.detail, area.w - 32.0, SMALL);
        let more = detail.len() > 2;
        for (row, line) in detail.into_iter().take(2).enumerate() {
            let line = if more && row == 1 {
                format!("{line} ...")
            } else {
                line
            };
            let y = area.y + 100.0 + row as f32 * 21.0;
            draw_text(
                &line,
                area.x + 16.0,
                y,
                fit(&line, area.w - 32.0, SMALL),
                SOFT,
            );
        }
        let price = season::price(card);
        let look = match (ware.sold, price > coins) {
            (false, false) => Look::Plain,
            _ => Look::Disabled,
        };
        let label = match (ware.sold, price > coins) {
            (true, _) => "Sold".to_owned(),
            (_, true) => format!("{price} coins, too much for now"),
            _ => format!("Buy for {price}"),
        };
        let button = Rect::new(area.x + 12.0, area.y + area.h - 48.0, area.w - 24.0, 38.0);
        if app.ui.button(button, &label, look) {
            bought = Some(n);
        }
    }
    if wares.is_empty() {
        draw_text(
            "Sold out. It happens",
            DESK.x + 24.0,
            DESK.y + 120.0,
            BODY,
            SOFT,
        );
    }
    if let Some(n) = bought {
        let ware = &wares[n];
        app.career.coins -= season::price(&ware.card);
        upgrades::take(&mut app.game.players[ware.who], ware.card);
        if let Some(Visit::Shop { wares, .. }) =
            app.game.season.as_mut().and_then(|s| s.visit.as_mut())
        {
            wares[n].sold = true;
        }
        app.ui.cues.push(Cue::Card);
        app.keep_season();
    }
    let again = Rect::new(DESK.x + DESK.w - 264.0, DESK.y + 24.0, 240.0, 40.0);
    let look = if coins >= REROLL {
        Look::Plain
    } else {
        Look::Disabled
    };
    let label = format!("Other goods for {REROLL}");
    if app.ui.button(again, &label, look) {
        app.career.coins -= REROLL;
        let wares = season::stock(&app.game, app.game.picks, rolls + 1);
        if let Some(season) = &mut app.game.season {
            season.visit = Some(Visit::Shop {
                wares,
                rolls: rolls + 1,
            });
        }
        app.ui.cues.push(Cue::Deal);
        app.keep_season();
    }
    app.ui.button(BUTTON, "Back on the bus", Look::Primary)
}

fn physio(app: &mut App, left: u8) -> bool {
    let below = match (left, app.road.note.as_str()) {
        (0, note) => note.to_owned(),
        (_, "") => "Who gets the treatment?".to_owned(),
        (_, note) => format!("{note}. One more"),
    };
    desk_title("The physio", &below);
    let mut treated = None;
    let step = (DESK.w - 40.0) / 5.0;
    for (n, p) in app.game.players.iter().enumerate().take(5) {
        let area = Rect::new(
            DESK.x + 24.0 + n as f32 * step,
            DESK.y + 84.0,
            step - 8.0,
            184.0,
        );
        let mut on = false;
        if left > 0 {
            let hit = app.ui.press(area, Cue::Card);
            on = hit.hover || hit.focus;
            focus_ring(area, 12.0, hit);
            if hit.clicked {
                treated = Some(n);
            }
        }
        round_rect(area, 12.0, if on { HOVER } else { RAISED });
        let middle = area.x + area.w * 0.5;
        draw_portrait(p, vec2(middle, area.y + 50.0), 25.0);
        draw_centered(
            p.name,
            middle,
            area.y + 112.0,
            fit(p.name, area.w - 16.0, 22.0),
            TEXT,
        );
        let (first, second, color) = match season::treatment(p) {
            Some(flaw) => ("Would no longer be", TRAITS[flaw].name, BAD),
            None if p.keeper => ("Would get", "+1 Agility, +1 Reaction", GOOD),
            None => ("Would get", "+1 Stamina, +1 Physique", GOOD),
        };
        if left > 0 {
            draw_centered(first, middle, area.y + 138.0, SMALL, SOFT);
            draw_centered(
                second,
                middle,
                area.y + 160.0,
                fit(second, area.w - 16.0, 18.0),
                color,
            );
        }
        app.ui.explain(area, || match season::treatment(p) {
            Some(flaw) => tips::of_trait(flaw, p.role),
            None => whole_player(p),
        });
    }
    if let Some(n) = treated {
        app.road.note = season::treat(&mut app.game.players[n]);
        if let Some(Visit::Physio { left }) =
            app.game.season.as_mut().and_then(|s| s.visit.as_mut())
        {
            *left -= 1;
        }
        app.ui.cues.push(Cue::Evolve);
    }
    let label = if left > 0 {
        "No thanks, we are fine"
    } else {
        "Back on the bus"
    };
    let look = if left > 0 { Look::Plain } else { Look::Primary };
    app.ui.button(BUTTON, label, look)
}

// Whoever it is about, large, on the left.
fn protagonist(app: &mut App, who: usize) {
    let p = &app.game.players[who];
    let at = vec2(DESK.x + 96.0, DESK.y + 128.0);
    disc(at.x, at.y + 4.0, 62.0, fade(BLACK, 0.3));
    disc(at.x, at.y, 62.0, PAPER);
    disc(at.x, at.y, 56.0, mix(home_color(), BASE, 0.62));
    draw_portrait(p, at + vec2(0.0, 4.0), 32.0);
    draw_centered(p.name, at.x, DESK.y + 222.0, fit(p.name, 170.0, 22.0), TEXT);
    draw_centered(archetype(p.role).name, at.x, DESK.y + 246.0, SMALL, SOFT);
    app.ui
        .explain(Rect::new(at.x - 62.0, at.y - 62.0, 124.0, 124.0), || {
            whole_player(p)
        });
}

const STORY: f32 = DESK.x + 200.0;

fn event(app: &mut App, n: usize, who: usize) -> bool {
    let event = &EVENTS[n];
    protagonist(app, who);
    let name = app.game.players[who].name;
    draw_text(event.title, STORY, DESK.y + 48.0, 28.0, TEXT);
    let room = DESK.w - 232.0;
    paragraph(
        &events::told(event.text, name),
        STORY,
        DESK.y + 80.0,
        room,
        BODY,
        SOFT,
    );
    let mut chosen = None;
    let wide = (room - 16.0) * 0.5;
    for (n, choice) in event.choices.iter().enumerate() {
        let area = Rect::new(
            STORY + n as f32 * (wide + 16.0),
            DESK.y + 164.0,
            wide,
            100.0,
        );
        let affordable = choice.price <= app.career.coins;
        let hit = app.ui.press(area, Cue::Click);
        let on = affordable && (hit.hover || hit.focus);
        round_rect(area, 12.0, if on { HOVER } else { RAISED });
        focus_ring(area, 12.0, hit);
        let label = events::told(choice.label, name);
        let ink = if affordable { TEXT } else { MUTED };
        let x = area.x + 20.0;
        draw_text(
            &label,
            x,
            area.y + 42.0,
            fit(&label, wide - 40.0, 23.0),
            ink,
        );
        let p = &app.game.players[who];
        let odds = events::odds(choice, p);
        let line = match (choice.helps, odds) {
            (_, 100) => "Everybody knows how this ends".to_owned(),
            (Some(stat), odds) => format!("{odds}% to go well, thanks to {}", stat.name()),
            (None, odds) => format!("{odds}% to go well"),
        };
        draw_text(&line, x, area.y + 74.0, 18.0, SOFT);
        if choice.price > 0 {
            let color = if affordable { ACCENT } else { BAD };
            let right = area.x + area.w - 20.0;
            let text = choice.price.to_string();
            draw_right(&text, right, area.y + 75.0, BODY, color);
            coin(
                vec2(right - text_width(&text, BODY) - 14.0, area.y + 68.0),
                9.0,
            );
        }
        if hit.clicked {
            if affordable {
                chosen = Some(choice);
            } else {
                app.ui.cues.push(Cue::Deny);
            }
        }
    }
    let Some(choice) = chosen else {
        return false;
    };
    app.career.coins -= choice.price;
    let Some(season) = &app.game.season else {
        return false;
    };
    let luck = season.seed.stream("how it goes", season.at);
    let well = luck.gen_range(0, 100) < events::odds(choice, &app.game.players[who]);
    let outcome = if well { &choice.good } else { &choice.bad };
    let (coins, changes) = events::apply(&mut app.game, who, outcome.effects);
    app.career.coins = app.career.coins.saturating_add_signed(coins);
    if let Some(season) = &mut app.game.season {
        // Whoever closes the game now does not get to try again.
        season.go_on();
        season.visit = Some(Visit::Event {
            n,
            who,
            outcome: Some((events::told(outcome.text, name), changes)),
        });
    }
    app.ui
        .cues
        .push(if well { Cue::Evolve } else { Cue::Groan });
    app.ui.reset();
    app.keep_season();
    false
}

fn happened(app: &mut App, n: usize, who: usize, text: &str, changes: &[String]) -> bool {
    protagonist(app, who);
    draw_text(EVENTS[n].title, STORY, DESK.y + 48.0, 28.0, TEXT);
    let room = DESK.w - 232.0;
    let mut y = paragraph(text, STORY, DESK.y + 84.0, room, 22.0, SOFT) + 16.0;
    for line in changes {
        disc(STORY + 6.0, y - 7.0, 5.0, ACCENT);
        draw_text(line, STORY + 24.0, y, BODY, TEXT);
        y += 30.0;
    }
    if changes.is_empty() {
        draw_text("Nothing changes", STORY, y, BODY, MUTED);
    }
    app.ui.button(BUTTON, "Back on the bus", Look::Primary)
}

/// The trophy of a league, or its shadow for as long as nobody has won it.
pub(crate) fn trophy(league: usize, at: Vec2, height: f32, won: bool) {
    let tint = if won {
        WHITE
    } else {
        Color::new(0.32, 0.36, 0.34, 0.55)
    };
    draw_trophy(Some(league), at, height, tint);
}
