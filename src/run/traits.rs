//! Who somebody is before a class or a card makes anything of them: the stats they were
//! born with, and one or two traits. Traits change what a player can do and what goes on
//! in their head. Some of them come out more in the classes they suit.
use crate::mind::Mind;
use crate::rules::{Event, Gain, Rule, To, When, me, rule};
use crate::*;
use PlayerRole as R;
use UpgradeStat as S;
use macroquad::rand::RandGenerator;
use std::ops::Range;

/// How a trait counts when people compare players.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Gift,
    /// Good and bad at once.
    Quirk,
    Flaw,
}

pub(crate) struct Trait {
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    pub(crate) kind: Kind,
    /// Classes that bring it out: it counts half as much again there.
    pub(crate) suits: &'static [PlayerRole],
    pub(crate) rules: &'static [Rule],
    lean: fn(&mut Mind),
    /// Only makes sense in goal, or only outside it.
    pub(crate) place: Place,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Place {
    Anywhere,
    Field,
    Goal,
}

/// How strongly a trait counts for somebody in a class that suits it.
pub(crate) const AT_HOME: f32 = 1.5;

const fn stat(stat: UpgradeStat, by: f32) -> (Gain, f32) {
    (Gain::Stat(stat), by)
}

const fn born(
    name: &'static str,
    detail: &'static str,
    kind: Kind,
    suits: &'static [PlayerRole],
    rules: &'static [Rule],
    lean: fn(&mut Mind),
) -> Trait {
    Trait {
        name,
        detail,
        kind,
        suits,
        rules,
        lean,
        place: Place::Field,
    }
}

const fn anywhere(t: Trait) -> Trait {
    Trait {
        place: Place::Anywhere,
        ..t
    }
}

const fn in_goal(t: Trait) -> Trait {
    Trait {
        place: Place::Goal,
        ..t
    }
}

const NOTHING: fn(&mut Mind) = |_| {};

pub(crate) const TRAITS: &[Trait] = &[
    // How they think.
    born(
        "Provider",
        "Always looks for the best finisher. Whoever they find gets +1.5 Shot for 3 seconds.",
        Kind::Gift,
        &[R::Playmaker, R::Winger],
        &[rule(
            When::After(Event::Pass, 3.0),
            To::Found,
            &[stat(S::Shot, 1.5)],
        )],
        |m| {
            m.provide += 0.8;
            m.pass += 0.03;
        },
    ),
    born(
        "Golden Left",
        "Loves a cross. +1 Pass out wide, and passes bend.",
        Kind::Gift,
        &[R::Winger, R::Playmaker],
        &[
            me(When::Wide, &[stat(S::Pass, 1.0)]),
            me(When::Always, &[(Gain::Bend, 12.0)]),
        ],
        |m| m.cross += 0.8,
    ),
    anywhere(born(
        "Loudmouth",
        "Tells everybody where to run. Teammates nearby get +0.7 Speed.",
        Kind::Gift,
        &[R::Sweeper, R::Playmaker, R::Keeper, R::Rover],
        &[rule(When::Always, To::Near(230.0), &[stat(S::Speed, 0.7)])],
        |m| m.lead += 0.9,
    )),
    born(
        "Show-off",
        "Takes on anybody. Beating one gives +1.5 Dribble and Shot for 3 seconds.",
        Kind::Gift,
        &[R::Trickster, R::Winger],
        &[me(
            When::After(Event::Beat, 3.0),
            &[stat(S::Dribble, 1.5), stat(S::Shot, 1.5)],
        )],
        |m| {
            m.dribble += 0.5;
            m.pass -= 0.03;
        },
    ),
    born(
        "Pass and Move",
        "Never stands still after a pass: +2 Speed for 2 seconds.",
        Kind::Gift,
        &[R::Engine, R::Playmaker, R::Poacher],
        &[me(When::After(Event::Pass, 2.0), &[stat(S::Speed, 2.0)])],
        |m| {
            m.one_two += 0.7;
            m.runs += 0.2;
        },
    ),
    born(
        "Goal Hungry",
        "Near goal +1.5 Shot. Nobody else gets a look-in.",
        Kind::Quirk,
        &[R::Striker, R::Poacher],
        &[
            me(When::NearGoal, &[stat(S::Shot, 1.5)]),
            me(When::Always, &[stat(S::Pass, -1.0)]),
        ],
        |m| {
            m.shoot += 0.4;
            m.pass -= 0.08;
            m.runs += 0.3;
        },
    ),
    born(
        "Always Offside",
        "Lives on the last defender. +1.5 Speed in the other half, -1 Tackle.",
        Kind::Quirk,
        &[R::Poacher, R::Striker],
        &[
            me(When::TheirHalf, &[stat(S::Speed, 1.5)]),
            me(When::Always, &[stat(S::Tackle, -1.0)]),
        ],
        |m| m.runs += 0.7,
    ),
    born(
        "Hot Head",
        "Every tackle gives +0.6 Tackle for the match, up to 3 times. -1 Composure.",
        Kind::Quirk,
        &[R::Enforcer, R::Anchor],
        &[
            me(When::Each(Event::Tackle, 3), &[stat(S::Tackle, 0.6)]),
            me(When::Always, &[stat(S::Composure, -1.0)]),
        ],
        |m| m.lunge += 0.6,
    ),
    // When things are going one way or the other.
    anywhere(born(
        "Ice Cold",
        "+3 Composure as soon as somebody presses them.",
        Kind::Gift,
        &[R::Poacher, R::Sniper, R::Sweeper],
        &[me(When::Pressed, &[stat(S::Composure, 3.0)])],
        NOTHING,
    )),
    born(
        "Big Game Player",
        "The last minute gives +1 Shot, Dribble and Tackle.",
        Kind::Gift,
        &[R::Striker, R::Anchor],
        &[me(
            When::Late,
            &[
                stat(S::Shot, 1.0),
                stat(S::Dribble, 1.0),
                stat(S::Tackle, 1.0),
            ],
        )],
        |m| m.shoot += 0.1,
    ),
    born(
        "Early Bird",
        "+1.5 Speed and Tackle for 45 seconds, then -0.5 Speed near the end.",
        Kind::Quirk,
        &[R::Engine, R::Winger],
        &[
            me(When::Early, &[stat(S::Speed, 1.5), stat(S::Tackle, 1.5)]),
            me(When::Late, &[stat(S::Speed, -0.5)]),
        ],
        NOTHING,
    ),
    born(
        "Slow Starter",
        "-1 Speed at first. +1.5 Speed and Dribble in the last minute.",
        Kind::Quirk,
        &[R::Trickster, R::Sniper],
        &[
            me(When::Early, &[stat(S::Speed, -1.0)]),
            me(When::Late, &[stat(S::Speed, 1.5), stat(S::Dribble, 1.5)]),
        ],
        NOTHING,
    ),
    born(
        "Bears a Grudge",
        "After losing the ball, +3 Tackle and +1.5 Speed for 4 seconds.",
        Kind::Gift,
        &[R::Enforcer, R::Striker, R::Trickster],
        &[me(
            When::After(Event::Lost, 4.0),
            &[stat(S::Tackle, 3.0), stat(S::Speed, 1.5)],
        )],
        |m| m.lunge += 0.3,
    ),
    born(
        "Never Beaten",
        "While behind, the whole team gets +0.6 Speed and Shot.",
        Kind::Gift,
        &[R::Playmaker, R::Anchor, R::Striker],
        &[
            rule(
                When::Behind,
                To::Mates,
                &[stat(S::Speed, 0.6), stat(S::Shot, 0.6)],
            ),
            me(When::Behind, &[stat(S::Speed, 0.6), stat(S::Shot, 0.6)]),
        ],
        |m| m.lead += 0.2,
    ),
    born(
        "Poser",
        "Every goal gives +0.8 Shot and Dribble, up to 3 times. -1 Tackle.",
        Kind::Quirk,
        &[R::Striker, R::Trickster],
        &[
            me(
                When::Each(Event::Goal, 3),
                &[stat(S::Shot, 0.8), stat(S::Dribble, 0.8)],
            ),
            me(When::Always, &[stat(S::Tackle, -1.0)]),
        ],
        |m| m.dribble += 0.2,
    ),
    // Where they are.
    born(
        "Homebird",
        "+1.5 Tackle and IQ in their own half, -0.5 Dribble in the other one.",
        Kind::Gift,
        &[R::Anchor, R::Sweeper],
        &[
            me(When::OwnHalf, &[stat(S::Tackle, 1.5), stat(S::Iq, 1.5)]),
            me(When::TheirHalf, &[stat(S::Dribble, -0.5)]),
        ],
        |m| m.runs -= 0.3,
    ),
    born(
        "Lone Wolf",
        "+1.5 Dribble and Speed with no teammate near.",
        Kind::Gift,
        &[R::Winger, R::Trickster, R::Sniper],
        &[me(
            When::Alone,
            &[stat(S::Dribble, 1.5), stat(S::Speed, 1.5)],
        )],
        |m| {
            m.dribble += 0.2;
            m.one_two -= 0.3;
        },
    ),
    born(
        "Good Company",
        "+1 Pass and Tackle with a teammate near.",
        Kind::Gift,
        &[R::Engine, R::Playmaker, R::Sweeper],
        &[me(
            When::Together,
            &[stat(S::Pass, 1.0), stat(S::Tackle, 1.0)],
        )],
        |m| {
            m.one_two += 0.3;
            m.pass += 0.02;
        },
    ),
    born(
        "Eagle Eye",
        "+1.5 Shot from far out, and tries it more often.",
        Kind::Gift,
        &[R::Sniper, R::Sweeper],
        &[me(When::FarOut, &[stat(S::Shot, 1.5)])],
        |m| m.shoot += 0.5,
    ),
    // Legs and lungs.
    anywhere(born(
        "Iron Lungs",
        "Gets their breath back a third faster.",
        Kind::Gift,
        &[R::Engine, R::Winger, R::Acrobat],
        &[me(When::Always, &[(Gain::Breath, 0.33)])],
        |m| m.runs += 0.1,
    )),
    born(
        "Sprinter",
        "+1.5 Speed while fresh, -1.5 when tired.",
        Kind::Quirk,
        &[R::Winger, R::Poacher],
        &[
            me(When::Fresh, &[stat(S::Speed, 1.5)]),
            me(When::Tired, &[stat(S::Speed, -1.5)]),
        ],
        NOTHING,
    ),
    born(
        "Hard as Nails",
        "+1.5 Physique, and slides reach further.",
        Kind::Gift,
        &[R::Enforcer, R::Anchor],
        &[me(
            When::Always,
            &[stat(S::Physique, 1.5), (Gain::Reach, 4.0)],
        )],
        |m| m.lunge += 0.3,
    ),
    anywhere(born(
        "Beanpole",
        "Wins headers. Runs like a deckchair: -0.7 Speed.",
        Kind::Quirk,
        &[R::Striker, R::Enforcer, R::Keeper, R::Wall],
        &[me(
            When::Always,
            &[
                (Gain::Spring, 0.7),
                stat(S::Height, 2.0),
                stat(S::Speed, -0.7),
            ],
        )],
        NOTHING,
    )),
    anywhere(born(
        "Old Head",
        "+2 IQ and +1 Vision. The knees are gone: -1 Speed.",
        Kind::Quirk,
        &[R::Sweeper, R::Playmaker, R::Keeper],
        &[me(
            When::Always,
            &[stat(S::Iq, 2.0), stat(S::Vision, 1.0), stat(S::Speed, -1.0)],
        )],
        |m| m.lead += 0.3,
    )),
    born(
        "Street Footballer",
        "Skill moves cost a quarter less. +1 Dribble, -1 Tackle.",
        Kind::Quirk,
        &[R::Trickster, R::Winger],
        &[me(
            When::Always,
            &[
                (Gain::Tricks, 0.25),
                stat(S::Dribble, 1.0),
                stat(S::Tackle, -1.0),
            ],
        )],
        |m| m.dribble += 0.3,
    ),
    // Things to live with.
    born(
        "Stage Fright",
        "-2 Composure under pressure, but +1 Shot and Pass when left alone.",
        Kind::Flaw,
        &[R::Sniper],
        &[
            me(When::Pressed, &[stat(S::Composure, -2.0)]),
            me(When::Free, &[stat(S::Shot, 1.0), stat(S::Pass, 1.0)]),
        ],
        NOTHING,
    ),
    born(
        "Two Left Feet",
        "-1 Dribble. Hits the ball harder than they mean to.",
        Kind::Flaw,
        &[R::Enforcer],
        &[me(
            When::Always,
            &[stat(S::Dribble, -1.0), (Gain::Power, 0.25)],
        )],
        |m| m.dribble -= 0.2,
    ),
    born(
        "Daydreamer",
        "-1.5 IQ. Finds passes nobody else thinks of: +1.5 Vision.",
        Kind::Flaw,
        &[R::Playmaker, R::Trickster],
        &[me(When::Always, &[stat(S::Iq, -1.5), stat(S::Vision, 1.5)])],
        |m| m.pass += 0.02,
    ),
    // In goal.
    in_goal(born(
        "Glue Hands",
        "+1.5 Hands. The ball sticks.",
        Kind::Gift,
        &[R::Keeper, R::Wall],
        &[me(When::Always, &[stat(S::Hands, 1.5)])],
        NOTHING,
    )),
    in_goal(born(
        "Unbeaten",
        "+1.5 Reaction and Dive until somebody scores.",
        Kind::Gift,
        &[R::Keeper, R::Acrobat],
        &[me(
            When::CleanSheet,
            &[stat(S::Reaction, 1.5), stat(S::Dive, 1.5)],
        )],
        NOTHING,
    )),
    in_goal(born(
        "On a Roll",
        "Every save gives +0.4 Reaction and Dive, up to 5 times.",
        Kind::Gift,
        &[R::Acrobat, R::Wall],
        &[me(
            When::Each(Event::Save, 5),
            &[stat(S::Reaction, 0.4), stat(S::Dive, 0.4)],
        )],
        NOTHING,
    )),
    in_goal(born(
        "Butterfingers",
        "-2 Hands, but +1.5 Agility and Dive.",
        Kind::Flaw,
        &[R::Acrobat],
        &[me(
            When::Always,
            &[
                stat(S::Hands, -2.0),
                stat(S::Agility, 1.5),
                stat(S::Dive, 1.5),
            ],
        )],
        NOTHING,
    )),
];

pub(crate) type TraitId = usize;

pub(crate) fn by_name(name: &str) -> Option<TraitId> {
    TRAITS.iter().position(|t| t.name == name)
}

/// What the traits of a player do to what goes on in their head.
pub(crate) fn lean(p: &Player, mind: &mut Mind) {
    for id in &p.person.traits {
        let t = &TRAITS[*id];
        if fits(t, p.keeper) {
            (t.lean)(mind);
        }
    }
}

/// Whether a trait does anything for somebody who plays there.
pub(crate) fn fits(t: &Trait, keeper: bool) -> bool {
    match t.place {
        Place::Anywhere => true,
        Place::Field => !keeper,
        Place::Goal => keeper,
    }
}

pub(crate) fn strength(t: &Trait, role: PlayerRole) -> f32 {
    if t.suits.contains(&role) {
        AT_HOME
    } else {
        1.0
    }
}

// ---- What they were born with

/// The stats every class makes use of, in the order `Person::born` keeps them.
pub(crate) const NATURE: [UpgradeStat; 15] = [
    S::Shot,
    S::Composure,
    S::Dribble,
    S::Speed,
    S::Stamina,
    S::Pass,
    S::Vision,
    S::Iq,
    S::Tackle,
    S::Physique,
    S::Dive,
    S::Hands,
    S::Height,
    S::Agility,
    S::Reaction,
];
/// Somebody completely average. The ten for the field add up to 45, the five for the
/// goal to 15.
pub(crate) const AVERAGE: [i8; 15] = [5, 4, 5, 5, 5, 4, 4, 4, 5, 4, 3, 3, 3, 3, 3];
const LOWEST: i8 = 1;
pub(crate) const HIGHEST: i8 = 8;

/// Somebody with a name, stats of their own and a trait or two. No two are alike.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Person {
    pub(crate) name: &'static str,
    /// In the order of `NATURE`.
    pub(crate) born: [i8; 15],
    pub(crate) traits: Vec<TraitId>,
}

