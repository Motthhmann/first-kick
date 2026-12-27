//! The nine teams that own a ground in the leagues. They only play at home, and what they
//! wear is drawn in code: `play/costumes.rs`.
use crate::ai::Weights;
use crate::teams::Team;
use crate::*;
use PlayerRole::{
    Acrobat, Anchor, Enforcer, Engine, Keeper, Playmaker, Poacher, Rover, Sniper, Striker, Sweeper,
    Trickster, Wall, Winger,
};
use UpgradeStat as S;

#[allow(clippy::too_many_arguments)]
const fn boss(
    name: &'static str,
    style: &'static str,
    detail: &'static str,
    habits: [&'static str; 3],
    names: [&'static str; 5],
    roles: [PlayerRole; 5],
    color: u32,
    system: fn(&mut Weights),
) -> Team {
    Team {
        name,
        style,
        detail,
        habits,
        threat: 5.0,
        names,
        roles,
        star: None,
        lean: &[],
        traits: ["Big Game Player"; 5],
        cards: [(0, ""); 10],
        formation: 0,
        skill: (0.0, 0.0),
        system,
        color: Color::from_hex(color),
        bare_arms: false,
    }
}

pub(crate) const BOSSES: [Team; 9] = [
    // ---- Sunday League
    Team {
        lean: &[(S::Physique, 0.5), (S::Speed, -0.2)],
        traits: [
            "Street Footballer",
            "Iron Lungs",
            "Pass and Move",
            "Hard as Nails",
            "Beanpole",
        ],
        cards: [
            (0, "Bank Shot"),
            (3, "Reckless"),
            (1, "Box to Box"),
            (2, "Byline"),
            (4, "Shutter"),
            (0, "Pinball"),
            (3, "Bulldozer"),
            (2, "Bank Shot"),
            (1, "Perpetual Motion"),
            (0, "Tilt"),
        ],
        ..boss(
            "The Bin Men",
            "Off the wall",
            "They know every wall in this alley by name.",
            [
                "Shoot off the walls",
                "Big Lid closes the back",
                "Compactor shuts up shop",
            ],
            ["Dusty", "Skip", "Rusty", "Big Lid", "Compactor"],
            [Trickster, Engine, Winger, Enforcer, Wall],
            0xb9c45a,
            |w| {
                w.dribble = 0.2;
                w.range = 470.0;
            },
        )
    },
    Team {
        lean: &[(S::Iq, 0.6), (S::Tackle, 0.4), (S::Height, -0.6)],
        traits: [
            "Goal Hungry",
            "Provider",
            "Iron Lungs",
            "Homebird",
            "Unbeaten",
        ],
        cards: [
            (3, "Cactus"),
            (0, "Fox in the Box"),
            (4, "Clean Sheet"),
            (1, "On a String"),
            (3, "Barricade"),
            (0, "Vanish"),
            (4, "Nine Lives"),
            (2, "Sugar Rush"),
            (1, "Maestro"),
            (3, "Iron Curtain"),
        ],
        formation: 4,
        ..boss(
            "Gnome Alone",
            "Guard the shed",
            "They stand very still until you turn round.",
            [
                "Sit deep and wait",
                "Moss never stops running",
                "Barrow builds walls",
            ],
            ["Norbert", "Fern", "Moss", "Barrow", "Old Dibber"],
            [Poacher, Playmaker, Engine, Anchor, Keeper],
            0xf26d5b,
            |w| {
                w.compact = 0.6;
                w.line = -0.08;
                w.counter = 4.0;
            },
        )
    },
    Team {
        lean: &[(S::Speed, 0.7), (S::Physique, -0.4)],
        traits: ["Sprinter", "Show-off", "Sprinter", "Loudmouth", "On a Roll"],
        cards: [
            (3, "Interceptor"),
            (0, "Byline"),
            (1, "Pickpocket"),
            (4, "Trampoline"),
            (0, "Turbo"),
            (2, "Byline"),
            (0, "Wings"),
            (3, "Lasso"),
            (1, "Phantom"),
            (0, "Archangel"),
        ],
        formation: 1,
        ..boss(
            "Gull Force",
            "Swoop and steal",
            "Do not eat anything on this pier.",
            [
                "Quick down both sides",
                "Take whatever you drop",
                "High balls are theirs",
            ],
            ["Swoop", "Chips", "Vinegar", "Squawk", "Wingspan"],
            [Winger, Trickster, Winger, Sweeper, Acrobat],
            0x9fd8f0,
            |w| {
                w.cross = 0.4;
                w.pressers = 2;
                w.long_ball = 0.3;
            },
        )
    },
    // ---- County League
    Team {
        lean: &[(S::Physique, 0.8), (S::Stamina, 0.6), (S::Dribble, -0.5)],
        traits: [
            "Hot Head",
            "Iron Lungs",
            "Iron Lungs",
            "Hard as Nails",
            "Ice Cold",
        ],
        cards: [
            (0, "Reckless"),
            (1, "Box to Box"),
            (3, "Ground Pound"),
            (0, "Bulldozer"),
            (4, "Second Sight"),
            (2, "Slipstream"),
            (1, "Perpetual Motion"),
            (0, "Wrecking Ball"),
            (2, "Snowball"),
            (1, "Ninety Minutes"),
        ],
        formation: 2,
        ..boss(
            "Full Steam",
            "Straight through",
            "The 19:45 stops for nobody.",
            [
                "Shove everything aside",
                "Faster the longer it goes",
                "Mind the train",
            ],
            ["Piston", "Boiler", "Clinker", "Buffer", "Signal Box"],
            [Enforcer, Engine, Engine, Enforcer, Keeper],
            0xe8a04c,
            |w| {
                w.lead = 0.3;
                w.late = 0.03;
            },
        )
    },
    Team {
        lean: &[(S::Composure, 0.8), (S::Shot, 0.3), (S::Speed, -0.2)],
        traits: [
            "Eagle Eye",
            "Ice Cold",
            "Sprinter",
            "Homebird",
            "Glue Hands",
        ],
        cards: [
            (4, "Deep Freeze"),
            (0, "Long Shot"),
            (3, "Iron Curtain"),
            (1, "Slow Burn"),
            (2, "Snowball"),
            (0, "Comet"),
            (4, "Ice Age"),
            (3, "Fortress"),
            (2, "Avalanche"),
            (0, "Meteor"),
        ],
        formation: 4,
        ..boss(
            "The Abominables",
            "Freeze you out",
            "Nobody has seen them warm up.",
            [
                "Shoot from far away",
                "Their keeper freezes the ball",
                "They like the ice",
            ],
            ["Flurry", "Sleet", "Drift", "Glacier", "Iglu"],
            [Sniper, Playmaker, Winger, Anchor, Acrobat],
            0xbfe6ff,
            |w| {
                w.range = 560.0;
                w.patience = 0.4;
            },
        )
    },
    Team {
        lean: &[(S::Dribble, 0.8), (S::Iq, -0.4)],
        traits: [
            "Show-off",
            "Golden Left",
            "Street Footballer",
            "Loudmouth",
            "Beanpole",
        ],
        cards: [
            (0, "Nutmeg"),
            (2, "Blink"),
            (1, "Nose for Goal"),
            (4, "Cardboard Twin"),
            (0, "Phantom"),
            (1, "Bank Shot"),
            (3, "Bulldozer"),
            (0, "Hall of Mirrors"),
            (1, "Tilt"),
            (4, "Octopus"),
        ],
        ..boss(
            "Dodgem Athletic",
            "Dribblers",
            "The clowns are the serious ones.",
            [
                "Go past you for fun",
                "Two of everybody",
                "Never the shot you expect",
            ],
            ["Honk", "Candyfloss", "Waltzer", "Strongman", "Helter"],
            [Trickster, Striker, Trickster, Enforcer, Wall],
            0xff8fc7,
            |w| {
                w.dribble = 0.45;
                w.shuffle = 25.0;
            },
        )
    },
    // ---- Moonlight League
    Team {
        lean: &[(S::Speed, 0.5), (S::Composure, 0.2), (S::Stamina, -0.4)],
        traits: [
            "Lone Wolf",
            "Sprinter",
            "Street Footballer",
            "Old Head",
            "Unbeaten",
        ],
        cards: [
            (4, "Nine Lives"),
            (0, "Ghost"),
            (2, "Phantom"),
            (1, "Wings"),
            (0, "Vanish"),
            (3, "Sixth Sense"),
            (4, "Cat King"),
            (0, "Poltergeist"),
            (3, "Grandmaster"),
            (1, "Archangel"),
        ],
        ..boss(
            "Midnight Strays",
            "Ghost in behind",
            "They always land on their feet.",
            [
                "Lose your marker for a second",
                "The keeper has lives to spare",
                "Quiet, then very quick",
            ],
            ["Socks", "Midnight", "Tiptoe", "Big Tom", "Grandma"],
            [Poacher, Winger, Trickster, Sweeper, Keeper],
            0xc9a6ff,
            |w| {
                w.counter = 3.5;
                w.lead = 0.25;
            },
        )
    },
    Team {
        lean: &[(S::Shot, -0.3), (S::Physique, 0.4), (S::Speed, -0.4)],
        traits: [
            "Big Game Player",
            "Eagle Eye",
            "Hot Head",
            "Hard as Nails",
            "Glue Hands",
        ],
        cards: [
            (0, "Dragon Soul"),
            (1, "Comet"),
            (3, "Bulldozer"),
            (2, "Hot Potato"),
            (4, "Oven Mitts"),
            (0, "Hot Potato"),
            (1, "Meteor"),
            (2, "Inferno"),
            (3, "Wrecking Ball"),
            (4, "Octopus"),
        ],
        ..boss(
            "Old Smokey's Eleven",
            "One dragon, four hands",
            "There are five of them. Nobody dares to say so.",
            [
                "Give it to Old Smokey",
                "Cannonballs from anywhere",
                "Everything burns",
            ],
            ["Old Smokey", "Singe", "Scorch", "Flint", "Kiln"],
            [Striker, Sniper, Winger, Enforcer, Wall],
            0xff7a45,
            |w| {
                w.feed = Some(0);
                w.range = 440.0;
            },
        )
    },
    Team {
        lean: &[(S::Pass, 0.8), (S::Vision, 0.6), (S::Iq, 0.5)],
        traits: [
            "Golden Left",
            "Provider",
            "Pass and Move",
            "Old Head",
            "Ice Cold",
        ],
        cards: [
            (1, "Maestro"),
            (0, "Hat-trick Hero"),
            (2, "Wings"),
            (3, "Sixth Sense"),
            (1, "Dragon of Light"),
            (4, "Portal"),
            (0, "Golden Boot"),
            (2, "Archangel"),
            (3, "Grandmaster"),
            (4, "Wormhole"),
        ],
        ..boss(
            "The Lamplighters",
            "Tiki-taka",
            "They keep the light on up here. The cup was theirs first.",
            [
                "One touch, then gone",
                "Doubles made of light",
                "They have done this for ages",
            ],
            ["Luna", "Atlas", "Hawk", "Emperor", "Cocoon"],
            [Striker, Playmaker, Winger, Sweeper, Rover],
            0xf4ead4,
            |w| {
                w.one_two = 0.6;
                w.pass_threshold = 0.52;
                w.patience = 0.35;
            },
        )
    },
];
