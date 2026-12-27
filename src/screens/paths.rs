//! Cards as they show up on screens: as stickers, on the path they belong to, and in rows.
use crate::render::{draw_full_figure, quality_color};
use crate::stage::{disc, ring};
use crate::tips::{self, Tip};
use crate::ui::draw_text;
use crate::ui::*;
use crate::upgrades::{self, Upgrade, by_title, is_locked, next_steps};
use crate::*;

/// How far somebody is along a path.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reach {
    Owned,
    /// Within reach, or on the way to something that is.
    Open,
    /// Needs unlocking first.
    Locked,
    /// Nobody is told what it is.
    Secret,
}

#[derive(Clone, Copy)]
pub(crate) struct Step {
    pub(crate) card: &'static Upgrade,
    /// From the left, and from the top.
    column: usize,
    row: f32,
    pub(crate) reach: Reach,
    /// The card all of this is about.
    pub(crate) here: bool,
}

fn suits(p: Option<&Player>, card: &Upgrade) -> bool {
    p.is_none_or(|p| card.suits(p))
}

fn reach_of(card: &Upgrade, p: Option<&Player>) -> Reach {
    let owns = |title: &str| p.is_some_and(|p| p.cards.iter().any(|c| c.title == title));
    if owns(card.title) {
        Reach::Owned
    } else if card.strict && !card.from.iter().any(|t| owns(t)) {
        Reach::Secret
    } else if is_locked(card.title) {
        Reach::Locked
    } else {
        Reach::Open
    }
}

// Everything a card can grow into, each on a row of its own if there is more than one way.
fn grow(card: &'static Upgrade, p: Option<&Player>, free: &mut f32, steps: &mut Vec<Step>) -> f32 {
    let mut rows = Vec::new();
    for next in next_steps(card.title).filter(|c| suits(p, c)) {
        if steps.iter().all(|s| s.card.title != next.title) {
            rows.push(grow(next, p, free, steps));
        }
    }
    let row = if rows.is_empty() {
        *free += 1.0;
        *free - 1.0
    } else {
        rows.iter().sum::<f32>() / rows.len() as f32
    };
    steps.push(Step {
        card,
        column: card.quality as usize - 1,
        row,
        reach: reach_of(card, p),
        here: false,
    });
    row
}

/// The path of a card: what leads to it and what it leads to. With a player, only what is
/// meant for them.
pub(crate) fn steps(title: &str, p: Option<&Player>) -> Vec<Step> {
    let mut steps = Vec::new();
    let Some(card) = by_title(title) else {
        return steps;
    };
    let middle = grow(card, p, &mut 0.0, &mut steps);
    if let Some(last) = steps.last_mut() {
        last.here = true;
        // Whoever is looking at it knows what it is.
        if last.reach == Reach::Secret {
            last.reach = Reach::Open;
        }
    }
    let mut level = vec![card];
    while !level.is_empty() {
        let mut before: Vec<&'static Upgrade> = Vec::new();
        for title in level.iter().flat_map(|c| c.from) {
            let known = before.iter().any(|c| c.title == *title)
                || steps.iter().any(|s| s.card.title == *title);
            before.extend(by_title(title).filter(|c| !known && suits(p, c)));
        }
        // The way they came, if they came any of these ways.
        if before.iter().any(|c| reach_of(c, p) == Reach::Owned) {
            before.retain(|c| reach_of(c, p) == Reach::Owned);
        }
        let half = (before.len().max(1) - 1) as f32 * 0.5;
        for (n, card) in before.iter().enumerate() {
            steps.push(Step {
                card,
                column: card.quality as usize - 1,
                row: middle + n as f32 - half,
                reach: reach_of(card, p),
                here: false,
            });
        }
        level = before;
    }
    let top = steps.iter().map(|s| s.row).fold(f32::MAX, f32::min);
    steps.iter_mut().for_each(|s| s.row -= top);
    steps
}

/// How many rows a path needs.
pub(crate) fn rows(steps: &[Step]) -> f32 {
    steps.iter().map(|s| s.row).fold(0.0, f32::max) + 1.0
}

/// A mannequin that wears nothing but this card.
fn model(card: &Upgrade) -> Player {
    let role = match (card.keeper, card.only.first()) {
        (_, Some(role)) => *role,
        (true, _) => PlayerRole::Keeper,
        _ => PlayerRole::Striker,
    };
    let mut p = Player::new("", 0, Side::Home, role, Stats::field());
    p.cards.push(*card);
    p
}