impl Person {
    /// Average at everything, for tests and for opponents, whose class says it all.
    pub(crate) fn plain(name: &'static str) -> Self {
        Self {
            name,
            born: AVERAGE,
            traits: Vec::new(),
        }
    }

    /// Somebody off the street. Everyone has the same number of points, and `talent`
    /// more. Where they are is the luck of the draw.
    pub(crate) fn random(stream: &RandGenerator, name: &'static str, talent: i8) -> Self {
        let mut born = AVERAGE;
        // Take from one, give to another.
        for (range, times) in [(0..10, 9), (10..15, 4)] {
            for _ in 0..times {
                let from = stream.gen_range(range.start, range.end);
                let to = stream.gen_range(range.start, range.end);
                if from != to && born[from] > LOWEST + 1 && born[to] < HIGHEST - 1 {
                    born[from] -= 1;
                    born[to] += 1;
                }
            }
        }
        let mut person = Self {
            name,
            born,
            traits: Vec::new(),
        };
        for _ in 0..talent.max(0) {
            person.grow(stream);
        }
        person.traits.push(draw(stream, &[]));
        if stream.gen_range(0, 100) < SECOND_TRAIT_PERCENT {
            let second = draw(stream, &person.traits);
            person.traits.push(second);
        }
        person
    }

