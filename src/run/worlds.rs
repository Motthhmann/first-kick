//! The grounds of the leagues. Each has its own pitch and one rule that changes how the ball
//! or the players behave. What a rule does is in `play/grounds.rs`, and how a ground looks
//! in `play/pitches.rs`.
use crate::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    /// Plain grass, for the Moth Cup.
    Park,
    Alley,
    Allotments,
    Sands,
    RailYard,
    Frost,
    Fairground,
    Rooftops,
    Crater,
    Moon,
}

pub(crate) struct World {
    pub(crate) kind: Kind,
    pub(crate) name: &'static str,
    /// The rule of the place, for the map and before a match.
    pub(crate) rule: &'static str,
    /// Two stripes of the pitch, its lines, and what is around it.
    pub(crate) pitch: [u32; 2],
    pub(crate) line: u32,
    pub(crate) around: u32,
    /// How quickly the ball slows down, where 1 is grass.
    pub(crate) drag: f32,
    /// How quickly players start, stop and turn, where 1 is grass.
    pub(crate) footing: f32,
    /// Share of its speed the ball keeps when it hits the boards.
    pub(crate) boards: f32,
    /// How long high balls hang in the air, where 1 is usual.
    pub(crate) hang: f32,
}

const PARK: World = World {
    kind: Kind::Park,
    name: "Moth Park",
    rule: "Just grass.",
    pitch: [0x1f6843, 0x237348],
    line: 0xe2f3de,
    around: 0x0f3326,
    drag: 1.0,
    footing: 1.0,
    boards: 0.72,
    hang: 1.0,
};

pub(crate) const WORLDS: [World; 10] = [
    PARK,
    World {
        kind: Kind::Alley,
        name: "Back Alley",
        rule: "Brick walls: the ball comes off them as fast as it went in. Puddles are slippery.",
        pitch: [0x3d4145, 0x43484c],
        line: 0xf2efe4,
        around: 0x5b3a30,
        boards: 1.0,
        drag: 0.85,
        ..PARK
    },
    World {
        kind: Kind::Allotments,
        name: "The Allotments",
        rule: "Vegetable beds slow down anybody who runs through them, and the ball too.",
        pitch: [0x5f7a35, 0x688539],
        line: 0xf3f0d8,
        around: 0x3d2c1c,
        ..PARK
    },
    World {
        kind: Kind::Sands,
        name: "Pier Sands",
        rule: "Sand stops the ball early. Now and then a wave comes in and takes it for a swim.",
        pitch: [0xd9b877, 0xdfc084],
        line: 0xfff8e2,
        around: 0x2f7f9a,
        drag: 1.45,
        footing: 0.8,
        ..PARK
    },
    World {
        kind: Kind::RailYard,
        name: "The Rail Yard",
        rule: "The railway crosses halfway. When the lamps flash, get off the line.",
        pitch: [0x59524a, 0x5f584f],
        line: 0xf0e6cc,
        around: 0x2b2622,
        ..PARK
    },
    World {
        kind: Kind::Frost,
        name: "Frostfield",
        rule: "Ice. The ball hardly slows down, and neither do you.",
        pitch: [0xa9d3e6, 0xb5dcec],
        line: 0x3b7fa8,
        around: 0xe9f4f8,
        drag: 0.5,
        footing: 0.34,
        ..PARK
    },
    World {
        kind: Kind::Fairground,
        name: "The Fairground",
        rule: "Four bumpers ride the roundabout in the middle. Whatever hits them flies off.",
        pitch: [0x8c3b52, 0x9b445c],
        line: 0xffe9c2,
        around: 0x2c1f45,
        boards: 0.9,
        ..PARK
    },
    World {
        kind: Kind::Rooftops,
        name: "The Rooftops",
        rule: "Wind. It pushes a loose ball around and changes its mind every few seconds.",
        pitch: [0x3b4257, 0x414962],
        line: 0xd9e0f2,
        around: 0x10131f,
        drag: 0.85,
        ..PARK
    },
    World {
        kind: Kind::Crater,
        name: "Cinder Crater",
        rule: "Vents glow before they blow. Do not stand on one.",
        pitch: [0x382a2c, 0x402f31],
        line: 0xffb27a,
        around: 0x7a1f10,
        ..PARK
    },
    World {
        kind: Kind::Moon,
        name: "The Moon",
        rule: "Hardly any gravity. High balls hang for ages and turning takes a while.",
        pitch: [0x8d8f98, 0x969aa3],
        line: 0xf7f7ee,
        around: 0x07080f,
        drag: 0.6,
        footing: 0.5,
        hang: 1.7,
        ..PARK
    },
];

pub(crate) const PER_LEAGUE: usize = 3;

pub(crate) struct League {
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    /// What the winners get.
    pub(crate) trophy: &'static str,
    /// How good the first and the last opponent are, on the scale of the Moth Cup, where it
    /// goes from 0 to 1.
    pub(crate) toughness: (f32, f32),
    /// Threat of the teams that travel there.
    pub(crate) threat: (f32, f32),
}

pub(crate) const LEAGUES: [League; 3] = [
    League {
        name: "Sunday League",
        detail: "Jumpers for goalposts. Some of the jumpers are still being worn.",
        trophy: "the Old Boot",
        toughness: (0.0, 0.55),
        threat: (1.0, 3.0),
    },
    League {
        name: "County League",
        detail: "Proper grounds with proper problems.",
        trophy: "the Good Teapot",
        toughness: (0.24, 0.84),
        threat: (2.0, 4.2),
    },
    League {
        name: "Moonlight League",
        detail: "Kick-off after dark, in places nobody insures.",
        trophy: "the Moon",
        toughness: (0.50, 1.06),
        threat: (3.0, 5.0),
    },
];

/// The ground of a league, by its position in `WORLDS`.
pub(crate) fn ground_of(league: usize, ground: usize) -> usize {
    1 + league * PER_LEAGUE + ground
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_league_has_its_grounds_and_every_ground_a_rule_and_a_boss() {
        assert_eq!(WORLDS.len(), 1 + LEAGUES.len() * PER_LEAGUE);
        for (n, w) in WORLDS.iter().enumerate().skip(1) {
            assert!(w.rule.ends_with('.') && w.rule.len() < 95, "{}", w.name);
            assert!(WORLDS[..n].iter().all(|o| o.kind != w.kind));
        }
        for league in 0..LEAGUES.len() {
            for ground in 0..PER_LEAGUE {
                assert!(ground_of(league, ground) < WORLDS.len());
                assert!(teams::is_boss(teams::boss_of(league, ground)));
            }
        }
        assert!(LEAGUES.windows(2).all(|l| l[0].toughness < l[1].toughness));
    }
}
