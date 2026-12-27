//! What the bubble says that pops up over a stat, a card, a trait or an archetype while
//! the mouse is on it.
use crate::gadget_art::left_of;
use crate::paths::{self, Reach, Step};
use crate::render::{quality_color, role_color, stat_list, upgrade_color};
use crate::squad::archetype;
use crate::ui::draw_text;
use crate::ui::*;
use crate::upgrades::Upgrade;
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
    /// The path a card is on, drawn below the lines.
    pub(crate) steps: Vec<Step>,
}

impl Tip {
    fn new(title: &str, color: Color, note: &str) -> Self {
        Self {
            title: title.to_owned(),
            color,
            pips: 0,
            note: note.to_owned(),
            lines: Vec::new(),
            steps: Vec::new(),
        }
    }

    /// A title over a plain list.
    pub(crate) fn list(title: &str, lines: Vec<(String, Color)>) -> Self {
        let tip = Tip::new(title, TEXT, "");
        Tip { lines, ..tip }
    }

    pub(crate) fn line(mut self, text: impl Into<String>, color: Color) -> Self {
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

/// A card nobody has to own. `of_owned` adds how somebody is getting on with it.
pub(crate) fn of_card(card: &Upgrade) -> Tip {
    about_card(card, None)
}

/// "Wingers", or "Wingers and Tricksters".
fn plural(roles: &[PlayerRole]) -> String {
    let names: Vec<String> = roles
        .iter()
        .map(|r| format!("{}s", archetype(*r).name))
        .collect();
    names.join(" and ")
}

/// "This, That or Something".
fn either(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

/// What the key does, for a card that has one.
pub(crate) fn on_the_key(card: &Upgrade) -> String {
    match card.power {
        Some(power) => format!(
            "Press F. Ready again after {:.0} seconds.",
            power.recharge()
        ),
        None => String::new(),
    }
}

fn about_card(card: &Upgrade, p: Option<&Player>) -> Tip {
    let note = format!("Quality {}", card.quality);
    let mut tip = Tip::new(card.title, quality_color(card.quality), &note);
    tip.pips = card.quality;
    let mut tip = tip
        .line(card.detail, SOFT)
        .line(card.drawback, BAD)
        .line(on_the_key(card), TEXT);
    if !card.only.is_empty() {
        tip = tip.line(format!("Only for {}.", plural(card.only)), MUTED);
    }
    for (other, synergy) in synergies::wanted_by(card) {
        let text = format!("{} with a teammate's {other}.", synergy.name);
        tip = tip.line(text, GOOD);
    }
    let steps = paths::steps(card.title, p);
    let next = steps
        .iter()
        .filter(|s| s.card.from.contains(&card.title) && s.reach != Reach::Owned);
    let (hidden, known): (Vec<&Step>, Vec<&Step>) = next.partition(|s| s.reach == Reach::Secret);
    let names: Vec<&str> = known.iter().map(|s| s.card.title).collect();
    if names.len() > 3 {
        tip = tip.line(format!("Can become {} other cards.", names.len()), MUTED);
    } else if !names.is_empty() {
        tip = tip.line(format!("Can become {}.", either(&names)), MUTED);
    } else if !hidden.is_empty() {
        tip = tip.line("There is something about them.", MUTED);
    }
    if steps.len() > 1 {
        tip.steps = steps;
    }
    tip
}

/// The card somebody owns at this position.
pub(crate) fn of_owned(p: &Player, n: usize) -> Tip {
    let card = &p.cards[n];
    let mut tip = about_card(card, Some(p));
    if upgrades::is_resting(p, n) {
        tip = tip.line("Resting. It does nothing until it has a slot.", ACCENT);
    }
    match card.ability.and_then(|ability| left_of(p, ability)) {
        Some(left) => tip.line(format!("Right now: {left}."), TEXT),
        None => tip,
    }
}

/// A step of a path that somebody is on, or could be.
pub(crate) fn of_step(step: &Step, p: Option<&Player>) -> Tip {
    match step.reach {
        Reach::Secret => Tip::new("?", MUTED, "").line("Nobody has told you about this one.", SOFT),
        Reach::Locked => {
            let note = format!("Quality {}", step.card.quality);
            let tip = Tip::new(step.card.title, quality_color(step.card.quality), &note);
            tip.line(step.card.detail, SOFT)
                .line("Not unlocked yet. The album says how.", ACCENT)
        }
        _ => {
            let mut tip = about_card(step.card, p);
            // The path is on the screen already.
            tip.steps.clear();
            tip
        }
    }
}

/// A trait, for somebody of this class.
pub(crate) fn of_trait(id: traits::TraitId, role: PlayerRole) -> Tip {
    use traits::Kind;
    let t = &traits::TRAITS[id];
    let (color, note) = match t.kind {
        Kind::Gift => (GOOD, "Born with it"),
        Kind::Quirk => (ACCENT, "Good and bad"),
        Kind::Flaw => (BAD, "Born with it"),
    };
    let tip = Tip::new(t.name, color, note).line(t.detail, SOFT);
    if !traits::fits(t, role.is_keeper()) {
        let line = if role.is_keeper() {
            "Does nothing in goal."
        } else {
            "Only does something in goal."
        };
        return tip.line(line, MUTED);
    }
    if traits::strength(t, role) > 1.0 {
        let line = format!("Counts half as much again for {}.", plural(&[role]));
        return tip.line(line, TEXT);
    }
    if t.suits.is_empty() {
        return tip;
    }
    tip.line(format!("Comes out most in {}.", plural(t.suits)), MUTED)
}

pub(crate) fn of_link(link: &synergies::Link, who: [&str; 2]) -> Tip {
    let [a, b] = who;
    let [first, second] = link.synergy.cards;
    Tip::new(link.synergy.name, GOOD, "Synergy")
        .line(link.synergy.detail, SOFT)
        .line(format!("{a}: {first}. {b}: {second}."), TEXT)
}

/// Everything somebody is worth right now.
pub(crate) fn of_player(p: &Player) -> Tip {
    let mut tip = Tip::new(p.name, role_color(p.role), archetype(p.role).name);
    for pair in stat_list(p).chunks(2) {
        let texts: Vec<String> = pair
            .iter()
            .map(|(_, name, value)| format!("{name} {value:.0}"))
            .collect();
        tip = tip.line(texts.join(",  "), SOFT);
    }
    tip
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
    upgrades::take(&mut with, *card);
    let mut p = p.clone();
    p.settle();
    let before = render::stat_list(&p);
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
    fn bubbles_say_what_a_card_becomes_and_what_it_changes() {
        let mut p = Game::new().players[0].clone();
        upgrades::grant(&mut p, "Knuckleball");
        let says = |tip: &Tip, what: &str| tip.lines.iter().any(|(l, _)| l.contains(what));
        let tip = of_owned(&p, p.cards.len() - 1);
        assert!(says(&tip, "Chaos Ball") && tip.steps.len() > 2);
        upgrades::grant(&mut p, "Chaos Ball");
        assert!(!says(&of_owned(&p, 0), "Can become"));
        p.bench.push("Chaos Ball");
        assert!(says(&of_owned(&p, p.cards.len() - 1), "Resting"));
        assert!(says(
            &of_card(upgrades::by_title("Blink").unwrap()),
            "Press F"
        ));
        assert!(says(
            &of_card(upgrades::by_title("Dragon Shoes").unwrap()),
            "something"
        ));
        let mut game = Game::new();
        for card in cards::CARDS.iter().filter(|c| c.quality == 1) {
            let p = &mut game.players[if card.keeper { 4 } else { 1 }];
            let one_way = changes(p, card).is_empty() && card.title != cards::DRAGON_SHOES;
            // Anything that is not a stat is written on the card.
            assert!(!one_way || !card.detail.is_empty(), "{}", card.title);
        }
        for (id, _) in traits::TRAITS.iter().enumerate() {
            assert!(!of_trait(id, PlayerRole::Winger).lines.is_empty());
        }
        // What they are now, and where they began.
        p.stats.shot = 10.0;
        let tip = of_stat(&p, UpgradeStat::Shot);
        assert!(tip.note.starts_with("10") && tip.lines.len() == 3);
    }
}
