//! The help pages: keys, how a match works, the classes, the cards and the seasons.
use crate::app::App;
use crate::cards::CARDS;
use crate::menu::frame;
use crate::render::{draw_portrait, draw_role_badge, quality_color, role_color, upgrade_color};
use crate::squad::{ARCHETYPES, KEEPERS};
use crate::stage::fit;
use crate::ui::draw_text;
use crate::ui::*;
use crate::*;

pub(crate) fn help(app: &mut App) {
    let leave = frame(&mut app.ui, "Help");
    let pages = ["Controls", "Playing", "Players", "Cards", "Seasons"];
    let tabs = Rect::new(W - 48.0 - 640.0, 52.0, 640.0, 44.0);
    if let Some(page) = app.ui.choice(tabs, &pages, app.help_page) {
        app.help_page = page;
    }
    match app.help_page {
        0 => controls_page(),
        1 => playing_page(&app.game),
        2 => players_page(&mut app.ui),
        3 => cards_page(&mut app.ui, &mut app.shelf),
        _ => seasons_page(),
    }
    if leave {
        app.open(app.back);
    }
}

// A heading with rows of keys and what they do.
fn key_group(title: &str, x: f32, y: f32, rows: &[(&[&str], &str)]) {
    const WIDTH: f32 = 584.0;
    let area = Rect::new(x, y, WIDTH, 58.0 + rows.len() as f32 * 37.0);
    panel(area);
    draw_text(title, x + 20.0, y + 34.0, 22.0, TEXT);
    for (n, (keys, action)) in rows.iter().enumerate() {
        let top = y + 48.0 + n as f32 * 37.0;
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
        116.0,
        &[
            (&["Left click"], "Hold to aim, let go to kick"),
            (&["at goal"], "Shoots, harder the longer you hold"),
            (&["elsewhere"], "Passes to that spot or teammate"),
            (&["Space"], "Hold while aiming to kick it high"),
            (&["Q"], "Sends a teammate running to the mouse"),
            (&["Right click"], "Skill move toward the mouse"),
            (&["Shift", "Right click"], "Knock it ahead and race for it"),
        ],
    );
    key_group(
        "A teammate has the ball",
        48.0,
        449.0,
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
        116.0,
        &[
            (&["Right click"], "Hold, then let go to slide"),
            (&["E"], "Switch to the closest player to the ball"),
            (&["V"], "Switch by closest to ball or mouse"),
        ],
    );
    key_group(
        "Any time",
        648.0,
        301.0,
        &[
            (&["F"], "Use an ability, if a card gave you one"),
            (&["Left click"], "Hold under a high ball to head it"),
            (&["W", "A", "S", "D"], "Move"),
            (&["Shift"], "Sprint, while the ring round you lasts"),
            (&["Z", "X"], "Change formation"),
            (&["P", "Esc"], "Pause, and look at everybody's cards"),
            (&["F3"], "Team statistics"),
        ],
    );
    let line = "You only control the player with the yellow ring. Point at anyone to see what they can do.";
    paragraph(line, 668.0, 660.0, 540.0, 19.0, SOFT);
}

