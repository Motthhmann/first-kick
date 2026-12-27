//! Your five: archetypes, formations and the line-up a run starts with. Who somebody is
//! comes from `traits::Person`; an archetype adds to that here and takes away there.
use crate::seed::Seed;
use crate::traits::{AVERAGE, NATURE, Person};
use crate::*;
use UpgradeStat as S;

/// What kind of player someone is. It sets their starting stats, one small trait and
/// which upgrade cards they are dealt most. Where they play is decided by their place
/// in the squad.
pub(crate) struct Archetype {
    pub(crate) role: PlayerRole,
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    /// What sets them apart besides their stats, and how it is given to them.
    pub(crate) trait_text: &'static str,
    start: fn(&mut Player),
    pub(crate) favours: &'static [UpgradeStat],
    // Shirt numbers, for the first, second, third and fourth of them in a squad.
    pub(crate) numbers: [usize; 4],
    /// How much a computer player wants to be near the other goal.
    pub(crate) eager: f32,
    /// Drawn this much larger or smaller than usual, so builds can be told apart.
    pub(crate) size: f32,
    pub(crate) stats: Stats,
}

/// What the ten stats of every archetype add up to. They only differ in where it goes, so
/// whoever is brilliant at one thing pays for it somewhere else.
#[cfg(test)]
pub(crate) const BASE_TOTAL: f32 = 45.0;

