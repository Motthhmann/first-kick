//! Upgrade cards: what they are, which of them count, and how they are dealt. The cards
//! themselves are in `cards.rs`.
//!
//! Quality 1 is training: it always counts and takes no room. Everything better grows along
//! a path, and a path takes one slot however far along it is. There are four slots for
//! passive paths and one for an active ability. Whatever does not fit rests on the bench.
use crate::cards::CARDS;
use crate::cosmetics::Cosmetic;
use crate::powers::Power;
use crate::rules::Rule;
use crate::*;
use macroquad::rand::RandGenerator;

#[derive(Clone, Copy)]
pub(crate) struct Upgrade {
    pub(crate) title: &'static str,
    pub(crate) detail: &'static str,
    pub(crate) drawback: &'static str,
    pub(crate) quality: u8,
    pub(crate) keeper: bool,
    /// Picks the card's colour, and which archetypes are dealt it most.
    pub(crate) stat: UpgradeStat,
    pub(crate) ability: Option<Ability>,
    /// What whoever takes it wears from then on.
    pub(crate) look: Cosmetic,
    pub(crate) apply: fn(&mut Player),
    pub(crate) rules: &'static [Rule],
    /// Only these classes are ever dealt it. Empty means anybody.
    pub(crate) only: &'static [PlayerRole],
    /// The cards that lead to this one.
    pub(crate) from: &'static [&'static str],
    /// Never dealt without one of the cards that lead to it.
    pub(crate) strict: bool,
    pub(crate) power: Option<Power>,
}

impl Upgrade {
    pub(crate) const fn after(self, from: &'static [&'static str]) -> Self {
        Self { from, ..self }
    }

    /// Like `after`, with no way to skip the cards before it.
    pub(crate) const fn grown_from(self, from: &'static [&'static str]) -> Self {
        Self {
            from,
            strict: true,
            ..self
        }
    }

    pub(crate) const fn only(self, only: &'static [PlayerRole]) -> Self {
        Self { only, ..self }
    }

    pub(crate) const fn but(self, drawback: &'static str) -> Self {
        Self { drawback, ..self }
    }

    pub(crate) const fn in_goal(self) -> Self {
        Self {
            keeper: true,
            ..self
        }
    }

    pub(crate) const fn does(self, ability: Ability) -> Self {
        Self {
            ability: Some(ability),
            ..self
        }
    }

    pub(crate) const fn with(self, apply: fn(&mut Player)) -> Self {
        Self { apply, ..self }
    }

    /// Whether it has to be reached through the card before it.
    pub(crate) fn needs_parent(&self) -> bool {
        self.strict || self.quality >= 4
    }

    pub(crate) fn suits(&self, p: &Player) -> bool {
        self.keeper == p.keeper
            && (self.only.is_empty() || p.understudy || self.only.contains(&p.role))
    }
}

pub(crate) fn by_title(title: &str) -> Option<&'static Upgrade> {
    CARDS.iter().find(|c| c.title == title)
}

/// The cards that this one can become.
pub(crate) fn next_steps(title: &str) -> impl Iterator<Item = &'static Upgrade> {
    CARDS.iter().filter(move |c| c.from.contains(&title))
}

thread_local! {
    static LOCKED: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Cards that still have to be earned. They are never dealt, and shown with a padlock.
pub(crate) fn lock(titles: Vec<&'static str>) {
    LOCKED.set(titles);
}

pub(crate) fn locked() -> Vec<&'static str> {
    LOCKED.with_borrow(Clone::clone)
}

pub(crate) fn is_locked(title: &str) -> bool {
    LOCKED.with_borrow(|l| l.contains(&title))
}

// ---- What counts

pub(crate) const PASSIVE_SLOTS: usize = 4;
pub(crate) const ACTIVE_SLOTS: usize = 1;

fn owns(p: &Player, title: &str) -> bool {
    p.cards.iter().any(|c| c.title == title)
}

