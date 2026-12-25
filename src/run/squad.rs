//! Your five: archetypes, formations, item slots and the line-up a run starts with.
//! A new archetype, formation or item is one more entry in the tables below.
use crate::seed::Seed;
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
    numbers: [usize; 4],
    /// How much a computer player wants to be near the other goal.
    pub(crate) eager: f32,
    /// Drawn this much larger or smaller than usual, so builds can be told apart.
    pub(crate) size: f32,
    pub(crate) stats: Stats,
}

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
        stats: Stats {
            shot: 7.,
            dribble: 6.,
            pass: 4.,
            speed: 6.,
            ..Stats::field()
        },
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
        stats: Stats {
            shot: 6.5,
            composure: 9.,
            speed: 6.,
            pass: 4.,
            tackle: 3.,
            ..Stats::field()
        },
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
        stats: Stats {
            shot: 8.,
            composure: 6.,
            vision: 6.,
            speed: 4.,
            dribble: 4.,
            ..Stats::field()
        },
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
        stats: Stats {
            shot: 4.,
            dribble: 6.,
            pass: 7.,
            speed: 6.,
            vision: 7.,
            iq: 7.,
            ..Stats::field()
        },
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
        stats: Stats {
            dribble: 7.,
            speed: 8.,
            stamina: 7.,
            vision: 6.,
            ..Stats::field()
        },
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
        stats: Stats {
            dribble: 9.,
            speed: 6.,
            composure: 6.,
            physique: 3.,
            tackle: 4.,
            ..Stats::field()
        },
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
        stats: Stats {
            stamina: 9.,
            speed: 6.5,
            tackle: 6.,
            iq: 6.,
            shot: 4.,
            ..Stats::field()
        },
    },
    Archetype {
        role: PlayerRole::Enforcer,
        name: "Enforcer",
        detail: "Built like a wardrobe. Turns like one too.",
        trait_text: "Longer pressure bar",
        start: |p| p.retention += 0.12,
        favours: &[S::Physique, S::Tackle],
        numbers: [2, 15, 25, 35],
        eager: 0.0,
        size: 1.14,
        stats: Stats {
            physique: 9.,
            tackle: 7.,
            shot: 6.,
            speed: 4.,
            dribble: 4.,
            ..Stats::field()
        },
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
        stats: Stats {
            shot: 3.,
            dribble: 4.,
            tackle: 7.,
            physique: 7.,
            stamina: 7.,
            iq: 7.,
            ..Stats::field()
        },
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
        stats: Stats {
            shot: 3.,
            tackle: 6.5,
            pass: 6.5,
            vision: 7.,
            iq: 8.,
            ..Stats::field()
        },
    },
];

const KEEPER: Archetype = Archetype {
    role: PlayerRole::Keeper,
    name: "Keeper",
    detail: "The only one allowed to use their hands.",
    trait_text: "",
    start: |_| {},
    favours: &[],
    numbers: [1, 12, 13, 21],
    eager: 0.0,
    size: 1.06,
    stats: Stats {
        dive: 6.,
        hands: 7.,
        height: 7.,
        agility: 6.,
        stamina: 7.,
        vision: 6.,
        iq: 6.,
        reaction: 6.,
        ..Stats::keeper()
    },
};

pub(crate) fn archetype(role: PlayerRole) -> &'static Archetype {
    static ALL: [Archetype; 10] = ARCHETYPES;
    static GOAL: Archetype = KEEPER;
    ALL.iter().find(|a| a.role == role).unwrap_or(&GOAL)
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

/// Something a player wears for a whole run. None exist yet: add entries to `ITEMS`
/// and they show up in the squad screen's slots.
#[allow(dead_code)]
pub(crate) struct Item {
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    pub(crate) apply: fn(&mut Player),
}

pub(crate) const ITEMS: &[Item] = &[];
pub(crate) const ITEM_SLOTS: usize = 2;
pub(crate) type Slots = [Option<usize>; ITEM_SLOTS];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Member {
    pub(crate) name: &'static str,
    pub(crate) role: PlayerRole,
    pub(crate) items: Slots,
}

/// What the squad screen edits and the next run starts from.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Loadout {
    pub(crate) formation: usize,
    /// Front, left, right, back and the keeper.
    pub(crate) squad: [Member; 5],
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
            formation: 0,
            squad: std::array::from_fn(|i| Member {
                name: names[i],
                role: roles[i],
                items: [None; ITEM_SLOTS],
            }),
        }
    }
}