    /// One more point somewhere.
    pub(crate) fn grow(&mut self, stream: &RandGenerator) {
        let at = stream.gen_range(0, 10);
        self.born[at] = (self.born[at] + 1).min(HIGHEST);
        let at = stream.gen_range(10, 15);
        if stream.gen_range(0, 2) == 0 {
            self.born[at] = (self.born[at] + 1).min(HIGHEST);
        }
    }

    /// More, or less, of one thing for good. False if there is no room for it.
    pub(crate) fn raise(&mut self, stat: UpgradeStat, by: i8) -> bool {
        let Some(at) = NATURE.iter().position(|s| *s == stat) else {
            return false;
        };
        let before = self.born[at];
        self.born[at] = (before + by).clamp(LOWEST, HIGHEST);
        self.born[at] != before
    }

    /// Gives or takes points here and there until a part of them adds up to `total`.
    pub(crate) fn settle_on(&mut self, stream: &RandGenerator, part: Range<usize>, total: i32) {
        let sum = |p: &Self| -> i32 { p.born[part.clone()].iter().map(|v| *v as i32).sum() };
        for _ in 0..500 {
            let off = total - sum(self);
            if off == 0 {
                return;
            }
            let at = stream.gen_range(part.start, part.end);
            self.born[at] = (self.born[at] + off.signum() as i8).clamp(LOWEST, HIGHEST);
        }
    }