/// The furthest card of every path a player is on, as positions among their cards.
pub(crate) fn tips(p: &Player) -> Vec<usize> {
    let grown = |c: &Upgrade| {
        let title = c.title;
        p.cards.iter().any(|o| o.from.contains(&title))
    };
    let cards = p.cards.iter().enumerate();
    cards
        .filter(|(_, c)| c.quality > 1 && !grown(c))
        .map(|(n, _)| n)
        .collect()
}

pub(crate) fn is_resting(p: &Player, n: usize) -> bool {
    p.bench.contains(&p.cards[n].title)
}

/// Paths in play that take a passive slot, and those that take the active one.
pub(crate) fn slots_used(p: &Player) -> (usize, usize) {
    let mut used = (0, 0);
    for n in tips(p) {
        if !is_resting(p, n) {
            match p.cards[n].power {
                Some(_) => used.1 += 1,
                None => used.0 += 1,
            }
        }
    }
    used
}

/// This card and everything owned that led to it.
pub(crate) fn path(p: &Player, tip: usize) -> Vec<usize> {
    let mut found = vec![tip];
    let mut at = 0;
    while at < found.len() {
        let from = p.cards[found[at]].from;
        for (n, c) in p.cards.iter().enumerate() {
            if from.contains(&c.title) && !found.contains(&n) {
                found.push(n);
            }
        }
        at += 1;
    }
    found
}

/// Every card that does something right now.
pub(crate) fn in_play(p: &Player) -> Vec<usize> {
    let mut on: Vec<usize> = (0..p.cards.len())
        .filter(|n| p.cards[*n].quality == 1)
        .collect();
    for tip in tips(p) {
        if !is_resting(p, tip) {
            on.extend(path(p, tip));
        }
    }
    on.sort();
    on.dedup();
    on
}

/// Works out from scratch what somebody is worth: who they are, their class, their traits
/// and the cards in play. Nothing a match adds survives it.
pub(crate) fn rebuild(p: &mut Player) {
    p.settle();
    let mut fresh = squad::fresh(p.person.clone(), p.role, p.number, p.side);
    // What the opponents of a stage have on top.
    for (stat, by) in &p.extra {
        let value = fresh.stats.get_mut(*stat);
        *value = (*value + by).clamp(1.0, 10.0);
    }
    for id in &p.person.traits {
        let t = &traits::TRAITS[*id];
        if traits::fits(t, p.keeper) {
            let strength = traits::strength(t, p.role);
            fresh.ledger.rules.push((t.rules, strength));
        }
    }
    let mut power = None;
    for n in in_play(p) {
        let card = p.cards[n];
        (card.apply)(&mut fresh);
        fresh.abilities.extend(card.ability);
        if !card.rules.is_empty() {
            fresh.ledger.rules.push((card.rules, 1.0));
        }
        // The furthest one along the path is the one on the key.
        let further = power.is_none_or(|(quality, _)| card.quality >= quality);
        if let Some(own) = card.power.filter(|_| further) {
            power = Some((card.quality, own));
        }
    }
    p.stats = fresh.stats;
    p.abilities = fresh.abilities;
    p.pass_curve = fresh.pass_curve;
    p.pass_speed = fresh.pass_speed;
    p.shot_curve = fresh.shot_curve;
    p.shot_power = fresh.shot_power;
    p.steady = fresh.steady;
    p.spring = fresh.spring;
    p.control = fresh.control;
    p.tackle_reach = fresh.tackle_reach;
    p.retention = fresh.retention;
    p.recovery = fresh.recovery;
    p.trickery = fresh.trickery;
    p.grip = fresh.grip;
    p.understudy = fresh.understudy;
    p.ledger.rules = fresh.ledger.rules;
    let power = power.map(|(_, power)| power);
    if p.power != power {
        p.power = power;
        p.power_wait = 0.0;
        p.power_left = 0.0;
    }
}

/// Gives somebody a card. Returns true if that is one path too many, and something rests
/// from now on: the weakest path that is not the new one.
pub(crate) fn take(p: &mut Player, card: Upgrade) -> bool {
    // A path that grows comes off the bench if there is room for it.
    p.bench.retain(|title| !card.from.contains(title));
    p.cards.push(card);
    let full = make_room(p, card.title);
    rebuild(p);
    full
}

