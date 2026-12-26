//! What the bubble says that pops up over a stat, a card, an ability or an archetype
//! while the mouse is on it.
use crate::abilities::{evolution, evolved_from};
use crate::gadget_art::left_of;
use crate::render::{quality_color, role_color, upgrade_color};
use crate::squad::archetype;
use crate::ui::draw_text;
use crate::ui::*;
use crate::upgrades::{Upgrade, card_of, title_of, upgrade_apply};
use crate::*;

/// The words in a bubble. `Ui::explain` shows it.
pub(crate) struct Tip {
    pub(crate) title: String,
    pub(crate) color: Color,
    /// Dots before the title: the quality of a card.
    pub(crate) pips: u8,
    /// To the right of the title.
    pub(crate) note: String,
    pub(crate) lines: Vec<(String, Color)>,
    /// How far something is, out of how much.
    pub(crate) progress: Option<(u32, u32)>,
}

impl Tip {
    fn new(title: &str, color: Color, note: &str) -> Self {
        Self {
            title: title.to_owned(),
            color,
            pips: 0,
            note: note.to_owned(),
            lines: Vec::new(),
            progress: None,
        }
    }

    /// A title over a plain list.
    pub(crate) fn list(title: &str, lines: Vec<(String, Color)>) -> Self {
        let tip = Tip::new(title, TEXT, "");
        Tip { lines, ..tip }
    }

    fn line(mut self, text: impl Into<String>, color: Color) -> Self {
        let text = text.into();
        if !text.is_empty() {
            self.lines.push((text, color));
        }
        self
    }
}

/// What a stat is good for.
pub(crate) fn meaning(stat: UpgradeStat, keeper: bool) -> &'static str {
    use UpgradeStat::*;
    match stat {
        Shot => "Shots are harder, land closer to where you aim and home in on goal more.",
        Composure => "Defenders close by throw off their aim less. With 10 not at all.",
        Dribble => "Pressure builds slower while they have the ball.",
        Speed => "How fast they run.",
        Stamina if keeper => "Gets back up sooner after a dive.",
        Stamina => "Sprinting costs less, so they can do it for longer.",
        Pass => "Passes are faster, land closer to where you aim and home in on teammates more.",
        Vision => "Picks out better passes when you are not playing them yourself.",
        Iq if keeper => "Sees trouble coming, and clears back passes sooner.",
        Iq => "Sprints at better moments, and slides at better ones.",
        Tackle => "Takes the ball at lower pressure, and slides reach further.",
        Physique => {
            "Harder to take the ball off, harder shots, and wins more headers. It does nothing for their aim."
        }
        Dive => "Dives go further and faster.",
        Hands => "Holds more shots instead of pushing them away.",
        Height => "A longer reach on every save, and jumps higher for high balls.",
        Agility => "Moves across the goal faster, and jumps a little higher.",
        Reaction => "Starts moving sooner after a shot.",
    }
}

/// A stat on its own, whoever has it.
pub(crate) fn about_stat(stat: UpgradeStat) -> Tip {
    use UpgradeStat::*;
    let keeper = matches!(stat, Dive | Hands | Height | Agility | Reaction);
    Tip::new(stat.name(), upgrade_color(stat), "1 to 10").line(meaning(stat, keeper), SOFT)
}

pub(crate) fn of_stat(p: &Player, stat: UpgradeStat) -> Tip {
    let mut now = p.stats;
    let mut start = archetype(p.role).stats;
    let (now, start) = (*now.get_mut(stat), *start.get_mut(stat));
    let tip = Tip::new(stat.name(), upgrade_color(stat), &format!("{now:.0} of 10"));
    let tip = tip.line(meaning(stat, p.keeper), SOFT);
    let stray = passing::stray_degrees(p, stat);
    let tip = match stray {
        Some(degrees) if degrees < 0.1 => tip.line("Theirs go exactly where you aim.", TEXT),
        Some(degrees) => {
            let line = format!("Theirs are off by {degrees:.1} degrees at most.");
            tip.line(line, TEXT)
        }
        None => tip,
    };
    match now - start {
        by if by > 0.05 => tip.line(format!("Up from {start:.0} at the start."), GOOD),
        by if by < -0.05 => tip.line(format!("Down from {start:.0} at the start."), BAD),
        _ => tip,
    }
}

/// A card nobody has to own. `of_ability` adds how somebody is getting on with it.
pub(crate) fn of_card(card: &Upgrade) -> Tip {
    let note = format!("Quality {}", card.quality);
    let mut tip = Tip::new(card.title, quality_color(card.quality), &note);
    tip.pips = card.quality;
    let tip = tip.line(card.detail, SOFT).line(card.drawback, BAD);
    let Some(ability) = card.ability else {
        return tip;
    };
    if let Some(next) = evolution(ability) {
        let line = format!("Turns into {}: {}.", title_of(next.into), next.task);
        return tip.line(line, quality_color(4));
    }
    match evolved_from(ability) {
        Some(from) => tip.line(format!("Grows out of {}.", title_of(from)), MUTED),
        None => tip,
    }
}