    /// How many points they have for the field, and for the goal.
    #[cfg(test)]
    pub(crate) fn points(&self) -> (i32, i32) {
        let sum = |part: &[i8]| part.iter().map(|v| *v as i32).sum();
        (sum(&self.born[..10]), sum(&self.born[10..]))
    }

    /// How much more they have of something than most people.
    pub(crate) fn gift(&self, stat: UpgradeStat) -> f32 {
        let at = NATURE.iter().position(|s| *s == stat);
        at.map_or(0.0, |n| (self.born[n] - AVERAGE[n]) as f32)
    }

    pub(crate) fn natural(&self, stat: UpgradeStat) -> i8 {
        let at = NATURE.iter().position(|s| *s == stat);
        at.map_or(1, |n| self.born[n])
    }

    /// "Provider+Old Head".
    pub(crate) fn trait_names(&self) -> String {
        let names: Vec<&str> = self.traits.iter().map(|t| TRAITS[*t].name).collect();
        names.join("+")
    }

    /// "Ash|5,4,6|Provider+Old Head", for the save file.
    pub(crate) fn to_text(&self) -> String {
        let born: Vec<String> = self.born.iter().map(i8::to_string).collect();
        format!("{}|{}|{}", self.name, born.join(","), self.trait_names())
    }