fn make_room(p: &mut Player, keep: &str) -> bool {
    let mut full = false;
    loop {
        let (passive, active) = slots_used(p);
        let crowded = |n: &usize| match p.cards[*n].power {
            Some(_) => active > ACTIVE_SLOTS,
            None => passive > PASSIVE_SLOTS,
        };
        let out = tips(p)
            .into_iter()
            .filter(|n| !is_resting(p, *n) && crowded(n) && p.cards[*n].title != keep)
            .min_by_key(|n| p.cards[*n].quality);
        let Some(n) = out else {
            return full;
        };
        full = true;
        let title = p.cards[n].title;
        p.bench.push(title);
    }
}

/// Sends a path to the bench or gets it back. Without room, whatever was weakest of the
/// same kind goes out for it.
pub(crate) fn toggle(p: &mut Player, tip: usize) {
    let title = p.cards[tip].title;
    if is_resting(p, tip) {
        p.bench.retain(|t| *t != title);
        make_room(p, title);
    } else {
        p.bench.push(title);
    }
    rebuild(p);
}

/// Takes a card away again. Only testers can do this.
pub(crate) fn drop_card(p: &mut Player, n: usize) {
    p.cards.remove(n);
    p.outfit = Default::default();
    rebuild(p);
}

/// A card and everything on the shortest way to it, for opponents and testers.
pub(crate) fn grant(p: &mut Player, title: &str) {
    let Some(card) = by_title(title) else {
        return;
    };
    if card.quality > 1 && owns(p, title) {
        return;
    }
    if card.needs_parent() && !card.from.iter().any(|t| owns(p, t)) {
        // Prefers the way through this player's own class.
        let ways = card.from.iter().filter_map(|t| by_title(t));
        let way = ways.max_by_key(|c| (c.suits(p), c.quality));
        if let Some(way) = way {
            grant(p, way.title);
        }
    }
    take(p, *card);
}

// ---- Dealing

/// What the next three cards are for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Deal {
    #[default]
    Goal,
    Win,
    /// For beating somebody hard.
    Rich,
    /// Training cards only, between two matches of a season.
    Training,
}

impl Deal {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Deal::Goal => "goal",
            Deal::Win => "win",
            Deal::Rich => "rich",
            Deal::Training => "training",
        }
    }

    pub(crate) fn named(name: &str) -> Option<Self> {
        let all = [Deal::Goal, Deal::Win, Deal::Rich, Deal::Training];
        all.into_iter().find(|d| d.name() == name)
    }
}

/// Chance in a hundred that the next step of a path turns up, by its quality.
const NEXT_STEP: [u32; 6] = [0, 0, 34, 38, 30, 22];
/// Added for every deal in a row that brought no next step.
const PATIENCE: u32 = 9;
const MOST: u32 = 88;
// How often a card is one that only this class gets, and how often one it is good at.
const CLASS_PERCENT: u32 = 34;
const OWN_PERCENT: u32 = 38;

fn roll_quality(luck: &RandGenerator, deal: Deal) -> u8 {
    let (one, two) = match deal {
        Deal::Goal => (56, 91),
        Deal::Win => (24, 76),
        Deal::Rich => (0, 55),
        Deal::Training => return 1,
    };
    match luck.gen_range(0, 100) {
        n if n < one => 1,
        n if n < two => 2,
        _ => 3,
    }
}

/// A card from what this archetype is good at.
#[cfg(test)]
pub(crate) fn is_favoured(role: PlayerRole, card: &Upgrade) -> bool {
    card.only.contains(&role) || squad::archetype(role).favours.contains(&card.stat)
}

/// Whether somebody could be dealt this card at all.
pub(crate) fn could_get(p: &Player, card: &Upgrade, locked: &[&str]) -> bool {
    let known = !locked.contains(&card.title);
    let new = card.quality == 1 && !card.strict && card.title != cards::DRAGON_SHOES
        || !owns(p, card.title);
    let reachable = !card.needs_parent() || card.from.iter().any(|t| owns(p, t));
    known && new && reachable && card.suits(p)
}