pub(crate) const ARCHETYPES: [Archetype; 10] = [
    Archetype {
        role: PlayerRole::Striker,
        name: "Striker",
        detail: "Hits the ball hardest. Not much of a passer.",
        trait_text: "Shots carry extra power",
        start: |p| p.shot_power += 0.08,
        favours: &[S::Shot, S::Composure],
        numbers: [9, 19, 29, 39],
        eager: 0.2,
        size: 1.03,
        stats: Stats::spread([8., 5., 5., 6., 4., 3., 3., 4., 2., 5.]),
    },
    Archetype {
        role: PlayerRole::Poacher,
        name: "Poacher",
        detail: "Lives in the box and hardly ever misses there.",
        trait_text: "Waits closest to goal, coolest in front of it",
        start: |p| p.control += 2.0,
        favours: &[S::Composure, S::Shot, S::Speed],
        numbers: [14, 22, 32, 42],
        eager: 0.42,
        size: 0.95,
        stats: Stats::spread([8., 9., 4., 6., 3., 2., 3., 6., 1., 3.]),
    },
    Archetype {
        role: PlayerRole::Sniper,
        name: "Sniper",
        detail: "Shoots from places other people pass from.",
        trait_text: "Hits shots even harder than a striker",
        start: |p| p.shot_power += 0.12,
        favours: &[S::Shot, S::Vision],
        numbers: [23, 33, 43, 53],
        eager: -0.05,
        size: 0.99,
        stats: Stats::spread([9., 7., 3., 3., 4., 5., 7., 4., 1., 2.]),
    },
    Archetype {
        role: PlayerRole::Playmaker,
        name: "Playmaker",
        detail: "Sees the pass early and gets it there.",
        trait_text: "Passes are struck a little firmer",
        start: |p| p.pass_speed += 0.10,
        favours: &[S::Pass, S::Vision],
        numbers: [10, 8, 20, 18],
        eager: -0.1,
        size: 0.98,
        stats: Stats::spread([3., 5., 5., 4., 4., 8., 8., 5., 1., 2.]),
    },
    Archetype {
        role: PlayerRole::Winger,
        name: "Winger",
        detail: "Quickest on the pitch, and hard to take the ball off.",
        trait_text: "Gets their breath back sooner",
        start: |p| p.recovery += 0.15,
        favours: &[S::Speed, S::Dribble, S::Stamina],
        numbers: [7, 11, 17, 27],
        eager: 0.1,
        size: 0.92,
        stats: Stats::spread([4., 4., 7., 8., 6., 4., 4., 3., 2., 3.]),
    },
    Archetype {
        role: PlayerRole::Trickster,
        name: "Trickster",
        detail: "Would rather go past you twice than pass once.",
        trait_text: "Skill moves cost a third less stamina",
        start: |p| p.trickery = 0.35,
        favours: &[S::Dribble, S::Composure],
        numbers: [77, 47, 57, 67],
        eager: 0.1,
        size: 0.90,
        stats: Stats::spread([4., 6., 9., 6., 5., 3., 4., 3., 2., 3.]),
    },
    Archetype {
        role: PlayerRole::Engine,
        name: "Engine",
        detail: "Runs all day, then asks if there is another match.",
        trait_text: "Sprint bar refills much faster",
        start: |p| p.recovery += 0.45,
        favours: &[S::Stamina, S::Speed, S::Tackle],
        numbers: [16, 26, 36, 46],
        eager: 0.0,
        size: 1.0,
        stats: Stats::spread([4., 4., 4., 6., 8., 4., 3., 4., 4., 4.]),
    },
    Archetype {
        role: PlayerRole::Enforcer,
        name: "Enforcer",
        detail: "Built like a wardrobe. Turns like one too.",
        trait_text: "Hits the ball like a cannon, in roughly the right direction",
        start: |p| p.shot_power += 0.45,
        favours: &[S::Physique, S::Tackle],
        numbers: [2, 15, 25, 35],
        eager: 0.0,
        size: 1.14,
        stats: Stats::spread([3., 4., 2., 3., 5., 3., 2., 5., 9., 9.]),
    },
    Archetype {
        role: PlayerRole::Anchor,
        name: "Anchor",
        detail: "Wins the ball back and holds off anyone.",
        trait_text: "Slides reach a little further",
        start: |p| p.tackle_reach += 4.0,
        favours: &[S::Tackle, S::Physique],
        numbers: [4, 5, 6, 3],
        eager: 0.0,
        size: 1.08,
        stats: Stats::spread([2., 4., 3., 4., 6., 4., 4., 5., 7., 6.]),
    },
    Archetype {
        role: PlayerRole::Sweeper,
        name: "Sweeper",
        detail: "Reads the game, tidies up and starts it again.",
        trait_text: "Presses from further away",
        start: |p| p.tackle_reach += 8.0,
        favours: &[S::Vision, S::Tackle, S::Pass],
        numbers: [24, 34, 44, 54],
        eager: -0.05,
        size: 1.02,
        stats: Stats::spread([3., 5., 4., 4., 4., 5., 5., 5., 6., 4.]),
    },
];

/// The same for the nine stats a keeper makes use of.
#[cfg(test)]
pub(crate) const KEEPER_TOTAL: f32 = 56.0;

pub(crate) const KEEPERS: [Archetype; 4] = [
    Archetype {
        role: PlayerRole::Keeper,
        name: "Keeper",
        detail: "A bit of everything, and no weak spot to aim at.",
        trait_text: "Gets to loose balls in the box sooner",
        start: |p| p.control += 4.0,
        favours: &[],
        numbers: [1, 12, 13, 21],
        eager: 0.0,
        size: 1.06,
        stats: Stats::goal([6., 7., 7., 6., 6., 7., 5., 6., 6.]),
    },
    Archetype {
        role: PlayerRole::Wall,
        name: "Wall",
        detail: "Fills most of the goal. Please aim for the rest.",
        trait_text: "Holds shots that others push away",
        start: |p| p.grip += 0.18,
        favours: &[S::Hands, S::Height],
        numbers: [31, 41, 51, 61],
        eager: 0.0,
        size: 1.24,
        stats: Stats::goal([5., 9., 9., 3., 5., 6., 6., 6., 7.]),
    },
    Archetype {
        role: PlayerRole::Acrobat,
        name: "Acrobat",
        detail: "Gets a hand to everything. Then drops it.",
        trait_text: "Back on their feet faster after a dive",
        start: |p| p.recovery += 0.45,
        favours: &[S::Dive, S::Agility, S::Reaction],
        numbers: [71, 81, 91, 99],
        eager: 0.0,
        size: 0.94,
        stats: Stats::goal([9., 4., 5., 9., 8., 7., 4., 5., 5.]),
    },
    Archetype {
        role: PlayerRole::Rover,
        name: "Rover",
        detail: "Thinks of the box as more of a suggestion.",
        trait_text: "Stands higher and sweeps up outside the box",
        start: |p| p.retention += 0.30,
        favours: &[S::Pass, S::Vision, S::Agility],
        numbers: [22, 32, 42, 52],
        eager: 0.0,
        size: 1.0,
        stats: Stats::goal([5., 5., 5., 7., 6., 7., 8., 7., 6.]),
    },
];