    /// The three parts of that. None if there is no name.
    pub(crate) fn from_parts(parts: &[&str]) -> Option<Self> {
        let [name, born, traits] = parts else {
            return None;
        };
        let mut person = Self::plain(names::known(name)?);
        for (slot, value) in person.born.iter_mut().zip(born.split(',')) {
            let value = value.parse().unwrap_or(*slot);
            *slot = value.clamp(LOWEST, HIGHEST);
        }
        person.traits = traits.split('+').filter_map(by_name).collect();
        Some(person)
    }
}

const SECOND_TRAIT_PERCENT: u32 = 22;

/// A trait nobody in `has` got yet. Gifts are the usual thing.
pub(crate) fn draw(stream: &RandGenerator, has: &[TraitId]) -> TraitId {
    let odds = |t: &Trait| match (t.kind, t.place) {
        (_, Place::Goal) => 1,
        (Kind::Gift, _) => 4,
        (Kind::Quirk, _) => 3,
        (Kind::Flaw, _) => 2,
    };
    let left: Vec<TraitId> = (0..TRAITS.len()).filter(|t| !has.contains(t)).collect();
    let total: i32 = left.iter().map(|t| odds(&TRAITS[*t])).sum();
    let mut ticket = stream.gen_range(0, total);
    for id in &left {
        ticket -= odds(&TRAITS[*id]);
        if ticket < 0 {
            return *id;
        }
    }
    left[0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::Seed;

    #[test]
    fn everybody_is_different_and_nobody_is_worth_more() {
        let stream = Seed::typed("NURSERY").unwrap().stream("people", 0);
        let people: Vec<Person> = (0..200)
            .map(|_| Person::random(&stream, "Ash", 0))
            .collect();
        for (n, p) in people.iter().enumerate() {
            assert_eq!(p.points(), (45, 15), "{p:?}");
            assert!(p.born.iter().all(|v| (LOWEST..=HIGHEST).contains(v)));
            assert!((1..=2).contains(&p.traits.len()));
            assert!(people[..n].iter().all(|o| o != p), "twins");
        }
        // The spread is what makes somebody worth picking for a job.
        let best = people.iter().map(|p| p.natural(S::Shot)).max();
        let worst = people.iter().map(|p| p.natural(S::Shot)).min();
        assert!(best >= Some(7) && worst <= Some(3), "{best:?} {worst:?}");
        let gifted = Person::random(&stream, "Ash", 4);
        assert_eq!(gifted.points().0, 49);
    }

    #[test]
    fn traits_have_names_of_their_own_and_come_back_from_the_save_file() {
        for (n, t) in TRAITS.iter().enumerate() {
            assert_eq!(by_name(t.name), Some(n), "{}", t.name);
            assert!(!t.rules.is_empty() && t.detail.ends_with('.'));
            assert!(!t.name.contains(['+', ',', '=', '|']));
        }
        assert!(TRAITS.len() >= 30);
        let stream = Seed::typed("SAVED").unwrap().stream("people", 0);
        for _ in 0..30 {
            let person = Person::random(&stream, "Kempes", 2);
            let text = person.to_text();
            let parts: Vec<&str> = text.split('|').collect();
            assert_eq!(Person::from_parts(&parts), Some(person));
        }
        assert!(Person::from_parts(&["", "", ""]).is_none());
    }
}