/// The chance in a hundred that this next step is dealt.
pub(crate) fn step_chance(p: &Player, card: &Upgrade, deal: Deal) -> u32 {
    let base = NEXT_STEP[card.quality as usize] + PATIENCE * p.waited;
    let base = match deal {
        Deal::Goal => base,
        Deal::Win => base * 13 / 10,
        Deal::Rich => base * 16 / 10,
        Deal::Training => 0,
    };
    base.min(MOST)
}

// The next steps of the paths somebody is on, in any order.
fn next_in_line(luck: &RandGenerator, p: &Player, locked: &[&str]) -> Vec<&'static Upgrade> {
    let mut steps: Vec<&Upgrade> = CARDS
        .iter()
        .filter(|c| c.quality > 1 && c.from.iter().any(|t| owns(p, t)))
        .filter(|c| could_get(p, c, locked))
        .collect();
    shuffled(luck, &mut steps);
    steps
}

/// One of those, for whoever sells or finds it.
pub(crate) fn next_step(luck: &RandGenerator, p: &Player, locked: &[&str]) -> Option<Upgrade> {
    next_in_line(luck, p, locked).first().map(|c| **c)
}

/// A single card of this quality, or the best there is below it.
pub(crate) fn found(
    luck: &RandGenerator,
    p: &Player,
    quality: u8,
    locked: &[&str],
) -> Option<Upgrade> {
    (1..=quality).rev().find_map(|quality| {
        let mut pool: Vec<&Upgrade> = CARDS
            .iter()
            .filter(|c| c.quality == quality && could_get(p, c, locked))
            .collect();
        shuffled(luck, &mut pool);
        pool.first().map(|c| **c)
    })
}

fn shuffled<T>(luck: &RandGenerator, list: &mut [T]) {
    for n in (1..list.len()).rev() {
        list.swap(n, luck.gen_range(0, n + 1));
    }
}

fn roll_cards(luck: &RandGenerator, p: &Player, deal: Deal, locked: &[&str]) -> Vec<Upgrade> {
    // First come the next steps of the paths somebody is on already.
    let mut hand: Vec<Upgrade> = Vec::new();
    for card in next_in_line(luck, p, locked) {
        // One of the three is always something else.
        if hand.len() < 2 && luck.gen_range(0, 100) < step_chance(p, card, deal) {
            hand.push(*card);
        }
    }
    while hand.len() < 3 {
        let mut quality = roll_quality(luck, deal);
        loop {
            let pool: Vec<&Upgrade> = CARDS
                .iter()
                .filter(|c| c.quality == quality && could_get(p, c, locked))
                .filter(|c| hand.iter().all(|taken| taken.title != c.title))
                .collect();
            let part = |wanted: &dyn Fn(&Upgrade) -> bool| -> Vec<&Upgrade> {
                pool.iter().copied().filter(|c| wanted(c)).collect()
            };
            let class = part(&|c| !c.only.is_empty());
            let own = part(&|c| squad::archetype(p.role).favours.contains(&c.stat));
            let pick = match luck.gen_range(0, 100) {
                n if n < CLASS_PERCENT && !class.is_empty() => class,
                n if n < CLASS_PERCENT + OWN_PERCENT && !own.is_empty() => own,
                _ => pool,
            };
            if !pick.is_empty() {
                hand.push(*pick[luck.gen_range(0, pick.len())]);
                break;
            }
            // Nothing new left at this quality: offer one lower. Quality 1 never runs out.
            quality -= 1;
        }
    }
    shuffled(luck, &mut hand);
    hand
}

pub(crate) fn upgrade_target(game: &mut Game, target: usize) {
    game.pending_target = Some(target);
    // The same seed deals the same cards to the same place at the same moment.
    let luck = game.seed.stream("cards", game.picks * 5 + target);
    game.picks += 1;
    let p = &game.players[target];
    game.cards = roll_cards(&luck, p, game.deal, &game.locked);
    let step = |c: &Upgrade| c.quality > 1 && c.from.iter().any(|t| owns(p, t));
    let came = game.cards.iter().any(step);
    let more = CARDS
        .iter()
        .any(|c| step(c) && could_get(p, c, &game.locked));
    let p = &mut game.players[target];
    if game.deal != Deal::Training {
        p.waited = if came || !more { 0 } else { p.waited + 1 };
    }
    game.cue(Cue::Deal);
    game.phase = Phase::ChooseUpgrade;
}