/// A card as a round sticker: whoever wears it, on the colour of its quality.
pub(crate) fn sticker(card: &Upgrade, at: Vec2, r: f32, reach: Reach) {
    let color = quality_color(card.quality);
    match reach {
        Reach::Owned => {
            disc(at.x, at.y + r * 0.10, r * 1.16, fade(BLACK, 0.35));
            disc(at.x, at.y, r * 1.15, PAPER);
            disc(at.x, at.y, r, pen::mix(color, BASE, 0.52));
            draw_full_figure(&model(card), at + vec2(0.0, r * 0.06), r * 0.46);
        }
        Reach::Open => {
            disc(at.x, at.y, r * 1.12, pen::mix(color, BASE, 0.45));
            disc(at.x, at.y, r, PANEL);
            draw_full_figure(&model(card), at + vec2(0.0, r * 0.06), r * 0.46);
            disc(at.x, at.y, r, fade(PANEL, 0.52));
        }
        Reach::Locked => {
            disc(at.x, at.y, r * 1.12, HOVER);
            disc(at.x, at.y, r, PANEL);
            padlock(at, r * 0.5);
        }
        Reach::Secret => {
            disc(at.x, at.y, r * 1.12, HOVER);
            disc(at.x, at.y, r, PANEL);
            draw_centered("?", at.x, at.y + r * 0.42, r * 1.25, MUTED);
        }
    }
}

pub(crate) fn padlock(at: Vec2, r: f32) {
    ring(at.x, at.y - r * 0.35, r * 0.52, r * 0.24, MUTED);
    round_rect(
        Rect::new(at.x - r * 0.8, at.y - r * 0.25, r * 1.6, r * 1.2),
        r * 0.25,
        MUTED,
    );
    disc(at.x, at.y + r * 0.30, r * 0.20, PANEL);
}

/// Draws a path. The stickers get smaller when it has many branches. Returns where each
/// of them is.
pub(crate) fn draw(steps: &[Step], area: Rect, most: f32) -> Vec<Rect> {
    let first = steps.iter().map(|s| s.column).min().unwrap_or(0);
    let last = steps.iter().map(|s| s.column).max().unwrap_or(0);
    let rows = rows(steps);
    let columns = (last - first) as f32;
    let r = most
        .min(area.h / rows / 2.45)
        .min(area.w / (columns + 1.0) / 2.5);
    let across = if columns > 0.0 {
        ((area.w - r * 2.4) / columns).min(r * 5.4)
    } else {
        0.0
    };
    let down = (area.h / rows).min(r * 2.75);
    let spot = |s: &Step| {
        vec2(
            area.x + r * 1.2 + (s.column - first) as f32 * across,
            area.y + area.h * 0.5 + (s.row - (rows - 1.0) * 0.5) * down,
        )
    };
    for to in steps {
        for from in steps {
            if !to.card.from.contains(&from.card.title) {
                continue;
            }
            let walked = from.reach == Reach::Owned && to.reach == Reach::Owned;
            let color = if walked {
                quality_color(to.card.quality)
            } else {
                HOVER
            };
            let wide = (r * 0.26).max(2.5);
            let (a, b) = (spot(from), spot(to));
            // Straight out, across and straight in, like the lines of a bracket.
            let middle = b.x - across * 0.5;
            draw_line(a.x, a.y, middle, a.y, wide, color);
            draw_line(middle, a.y, middle, b.y, wide, color);
            draw_line(middle, b.y, b.x, b.y, wide, color);
        }
    }
    steps
        .iter()
        .map(|s| {
            let at = spot(s);
            if s.here {
                ring(at.x, at.y, r * 1.42, (r * 0.16).max(2.0), ACCENT);
            }
            sticker(s.card, at, r, s.reach);
            Rect::new(at.x - r * 1.2, at.y - r * 1.2, r * 2.4, r * 2.4)
        })
        .collect()
}

/// The same with a bubble for every sticker.
pub(crate) fn show(ui: &mut Ui, p: Option<&Player>, steps: &[Step], area: Rect, most: f32) {
    let places = draw(steps, area, most);
    for (step, place) in steps.iter().zip(places) {
        ui.explain(place, || tips::of_step(step, p));
    }
}

/// The cards of a player as they matter on a screen: the paths in play with the active one
/// first, the training they did, and what rests.
pub(crate) fn sorted(p: &Player) -> Vec<usize> {
    let mut paths = upgrades::tips(p);
    paths.sort_by_key(|n| {
        let c = &p.cards[*n];
        let resting = upgrades::is_resting(p, *n);
        (resting, c.power.is_none(), 9 - c.quality, *n)
    });
    paths
}

pub(crate) const CHIP: f32 = 34.0;