pub(crate) fn of_ability(p: &Player, ability: Ability) -> Tip {
    let mut tip = of_card(card_of(ability));
    if let Some(next) = evolution(ability) {
        if p.has(next.into) {
            tip.lines.pop();
            let line = format!("Has grown into {}.", title_of(next.into));
            tip = tip.line(line, quality_color(4));
        } else if p.side == Side::Home {
            let done = p.feats.iter().find(|(a, _)| *a == ability);
            let done = done.map_or(0, |(_, count)| (*count).min(next.feats));
            tip.progress = Some((done, next.feats));
            if done == next.feats {
                tip = tip.line("Done. Their next upgrade can be it.", TEXT);
            }
        }
    }
    match left_of(p, ability) {
        Some(left) => tip.line(format!("Right now: {left}."), TEXT),
        None => tip,
    }
}

pub(crate) fn of_role(role: PlayerRole) -> Tip {
    let kind = archetype(role);
    let tip = Tip::new(kind.name, role_color(role), kind.build());
    let tip = tip.line(kind.detail, SOFT);
    let tip = tip.line(format!("{}.", kind.trait_text), TEXT);
    let names: Vec<&str> = kind.favours.iter().map(|s| s.name()).collect();
    if names.is_empty() {
        return tip.line("Is dealt cards of every kind alike.", MUTED);
    }
    tip.line(format!("Dealt most: {}.", names.join(", ")), MUTED)
}

/// Every stat a card changes for this player, before and after.
pub(crate) fn changes(p: &Player, card: &Upgrade) -> Vec<(UpgradeStat, f32, f32)> {
    let mut with = p.clone();
    upgrade_apply(&mut with, *card);
    let before = render::stat_list(p);
    let after = render::stat_list(&with);
    let pairs = before.into_iter().zip(after);
    pairs
        .map(|((stat, _, a), (_, _, b))| (stat, a, b))
        .filter(|(_, a, b)| (a - b).abs() > 0.05)
        .collect()
}

/// Names in a row, each with its own bubble. They end with "and 3 more" when there is
/// no room, and that says what the rest is.
pub(crate) fn names(
    ui: &mut Ui,
    list: Vec<(String, Tip)>,
    at: Vec2,
    room: f32,
    look: (f32, Color),
) {
    let (size, color) = look;
    let mut x = at.x;
    let count = list.len();
    let mut left = list.into_iter().enumerate();
    while let Some((n, (name, tip))) = left.next() {
        let last = n + 1 == count;
        let text = if last { name } else { format!("{name}, ") };
        let width = text_width(&text, size);
        // Room for the note as well, unless this is the last one anyway.
        let need = if last { width } else { width + 90.0 };
        if x + need > at.x + room && n > 0 {
            let rest: Vec<String> = std::iter::once(text.trim_end_matches(", ").to_owned())
                .chain(left.map(|(_, (name, _))| name))
                .collect();
            let text = format!("and {} more", rest.len());
            let area = Rect::new(x, at.y - size, text_width(&text, size), size * 1.4);
            draw_text(&text, x, at.y, size, color);
            ui.explain(area, || {
                Tip::new("Also", TEXT, "").line(rest.join(", "), SOFT)
            });
            return;
        }
        let area = Rect::new(x, at.y - size, width, size * 1.4);
        let on = area.contains(ui.mouse);
        draw_text(&text, x, at.y, size, if on { TEXT } else { color });
        ui.explain(area, || tip);
        x += width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubbles_say_how_far_an_ability_is_and_what_a_card_changes() {
        let mut p = Game::new().players[0].clone();
        p.abilities.push(Ability::Knuckleball);
        p.feats.push((Ability::Knuckleball, 1));
        let tip = of_ability(&p, Ability::Knuckleball);
        assert_eq!(tip.progress, Some((1, 2)));
        assert!(tip.lines.iter().any(|(l, _)| l.contains("Chaos Ball")));
        p.abilities.push(Ability::ChaosBall);
        assert_eq!(of_ability(&p, Ability::Knuckleball).progress, None);
        for card in upgrades::CARDS.iter().filter(|c| c.quality == 1) {
            let game = Game::new();
            let p = &game.players[if card.keeper { 4 } else { 1 }];
            assert!(!changes(p, card).is_empty(), "{}", card.title);
        }
        // What they are now, and where they began.
        p.stats.shot = 10.0;
        let tip = of_stat(&p, UpgradeStat::Shot);
        assert!(tip.note.starts_with("10") && tip.lines.len() == 3);
    }
}