impl Archetype {
    /// How lopsided their stats are, in a word.
    pub(crate) fn build(&self) -> &'static str {
        let stats = if self.role.is_keeper() {
            self.stats.goal_list().to_vec()
        } else {
            self.stats.field_list().to_vec()
        };
        let average = stats.iter().sum::<f32>() / stats.len() as f32;
        match stats.iter().map(|v| (v - average).powi(2)).sum::<f32>() {
            s if s < 22.0 => "Balanced",
            s if s < 45.0 => "Specialist",
            _ => "All in",
        }
    }
}

thread_local! {
    static SHUT: std::cell::RefCell<Vec<(PlayerRole, String)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Classes that still have to be earned, and how.
pub(crate) fn shut(roles: Vec<(PlayerRole, String)>) {
    SHUT.set(roles);
}

pub(crate) fn is_open(role: PlayerRole) -> bool {
    SHUT.with_borrow(|s| s.iter().all(|(r, _)| *r != role))
}

pub(crate) fn how_to_open(role: PlayerRole) -> String {
    let of = |s: &Vec<(PlayerRole, String)>| s.iter().find(|(r, _)| *r == role).cloned();
    SHUT.with_borrow(of).map_or(String::new(), |(_, how)| how)
}

pub(crate) fn archetype(role: PlayerRole) -> &'static Archetype {
    static ALL: [Archetype; 10] = ARCHETYPES;
    static GOAL: [Archetype; 4] = KEEPERS;
    let known = ALL.iter().chain(&GOAL).find(|a| a.role == role);
    known.unwrap_or(&GOAL[0])
}

pub(crate) fn by_name(name: &str) -> Option<&'static Archetype> {
    let mut all = ARCHETYPES.iter().chain(&KEEPERS);
    all.find(|a| a.name == name).map(|a| archetype(a.role))
}

/// Places in the squad. A player's index, modulo five, is where they play.
pub(crate) const FRONT: usize = 0;
pub(crate) const LEFT: usize = 1;
pub(crate) const RIGHT: usize = 2;
pub(crate) const BACK: usize = 3;
pub(crate) const PLACES: [&str; 5] = ["Front", "Left", "Right", "Back", "Goal"];

pub(crate) struct Formation {
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    /// Front, left, right and back, as shares of the pitch while attacking right.
    pub(crate) spots: [(f32, f32); 4],
}

pub(crate) const FORMATIONS: [Formation; 5] = [
    Formation {
        name: "Balanced",
        detail: "One up, two wide, one back",
        spots: [(0.48, 0.50), (0.38, 0.27), (0.38, 0.73), (0.24, 0.50)],
    },
    Formation {
        name: "Wide",
        detail: "Hugs both touchlines to open the middle",
        spots: [(0.44, 0.50), (0.38, 0.17), (0.38, 0.83), (0.22, 0.50)],
    },
    Formation {
        name: "High",
        detail: "Everyone a few steps further up",
        spots: [(0.54, 0.50), (0.47, 0.28), (0.47, 0.72), (0.30, 0.50)],
    },
    Formation {
        name: "Box",
        detail: "Two up and two back",
        spots: [(0.50, 0.33), (0.27, 0.30), (0.50, 0.69), (0.25, 0.68)],
    },
    Formation {
        name: "Deep",
        detail: "Sits back and leaves space to break into",
        spots: [(0.42, 0.50), (0.29, 0.28), (0.29, 0.72), (0.17, 0.50)],
    },
];

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Member {
    /// Their number in the academy, or 0 for somebody who only plays in the cup.
    pub(crate) id: u32,
    pub(crate) person: Person,
    pub(crate) role: PlayerRole,
}

