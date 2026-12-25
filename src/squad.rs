//! Your five: archetypes, formations, item slots and the line-up a run starts with.
//! A new archetype, formation or item is one more entry in the tables below.
use super::*;
use UpgradeStat as S;
use macroquad::rand::gen_range;

/// What kind of player someone is. It sets their starting stats and which upgrade
/// cards they are dealt most. Where they play is decided by their place in the squad.
pub(super) struct Archetype {
    pub(super) role: PlayerRole,
    pub(super) name: &'static str,
    pub(super) detail: &'static str,
    pub(super) favours: &'static [UpgradeStat],
    // Shirt numbers, for the first, second, third and fourth of them in a squad.
    numbers: [usize; 4],
    pub(super) stats: Stats,
}

pub(super) const ARCHETYPES: [Archetype; 4] = [
    Archetype {
        role: PlayerRole::Striker,
        name: "Striker",
        detail: "Hits the ball hardest. Not much of a passer.",
        favours: &[S::Shot, S::Composure],
        numbers: [9, 19, 29, 39],
        stats: Stats {
            shot: 7.,
            dribble: 6.,
            pass: 4.,
            speed: 6.,
            ..Stats::field()
        },
    },
    Archetype {
        role: PlayerRole::Playmaker,
        name: "Playmaker",
        detail: "Sees the pass early and gets it there.",
        favours: &[S::Pass, S::Vision],
        numbers: [10, 8, 20, 18],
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
        favours: &[S::Speed, S::Dribble, S::Stamina],
        numbers: [7, 11, 17, 27],
        stats: Stats {
            dribble: 7.,
            speed: 8.,
            stamina: 7.,
            vision: 6.,
            ..Stats::field()
        },
    },
    Archetype {
        role: PlayerRole::Anchor,
        name: "Anchor",
        detail: "Wins the ball back and holds off anyone.",
        favours: &[S::Tackle, S::Physique],
        numbers: [4, 5, 6, 3],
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
];

const KEEPER: Archetype = Archetype {
    role: PlayerRole::Keeper,
    name: "Keeper",
    detail: "The only one allowed to use their hands.",
    favours: &[],
    numbers: [1, 12, 13, 21],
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

pub(super) fn archetype(role: PlayerRole) -> &'static Archetype {
    ARCHETYPES
        .iter()
        .find(|a| a.role == role)
        .unwrap_or(&KEEPER)
}

/// Places in the squad. A player's index, modulo five, is where they play.
pub(super) const FRONT: usize = 0;
pub(super) const LEFT: usize = 1;
pub(super) const RIGHT: usize = 2;
pub(super) const BACK: usize = 3;
pub(super) const PLACES: [&str; 5] = ["Front", "Left", "Right", "Back", "Goal"];

pub(super) struct Formation {
    pub(super) name: &'static str,
    pub(super) detail: &'static str,
    /// Front, left, right and back, as shares of the pitch while attacking right.
    pub(super) spots: [(f32, f32); 4],
}

pub(super) const FORMATIONS: [Formation; 5] = [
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
pub(super) struct Item {
    pub(super) name: &'static str,
    pub(super) detail: &'static str,
    pub(super) apply: fn(&mut Player),
}

pub(super) const ITEMS: &[Item] = &[];
pub(super) const ITEM_SLOTS: usize = 2;
pub(super) type Slots = [Option<usize>; ITEM_SLOTS];

const NAMES: [&str; 28] = [
    "Ash", "Bea", "Cole", "Dex", "Gus", "Eli", "Fin", "Gio", "Hana", "Ike", "Jo", "Kai", "Lou",
    "Mika", "Nia", "Otis", "Pia", "Remy", "Sol", "Tess", "Uma", "Vik", "Wes", "Yara", "Zed",
    "Ozzy", "Rio", "Max",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Member {
    pub(super) name: &'static str,
    pub(super) role: PlayerRole,
    pub(super) items: Slots,
}

/// What the squad screen edits and the next run starts from.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Loadout {
    pub(super) formation: usize,
    /// Front, left, right, back and the keeper.
    pub(super) squad: [Member; 5],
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
        Self {
            formation: 0,
            squad: std::array::from_fn(|i| Member {
                name: NAMES[i],
                role: roles[i],
                items: [None; ITEM_SLOTS],
            }),
        }
    }
}

impl Loadout {
    /// The usual roles with five different names.
    pub(super) fn with_new_names() -> Self {
        let mut out = Self::default();
        let mut names = NAMES.to_vec();
        for member in &mut out.squad {
            member.name = names.swap_remove(gen_range(0, names.len()));
        }
        out
    }

    pub(super) fn players(&self) -> Vec<Player> {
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
    pub(super) fn to_lines(&self) -> String {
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
    pub(super) fn read_line(&mut self, key: &str, value: &str) {
        if key == "formation" {
            self.formation = value.parse().unwrap_or(0).min(FORMATIONS.len() - 1);
        }
        let place = key.strip_prefix("player").and_then(|n| n.parse().ok());
        let Some(member) = place.and_then(|i: usize| self.squad.get_mut(i)) else {
            return;
        };
        let mut parts = value.split(',');
        let name = parts.next().unwrap_or("");
        if let Some(name) = NAMES.iter().find(|n| **n == name) {
            member.name = name;
        }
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
pub(super) fn recruit(name: &'static str, role: PlayerRole, earlier: usize, side: Side) -> Player {
    let kind = archetype(role);
    Player::new(name, kind.numbers[earlier.min(3)], side, role, kind.stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_mix_of_archetypes_gives_five_players_with_their_own_shirts() {
        for a in &ARCHETYPES {
            for b in &ARCHETYPES {
                let mut loadout = Loadout::with_new_names();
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
        let mut saved = Loadout::with_new_names();
        saved.formation = 3;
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