impl Loadout {
    /// Every run is played by five new people. The seed decides who.
    pub(crate) fn rename_all(&mut self, seed: &Seed) {
        let stream = seed.stream("names", 0);
        for place in 0..5 {
            let taken: Vec<&str> = self.squad[..place].iter().map(|m| m.name).collect();
            self.squad[place].name = names::draw(&stream, &taken);
        }
    }

    /// Another name for one of them, picked at random.
    pub(crate) fn rename(&mut self, place: usize) {
        let taken = self.squad.map(|m| m.name);
        let stream = Seed::random().stream("name", place);
        self.squad[place].name = names::draw(&stream, &taken);
    }

    pub(crate) fn players(&self) -> Vec<Player> {
        let members = self.squad.iter().enumerate();
        members
            .map(|(i, m)| {
                let earlier = self.squad[..i].iter().filter(|o| o.role == m.role);
                let mut p = recruit(m.name, m.role, earlier.count(), Side::Home);
                p.items = m.items;
                for item in m.items.iter().flatten().filter_map(|i| ITEMS.get(*i)) {
                    (item.apply)(&mut p);
                }
                p
            })
            .collect()
    }

    /// One line per setting, for the save file.
    pub(crate) fn to_lines(&self) -> String {
        let mut out = format!("formation={}\n", self.formation);
        for (i, m) in self.squad.iter().enumerate() {
            let items = m.items.iter().flatten().filter_map(|i| ITEMS.get(*i));
            let items: Vec<&str> = items.map(|item| item.name).collect();
            let role = archetype(m.role).name;
            out += &format!("player{i}={},{role},{}\n", m.name, items.join("+"));
        }
        out
    }

    /// Takes over one line of the save file. Anything unknown is left alone.
    pub(crate) fn read_line(&mut self, key: &str, value: &str) {
        if key == "formation" {
            self.formation = value.parse().unwrap_or(0).min(FORMATIONS.len() - 1);
        }
        let place = key.strip_prefix("player").and_then(|n| n.parse().ok());
        let Some(member) = place.and_then(|i: usize| self.squad.get_mut(i)) else {
            return;
        };
        // The name comes first, but the next run brings new ones anyway.
        let mut parts = value.split(',').skip(1);
        let role = parts.next().unwrap_or("");
        let known = ARCHETYPES.iter().find(|a| a.name == role);
        if let Some(a) = known.filter(|_| member.role != PlayerRole::Keeper) {
            member.role = a.role;
        }
        let worn = parts.next().unwrap_or("").split('+');
        let found = worn.filter_map(|name| ITEMS.iter().position(|item| item.name == name));
        for (slot, item) in member.items.iter_mut().zip(found) {
            *slot = Some(item);
        }
    }
}

/// A new player. `earlier` counts the teammates of the same archetype before them.
pub(crate) fn recruit(name: &'static str, role: PlayerRole, earlier: usize, side: Side) -> Player {
    let kind = archetype(role);
    let mut p = Player::new(name, kind.numbers[earlier.min(3)], side, role, kind.stats);
    (kind.start)(&mut p);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_mix_of_archetypes_gives_five_players_with_their_own_shirts() {
        for a in &ARCHETYPES {
            for b in &ARCHETYPES {
                let mut loadout = Loadout::default();
                loadout.rename_all(&Seed::random());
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
    fn a_line_up_survives_saving_and_nonsense_does_not_break_it() {
        let mut saved = Loadout {
            formation: 3,
            ..Loadout::default()
        };
        saved.squad[0].role = PlayerRole::Winger;
        saved.squad[3].role = PlayerRole::Winger;
        let mut loaded = Loadout::default();
        for line in saved.to_lines().lines() {
            let (key, value) = line.split_once('=').unwrap();
            loaded.read_line(key, value);
        }
        assert_eq!(loaded, saved);
        for (key, value) in [
            ("formation", "99"),
            ("player9", "Ash,Winger,"),
            ("player1", ",,"),
            ("player4", "Ash,Striker,Boots of Nothing"),
            ("playerx", ""),
        ] {
            loaded.read_line(key, value);
        }
        assert_eq!(loaded.formation, FORMATIONS.len() - 1);
        assert_eq!(loaded.squad[4].role, PlayerRole::Keeper);
        assert_eq!(loaded.squad[1].name, saved.squad[1].name);
    }
}