/// A card with its name, 34 tall. Returns its width.
pub(crate) fn chip(ui: &mut Ui, p: &Player, n: usize, at: Vec2) -> f32 {
    let card = &p.cards[n];
    let resting = upgrades::is_resting(p, n);
    let key = if card.power.is_some() { 26.0 } else { 0.0 };
    let width = 46.0 + text_width(card.title, 18.0) + key;
    let area = Rect::new(at.x, at.y, width, CHIP);
    let on = area.contains(ui.mouse);
    round_rect(area, CHIP * 0.5, if on { HOVER } else { RAISED });
    let color = if resting {
        MUTED
    } else {
        quality_color(card.quality)
    };
    let reach = if resting { Reach::Open } else { Reach::Owned };
    sticker(card, vec2(at.x + 18.0, at.y + 17.0), 12.0, reach);
    draw_text(card.title, at.x + 36.0, at.y + 23.0, 18.0, color);
    if card.power.is_some() {
        small_key("F", vec2(at.x + width - 18.0, at.y + 17.0), 9.0, !resting);
    }
    ui.explain(area, || tips::of_owned(p, n));
    width
}

/// A letter on a key.
pub(crate) fn small_key(letter: &str, at: Vec2, r: f32, lit: bool) {
    let (fill, ink) = if lit { (ACCENT, INK) } else { (HOVER, SOFT) };
    round_rect(
        Rect::new(at.x - r, at.y - r, r * 2.0, r * 2.0),
        r * 0.45,
        fill,
    );
    draw_centered(letter, at.x, at.y + r * 0.62, r * 1.8, ink);
}

/// All cards of somebody in rows of chips, then their training. Returns where it ends.
pub(crate) fn chips(ui: &mut Ui, p: &Player, area: Rect) -> f32 {
    let (mut x, mut y) = (area.x, area.y);
    for n in sorted(p) {
        let card = &p.cards[n];
        let width =
            46.0 + text_width(card.title, 18.0) + if card.power.is_some() { 26.0 } else { 0.0 };
        if x + width > area.x + area.w && x > area.x {
            x = area.x;
            y += CHIP + 6.0;
        }
        x += chip(ui, p, n, vec2(x, y)) + 6.0;
    }
    let trained = training(p);
    if trained.is_empty() {
        return if x > area.x { y + CHIP } else { y };
    }
    let start = if x > area.x {
        y + CHIP + 20.0
    } else {
        y + 16.0
    };
    let list = trained
        .into_iter()
        .map(|(card, count)| {
            let name = if count > 1 {
                format!("{} x{count}", card.title)
            } else {
                card.title.to_owned()
            };
            (name, tips::of_card(card))
        })
        .collect();
    tips::names(ui, list, vec2(area.x, start), area.w, (SMALL, MUTED));
    start + 6.0
}

/// Quality 1 cards that are not part of a path yet, and how many of each.
pub(crate) fn training(p: &Player) -> Vec<(&Upgrade, u32)> {
    let mut found: Vec<(&Upgrade, u32)> = Vec::new();
    for card in p.cards.iter().filter(|c| c.quality == 1) {
        match found.iter_mut().find(|(c, _)| c.title == card.title) {
            Some((_, count)) => *count += 1,
            None => found.push((card, 1)),
        }
    }
    found
}

/// The traits somebody was born with, by name.
pub(crate) fn born_with(p: &Player) -> Vec<(String, Tip)> {
    let traits = p.person.traits.iter();
    traits
        .map(|id| {
            (
                traits::TRAITS[*id].name.to_owned(),
                tips::of_trait(*id, p.role),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_show_where_a_card_comes_from_and_what_it_becomes() {
        let mut p = Game::new().players[2].clone();
        assert_eq!(p.role, PlayerRole::Winger);
        upgrades::grant(&mut p, "Byline");
        let list = steps("Byline", Some(&p));
        let named = |title: &str| list.iter().find(|s| s.card.title == title);
        assert!(named("Byline").is_some_and(|s| s.here && s.reach == Reach::Owned));
        for later in ["Wings", "Archangel", "Seraph", "Turbo"] {
            assert!(
                named(later).is_some_and(|s| s.reach == Reach::Open),
                "{later}"
            );
        }
        assert_eq!(rows(&list), 2.0);
        // Somebody who can never get there is not told about it.
        let striker = &Game::new().players[0];
        assert!(
            steps("Quickstep", Some(striker))
                .iter()
                .all(|s| s.card.title != "Byline")
        );
        // The dragons stay a secret until somebody is one step away.
        let secret = steps("Dragon Shoes", None);
        assert_eq!(secret.len(), 6);
        assert_eq!(
            secret.iter().filter(|s| s.reach == Reach::Secret).count(),
            5
        );
        for card in cards::CARDS {
            let list = steps(card.title, None);
            assert!(
                rows(&list) <= 9.0,
                "{} has {} rows",
                card.title,
                rows(&list)
            );
            assert_eq!(list.iter().filter(|s| s.here).count(), 1);
        }
    }
}