/// How often somebody can be sent home for somebody else before a run.
pub(crate) const REDRAWS: usize = 3;

/// What the squad screen edits and the next run starts from.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Loadout {
    /// What the player calls their team. While it is empty the seed names it.
    pub(crate) team: String,
    pub(crate) formation: usize,
    /// Front, left, right, back and the keeper.
    pub(crate) squad: [Member; 5],
    /// How many have been swapped for somebody else since the seed drew them.
    pub(crate) redrawn: usize,
}

impl Default for Loadout {
    fn default() -> Self {
        let roles = [
            PlayerRole::Striker,
            PlayerRole::Playmaker,
            PlayerRole::Winger,
            PlayerRole::Anchor,
            PlayerRole::Keeper,
        ];
        let names = ["Ash", "Bea", "Cole", "Dex", "Gus"];
        Self {
            team: String::new(),
            formation: 0,
            squad: std::array::from_fn(|i| Member {
                id: 0,
                person: Person::plain(names[i]),
                role: roles[i],
            }),
            redrawn: 0,
        }
    }
}

impl Loadout {
    /// Every run is played by five new people. The seed decides who.
    pub(crate) fn draw_people(&mut self, seed: &Seed) {
        let stream = seed.stream("people", 0);
        self.redrawn = 0;
        for place in 0..5 {
            let taken: Vec<&str> = self.squad[..place].iter().map(|m| m.person.name).collect();
            let name = names::draw(&stream, &taken);
            let member = &mut self.squad[place];
            member.person = Person::random(&stream, name, 0);
            // A line-up from an older version can have classes that are locked now.
            if !is_open(member.role) {
                member.role = academy::best_open(&member.person, place == 4);
            }
        }
    }

    /// What the team is called in a run with this seed.
    pub(crate) fn team_name(&self, seed: &Seed) -> String {
        if self.team.is_empty() {
            names::club(&seed.stream("team", 0))
        } else {
            self.team.clone()
        }
    }

    /// Takes a name that was typed or read. One with nothing in it is no name.
    pub(crate) fn name_team(&mut self, name: &str) {
        let usable: String = name.chars().filter(|c| names::fits_club(*c)).collect();
        let short: String = usable.trim().chars().take(names::LONGEST_CLUB).collect();
        self.team = short.trim_end().to_owned();
    }

    /// Sends one of them home. The seed decides who comes instead, and it only has so
    /// many to offer.
    pub(crate) fn redraw(&mut self, place: usize, seed: &Seed) -> bool {
        if self.redrawn >= REDRAWS {
            return false;
        }
        self.redrawn += 1;
        let taken: Vec<&str> = self.squad.iter().map(|m| m.person.name).collect();
        let stream = seed.stream("somebody else", self.redrawn);
        let name = names::draw(&stream, &taken);
        self.squad[place].person = Person::random(&stream, name, 0);
        true
    }

    pub(crate) fn players(&self) -> Vec<Player> {
        let members = self.squad.iter().enumerate();
        members
            .map(|(i, m)| {
                let earlier = self.squad[..i].iter().filter(|o| o.role == m.role);
                let number = archetype(m.role).numbers[earlier.count().min(3)];
                let mut p = fresh(m.person.clone(), m.role, number, Side::Home);
                p.id = m.id;
                upgrades::rebuild(&mut p);
                p
            })
            .collect()
    }