/// The next team lines up, or in a season the road goes on.
pub(crate) fn next_match(game: &mut Game) {
    game.stage += 1;
    clear(game);
    if let Some(season) = &mut game.season {
        season.owed = None;
        game.phase = Phase::Route;
    }
}

/// The same team again, after losing to them.
pub(crate) fn same_match(game: &mut Game) {
    game.results.pop();
    clear(game);
    if let Some(season) = &mut game.season {
        season.again = false;
    }
}

// Everything about the match that is over goes.
pub(crate) fn clear(game: &mut Game) {
    wipe(game);
    teams::line_up(game);
    place_players(&mut game.players);
    game.phase = Phase::TeamSheet;
}

/// The same with both teams left as they are.
pub(crate) fn wipe(game: &mut Game) {
    game.deal = Deal::Goal;
    game.score = [0, 0];
    game.overtime = false;
    game.trailed = false;
    game.winner = None;
    game.ground = grounds::Ground::at(game.ground.place);
    game.stats = Default::default();
    game.last_goal = None;
    for p in &mut game.players {
        gadgets::fill(p);
        p.settle();
        p.snowball = 0.0;
        p.blood = 0.0;
        p.power_wait = 0.0;
        p.power_left = 0.0;
        p.record = Default::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::squad::ARCHETYPES;

    #[test]
    fn hands_never_repeat_cards_or_offer_what_is_owned_or_out_of_reach() {
        let mut game = Game::new();
        game.locked = vec!["Quickstep", "Phantom"];
        for target in [0, 1, 4] {
            for round in 0..200 {
                game.deal = [Deal::Goal, Deal::Win, Deal::Rich, Deal::Training][round % 4];
                upgrade_target(&mut game, target);
                let p = &game.players[target];
                assert_eq!(game.cards.len(), 3);
                for (i, card) in game.cards.iter().enumerate() {
                    assert!(card.keeper == p.keeper && card.suits(p), "{}", card.title);
                    assert!(!game.locked.contains(&card.title));
                    assert!(card.quality == 1 || !owns(p, card.title));
                    assert!(!card.needs_parent() || card.from.iter().any(|t| owns(p, t)));
                    assert!(game.cards[..i].iter().all(|c| c.title != card.title));
                }
                // Collect the best on the way, so the pools run dry.
                let best = *game.cards.iter().max_by_key(|c| c.quality).unwrap();
                take(&mut game.players[target], best);
                let (passive, active) = slots_used(&game.players[target]);
                assert!(passive <= PASSIVE_SLOTS && active <= ACTIVE_SLOTS);
            }
        }
    }

    #[test]
    fn the_next_step_of_a_path_comes_often_but_not_always() {
        let mut came = 0;
        for n in 0..600 {
            let mut game = Game::new();
            game.seed = seed::Seed::typed(&format!("STEP{n}")).unwrap();
            grant(&mut game.players[0], "Knuckleball");
            upgrade_target(&mut game, 0);
            came += game.cards.iter().any(|c| c.title == "Chaos Ball") as u32;
        }
        let share = came as f32 / 600.0;
        assert!((0.22..0.45).contains(&share), "{share}");
        // Whoever waits long enough gets it.
        let mut game = Game::new();
        grant(&mut game.players[0], "Knuckleball");
        game.players[0].waited = 9;
        let card = by_title("Chaos Ball").unwrap();
        assert_eq!(step_chance(&game.players[0], card, Deal::Goal), MOST);
    }

    #[test]
    fn a_path_takes_one_slot_and_what_does_not_fit_rests() {
        let mut game = Game::new();
        let p = &mut game.players[0];
        let plain = p.stats;
        grant(p, "First Time");
        grant(p, "Knuckleball");
        grant(p, "Chaos Ball");
        assert_eq!(slots_used(p), (1, 0));
        assert!(p.has(Ability::FirstTime) && p.has(Ability::ChaosBall));
        for title in ["Bank Shot", "Toe Poke", "Slipstream"] {
            grant(p, title);
        }
        assert_eq!(slots_used(p), (4, 0));
        // The fifth pushes out the weakest, never itself.
        assert!(take(p, *by_title("Counter Punch").unwrap()));
        assert_eq!((slots_used(p), p.bench.len()), ((4, 0), 1));
        assert!(p.has(Ability::CounterPunch) && p.has(Ability::ChaosBall));
        let resting = p.cards.iter().position(|c| p.bench.contains(&c.title));
        let title = p.cards[resting.unwrap()].title;
        assert!(!p.has(p.cards[resting.unwrap()].ability.unwrap()));
        toggle(p, resting.unwrap());
        assert!(!p.bench.contains(&title) && p.bench.len() == 1);
        // Nothing sticks to a player who loses it all.
        p.cards.clear();
        p.bench.clear();
        rebuild(p);
        assert!(p.abilities.is_empty() && p.power.is_none());
        assert_eq!(p.stats.field_list(), plain.field_list());
    }

    #[test]
    fn every_path_leads_upward_and_every_card_can_be_reached() {
        for card in CARDS {
            for from in card.from {
                let parent = by_title(from).unwrap_or_else(|| panic!("{from}?"));
                assert!(parent.quality < card.quality, "{from} -> {}", card.title);
                assert_eq!(parent.keeper, card.keeper, "{from} -> {}", card.title);
                // Whoever holds the first one may take the second.
                assert!(
                    card.only.is_empty()
                        || parent.only.is_empty()
                        || card.only.iter().any(|r| parent.only.contains(r)),
                    "{from} -> {}",
                    card.title
                );
                if parent.power.is_some() {
                    assert!(card.power.is_some(), "{} forgets its key", card.title);
                }
            }
            assert!(
                !card.needs_parent() || !card.from.is_empty(),
                "{}",
                card.title
            );
            assert!(card.quality == 1 || !card.from.is_empty(), "{}", card.title);
            assert!(card.power.is_none() || card.quality >= 3, "{}", card.title);
            assert!(card.only.iter().all(|r| r.is_keeper() == card.keeper));
            let same = CARDS.iter().filter(|c| c.title == card.title).count();
            assert_eq!(same, 1, "{}", card.title);
        }
    }

    #[test]
    fn every_class_has_cards_of_its_own_at_every_step() {
        for a in ARCHETYPES.iter().chain(&squad::KEEPERS) {
            let own = |quality: u8, active: bool| {
                CARDS
                    .iter()
                    .filter(|c| c.only == [a.role] && c.quality == quality)
                    .filter(|c| c.power.is_some() == active)
                    .count()
            };
            assert!(own(1, false) >= 1 && own(2, false) >= 1, "{}", a.name);
            assert!(own(3, false) >= 1 && own(3, true) >= 1, "{}", a.name);
            assert!(own(4, false) >= 1, "{}", a.name);
        }
    }

    #[test]
    fn archetypes_are_dealt_mostly_their_own_cards_but_not_only() {
        for a in &ARCHETYPES {
            let mut game = Game::new();
            game.players[0].role = a.role;
            let mut own = 0;
            for _ in 0..400 {
                upgrade_target(&mut game, 0);
                own += game.cards.iter().filter(|c| is_favoured(a.role, c)).count();
            }
            let share = own as f32 / 1200.0;
            assert!((0.50..0.90).contains(&share), "{}: {share}", a.name);
        }
    }

    #[test]
    fn the_next_match_starts_clean_against_the_next_team() {
        let mut game = Game::new();
        let strength = |game: &Game| game.skill[1].attack + game.players[9].stats.dive;
        let before = strength(&game);
        game.score = [3, 1];
        game.overtime = true;
        game.players[0].record.goals = 3;
        game.players[0].run.goals = 3;
        next_match(&mut game);
        assert!(game.stage == 2 && game.score == [0, 0] && !game.overtime);
        assert!(game.phase == Phase::TeamSheet && strength(&game) > before);
        assert!(game.players[0].record.goals == 0 && game.players[0].run.goals == 3);
        assert_eq!(game.players.len(), 10);
    }
}