// A panel with a heading and a list.
fn block(x: f32, y: f32, w: f32, h: f32, title: &str, lines: &[&str]) {
    panel(Rect::new(x, y, w, h));
    draw_text(title, x + 20.0, y + 36.0, 22.0, TEXT);
    let mut at = y + 68.0;
    for line in lines {
        draw_circle(x + 26.0, at - 6.0, 3.0, MUTED);
        at = paragraph(line, x + 42.0, at, w - 64.0, 19.0, SOFT) + 5.0;
    }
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
    block(
        48.0,
        440.0,
        584.0,
        264.0,
        "With the ball",
        &[
            "The ball leaves somewhere in the cone round your aim. More Shot or Pass makes it narrower, and pressure makes it wider.",
            "High shots go over defenders, and sometimes over the bar. A high ball can be headed once its trail turns yellow.",
            "Hard shots burn, fine passes turn blue, strong slides red.",
            "You can pass back to your keeper. They clear it by themselves, but they can be tackled.",
        ],
    );
    block(
        648.0,
        124.0,
        584.0,
        284.0,
        "Your teammates",
        &[
            "They make runs, call each other forward and give the ball straight back for a one-two. Pass and keep moving.",
            "Good traits change what they do. Somebody who feeds the top scorer looks for them first.",
            "They press F by themselves when it helps. You can turn that off in the settings.",
            "The other teams do all of this too, and better every match. How well is up to the difficulty.",
        ],
    );
    block(
        648.0,
        424.0,
        584.0,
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
    let area = Rect::new(48.0, 116.0, 1184.0, 484.0);
    panel(area);
    draw_text("Classes", 68.0, 152.0, 22.0, TEXT);
    let line = "Everybody is born with stats and traits of their own. A class adds to some and takes from others.";
    draw_text(line, 160.0, 152.0, 19.0, SOFT);
    for (n, kind) in ARCHETYPES.iter().chain(&KEEPERS).enumerate() {
        // Ten in two columns, and the keepers below them.
        let (column, row) = if n < 10 {
            (n / 5, n % 5)
        } else {
            ((n - 10) / 2, 5 + n % 2)
        };
        let x = 68.0 + column as f32 * 584.0;
        let y = 170.0 + row as f32 * 60.0;
        rule(x, y, 560.0);
        draw_role_badge(kind.role, vec2(x + 18.0, y + 31.0), 14.0);
        draw_text(kind.name, x + 48.0, y + 28.0, 22.0, role_color(kind.role));
        draw_text(kind.build(), x + 48.0, y + 50.0, SMALL, MUTED);
        draw_text(kind.detail, x + 158.0, y + 27.0, 18.0, SOFT);
        let open = squad::is_open(kind.role);
        let line = if open {
            kind.trait_text.to_owned()
        } else {
            format!("Locked. {}", squad::how_to_open(kind.role))
        };
        draw_text(
            &line,
            x + 158.0,
            y + 50.0,
            SMALL,
            if open { MUTED } else { ACCENT },
        );
    }
    let area = Rect::new(48.0, 612.0, 1184.0, 104.0);
    panel(area);
    draw_text("Stats", 68.0, 640.0, 20.0, TEXT);
    draw_text("Traits", 68.0, 702.0, 20.0, TEXT);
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
        let y = 640.0 + row as f32 * 30.0;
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
    let line = "Gifts help, flaws do not, and quirks do both. Some come out half as strong again in the right class.";
    draw_text(line, 200.0, 702.0, 18.0, SOFT);
}

fn cards_page(ui: &mut Ui, shelf: &mut usize) {
    // A path as it looks everywhere, with somebody a good way along it.
    let area = Rect::new(48.0, 116.0, 460.0, 236.0);
    panel(area);
    draw_text("A path", 68.0, 152.0, 22.0, TEXT);
    draw_right("Point at a sticker", 488.0, 151.0, SMALL, MUTED);
    let mut example = Game::new().players.swap_remove(0);
    for title in ["Knuckleball", "Chaos Ball"] {
        upgrades::grant(&mut example, title);
    }
    let steps = paths::steps("Chaos Ball", Some(&example));
    paths::show(
        ui,
        Some(&example),
        &steps,
        Rect::new(72.0, 172.0, 412.0, 160.0),
        27.0,
    );
    block(
        524.0,
        116.0,
        708.0,
        236.0,
        "How they work",
        &[
            "Quality 1 is training. It needs no slot and always counts.",
            "A path takes one slot, however far along it is. There are four, and one more for an ability on F.",
            "The next step of a path turns up more than anything else, and more the longer you wait. You can start at 2 or 3, but 4 needs its 3, and 5 needs its 4.",
            "Some cards work better with a card a teammate has. That is a synergy.",
        ],
    );
    // Every card there is, one quality at a time.
    let area = Rect::new(48.0, 364.0, 1184.0, 352.0);
    panel(area);
    draw_text("Every card", 68.0, 402.0, 22.0, TEXT);
    let locked = CARDS
        .iter()
        .filter(|c| upgrades::is_locked(c.title))
        .count();
    let line = format!("{} in all, {locked} still locked", CARDS.len());
    draw_text(&line, 190.0, 401.0, 18.0, MUTED);
    let tabs = Rect::new(732.0, 376.0, 480.0, 40.0);
    let names = ["1", "2", "3", "4", "5", "Goal"];
    if let Some(picked) = ui.choice(tabs, &names, *shelf) {
        *shelf = picked;
    }
    let mut cards: Vec<&upgrades::Upgrade> = CARDS
        .iter()
        .filter(|c| {
            if *shelf == 5 {
                c.keeper
            } else {
                !c.keeper && c.quality as usize == *shelf + 1
            }
        })
        .collect();
    cards.sort_by_key(|c| (c.quality, c.title));
    const ROWS: usize = 11;
    let columns = cards.len().div_ceil(ROWS).max(5);
    let step = 1150.0 / columns as f32;
    for (n, card) in cards.iter().enumerate() {
        let x = 68.0 + (n / ROWS) as f32 * step;
        let y = 446.0 + (n % ROWS) as f32 * 25.0;
        let area = Rect::new(x - 8.0, y - 18.0, step - 8.0, 25.0);
        if area.contains(ui.mouse) {
            round_rect(area, 6.0, HOVER);
        }
        let shut = upgrades::is_locked(card.title);
        let secret = card.quality == 1 && shut || card.strict;
        let color = if shut || secret {
            MUTED
        } else {
            quality_color(card.quality)
        };
        if shut || secret {
            paths::padlock(vec2(x + 5.0, y - 6.0), 6.0);
        } else {
            draw_circle(x + 5.0, y - 6.0, 4.0, color);
        }
        let title = if secret { "A secret" } else { card.title };
        draw_text(title, x + 17.0, y, fit(title, step - 34.0, 18.0), color);
        if secret {
            continue;
        }
        ui.explain(area, || {
            let tip = tips::of_card(card);
            match unlocks::task_for(card.title).filter(|_| shut) {
                Some(task) => tip.line(format!("Locked. {}.", task.text), ACCENT),
                None => tip,
            }
        });
    }
}

fn seasons_page() {
    block(
        48.0,
        124.0,
        584.0,
        286.0,
        "A season",
        &[
            "Three grounds, each with a pitch that has ideas of its own. Two visitors there, then whoever owns the place.",
            "Between matches you choose where the bus goes: training, the kit man, the physio, or something nobody expected.",
            "Derbies and owners are harder. They pay more and always bring cards of quality 2 and up.",
            "One lost match can be played again. The next one sends you home.",
        ],
    );
    block(
        648.0,
        124.0,
        584.0,
        286.0,
        "The academy",
        &[
            "Everybody gets to play one season. Then they retire, or stay as a coach for three more.",
            "Coaches raise somebody new every season, who gets some of what they were good at and some of their traits.",
            "New faces turn up at the trial. The first two cost nothing.",
            "Coins from the matches make the buildings better.",
        ],
    );
    block(
        48.0,
        426.0,
        584.0,
        278.0,
        "The Moth Cup",
        &[
            "Eight matches against eight of sixteen teams. Win them all, the final last. One defeat ends the run.",
            "Five people nobody has heard of, and three chances to swap one before it begins.",
            "Goals earn a card. So does winning, with better odds.",
        ],
    );
    block(
        648.0,
        426.0,
        584.0,
        278.0,
        "The album and seeds",
        &[
            "Most of the better cards and some classes are locked at first. The album says what opens them.",
            "What you do counts in the cup and in the leagues.",
            "The seed decides the road, opponents, names and cards. Type one on the team sheet to play the same again.",
        ],
    );
}