    /// One line per setting, for the save file.
    pub(crate) fn to_lines(&self) -> String {
        let mut out = format!("team={}\nformation={}\n", self.team, self.formation);
        for (i, m) in self.squad.iter().enumerate() {
            let role = archetype(m.role).name;
            out += &format!("player{i}={},{role}\n", m.person.name);
        }
        out
    }

    /// Takes over one line of the save file. Anything unknown is left alone.
    pub(crate) fn read_line(&mut self, key: &str, value: &str) {
        if key == "team" {
            self.name_team(value);
        }
        if key == "formation" {
            self.formation = value.parse().unwrap_or(0).min(FORMATIONS.len() - 1);
        }
        let place = key.strip_prefix("player").and_then(|n| n.parse().ok());
        let Some(member) = place.and_then(|i: usize| self.squad.get_mut(i)) else {
            return;
        };
        // The name comes first, but the next run brings new people anyway.
        let role = value.split(',').nth(1).unwrap_or("");
        // The last place is the goal, whoever stands in it.
        let mut known = ARCHETYPES.iter().chain(&KEEPERS);
        let keeps = member.role.is_keeper();
        if let Some(a) = known.find(|a| a.name == role && a.role.is_keeper() == keeps) {
            member.role = a.role;
        }
    }
}

/// What a class makes of somebody: points for some things, at the price of others.
pub(crate) fn shift(role: PlayerRole, stat: UpgradeStat) -> f32 {
    let mut own = archetype(role).stats;
    let usual = NATURE
        .iter()
        .position(|s| *s == stat)
        .map_or(0, |n| AVERAGE[n]);
    *own.get_mut(stat) - usual as f32
}

/// The stats that somebody in this class makes use of.
pub(crate) fn used_stats(keeper: bool) -> &'static [UpgradeStat] {
    if keeper {
        &[
            S::Dive,
            S::Hands,
            S::Height,
            S::Agility,
            S::Reaction,
            S::Stamina,
            S::Pass,
            S::Vision,
            S::Iq,
        ]
    } else {
        &NATURE_OF_THE_FIELD
    }
}

const NATURE_OF_THE_FIELD: [UpgradeStat; 10] = [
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
];

/// Somebody in a class, before any cards: what they were born with and what the class makes
/// of it.
pub(crate) fn fresh(person: Person, role: PlayerRole, number: usize, side: Side) -> Player {
    let kind = archetype(role);
    let mut stats = kind.stats;
    for stat in used_stats(role.is_keeper()) {
        let value = stats.get_mut(*stat);
        *value = (*value + person.gift(*stat)).clamp(1.0, 10.0);
    }
    let mut p = Player::new(person.name, number, side, role, stats);
    p.person = person;
    (kind.start)(&mut p);
    p
}

/// A completely average person in a class. `earlier` counts the teammates of the same
/// class before them.
pub(crate) fn recruit(name: &'static str, role: PlayerRole, earlier: usize, side: Side) -> Player {
    let number = archetype(role).numbers[earlier.min(3)];
    fresh(Person::plain(name), role, number, side)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_archetype_spends_the_same_total_and_some_are_far_more_lopsided() {
        for kind in &ARCHETYPES {
            let stats = kind.stats.field_list();
            assert_eq!(stats.iter().sum::<f32>(), BASE_TOTAL, "{}", kind.name);
            assert!(
                stats.iter().all(|v| (1.0..=9.0).contains(v)),
                "{}",
                kind.name
            );
        }
        for kind in &KEEPERS {
            let stats = kind.stats.goal_list();
            assert_eq!(stats.iter().sum::<f32>(), KEEPER_TOTAL, "{}", kind.name);
            assert!(stats.iter().all(|v| (3.0..=9.0).contains(v)));
        }
        for build in ["Balanced", "Specialist", "All in"] {
            let count = ARCHETYPES.iter().filter(|a| a.build() == build).count();
            assert!(count >= 2, "{build}: {count}");
        }
    }

    #[test]
    fn any_mix_of_archetypes_gives_five_players_with_their_own_shirts() {
        for a in &ARCHETYPES {
            for b in &ARCHETYPES {
                let mut loadout = Loadout::default();
                for (i, kind) in [a, b, a, b].into_iter().enumerate() {
                    loadout.squad[i].role = kind.role;
                }
                let players = loadout.players();
                for (i, p) in players.iter().enumerate() {
                    let others = &players[..i];
                    assert!(others.iter().all(|o| o.number != p.number));
                    assert!(others.iter().all(|o| o.name != p.name));
                    assert_eq!(p.keeper, i == 4);
                }
                assert_eq!(players[1].stats.shot, b.stats.shot);
            }
        }
    }

    #[test]
    fn a_class_adds_to_what_somebody_was_born_with_and_the_seed_has_only_so_many() {
        let seed = Seed::typed("MOTH").unwrap();
        let mut loadout = Loadout::default();
        loadout.draw_people(&seed);
        let mut again = Loadout::default();
        again.draw_people(&seed);
        assert_eq!(loadout, again);
        let person = loadout.squad[0].person.clone();
        for kind in ARCHETYPES.iter().chain(&KEEPERS) {
            let p = fresh(person.clone(), kind.role, 1, Side::Home);
            for stat in used_stats(p.keeper) {
                let sum = person.natural(*stat) as f32 + shift(kind.role, *stat);
                assert_eq!(*p.stats.clone().get_mut(*stat), sum.clamp(1.0, 10.0));
            }
        }
        // Anybody can go in goal, but it is a different job.
        assert!(shift(PlayerRole::Wall, S::Hands) > 3.0);
        assert!(shift(PlayerRole::Striker, S::Tackle) < -2.0);
        for _ in 0..REDRAWS {
            let before = loadout.squad[2].person.clone();
            assert!(loadout.redraw(2, &seed));
            assert_ne!(loadout.squad[2].person, before);
        }
        assert!(!loadout.redraw(2, &seed));
    }

    fn saved_name(seed: &Seed) -> String {
        Loadout::default().team_name(seed)
    }

    #[test]
    fn a_line_up_survives_saving_and_nonsense_does_not_break_it() {
        let mut saved = Loadout {
            team: "Moth = Eaten".to_owned(),
            formation: 3,
            ..Loadout::default()
        };
        saved.squad[0].role = PlayerRole::Winger;
        saved.squad[3].role = PlayerRole::Winger;
        saved.squad[4].role = PlayerRole::Rover;
        let mut loaded = Loadout::default();
        for line in saved.to_lines().lines() {
            let (key, value) = line.split_once('=').unwrap();
            loaded.read_line(key, value);
        }
        assert_eq!(loaded, saved);
        for (key, value) in [
            ("formation", "99"),
            ("team", "  Way too long a name for a team \u{7}"),
            ("player9", "Ash,Winger,"),
            ("player1", ",,"),
            ("player4", "Ash,Striker,Boots"),
            ("player2", "Ash,Wall,"),
            ("playerx", ""),
        ] {
            loaded.read_line(key, value);
        }
        assert_eq!(loaded.team, "Way too long a nam");
        assert_eq!(loaded.formation, FORMATIONS.len() - 1);
        // Without a name of its own the seed decides, always the same way.
        let seed = Seed::typed("MOTH").unwrap();
        loaded.name_team("   ");
        assert!(loaded.team.is_empty() && !loaded.team_name(&seed).is_empty());
        assert_eq!(loaded.team_name(&seed), saved_name(&seed));
        assert_eq!(saved.team_name(&seed), "Moth = Eaten");
        assert_eq!(loaded.squad[4].role, PlayerRole::Rover);
        assert!(!loaded.squad[2].role.is_keeper());
        assert_eq!(loaded.squad[1].person.name, saved.squad[1].person.name);
    }
}
