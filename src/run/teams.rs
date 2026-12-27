//! The sixteen teams a run can bring. Each has its own look, line-up, abilities and a
//! system it plays by. A run picks eight of them; how strong they are also depends on
//! when you meet them.
use crate::ai::Weights;
use crate::seed::Seed;
use crate::*;
use PlayerRole::{
    Acrobat, Anchor, Enforcer, Engine, Keeper, Playmaker, Poacher, Rover, Sniper, Striker, Sweeper,
    Trickster, Wall, Winger,
};
use UpgradeStat as S;

/// One player the whole team is built around.
pub(crate) struct Star {
    place: usize,
    lean: &'static [(UpgradeStat, f32)],
    /// Column of their own look in the kit pictures.
    kit: usize,
}

pub(crate) struct Team {
    pub(crate) name: &'static str,
    /// How they like to play, in a few words.
    pub(crate) style: &'static str,
    pub(crate) detail: &'static str,
    /// What to expect, in a few words each.
    pub(crate) habits: [&'static str; 3],
    /// How hard they are, from 1 to 5. Decides how late in a run they tend to turn up.
    pub(crate) threat: f32,
    /// Front, left, right, back and the keeper.
    pub(crate) names: [&'static str; 5],
    pub(crate) roles: [PlayerRole; 5],
    pub(crate) star: Option<Star>,
    // Added to everyone's stats.
    pub(crate) lean: &'static [(UpgradeStat, f32)],
    /// What each of them was born with, by its name in `traits`.
    pub(crate) traits: [&'static str; 5],
    // Who has which cards. They bring the first few, and one more for every match played.
    pub(crate) cards: [(usize, &'static str); 10],
    pub(crate) formation: usize,
    // Added to their skill in attack and defence.
    pub(crate) skill: (f32, f32),
    /// Their system: how these weights differ from the usual.
    pub(crate) system: fn(&mut Weights),
    /// Text colour that goes with the kit.
    pub(crate) color: Color,
    /// Sleeveless, so their arms show.
    pub(crate) bare_arms: bool,
}

pub(crate) const TEAMS: [Team; 16] = [
    Team {
        name: "The Dog & Duck",
        style: "Route one",
        detail: "Pub side. Warmed up with a pint.",
        habits: [
            "Slow",
            "Hard to shove off the ball",
            "Baz never tracks back",
        ],
        threat: 1.0,
        names: ["Baz", "Terry", "Nobby", "Big Kev", "Clive"],
        roles: [Poacher, Enforcer, Playmaker, Anchor, Wall],
        star: None,
        lean: &[(S::Tackle, 0.4), (S::Physique, 0.6), (S::Speed, -0.8)],
        traits: [
            "Always Offside",
            "Two Left Feet",
            "Old Head",
            "Homebird",
            "Butterfingers",
        ],
        cards: [
            (1, "Reckless"),
            (0, "Fox in the Box"),
            (1, "Bulldozer"),
            (0, "Bank Shot"),
            (2, "Give and Go"),
            (4, "Big Punch"),
            (3, "Cactus"),
            (2, "Slow Burn"),
            (1, "Ground Pound"),
            (3, "Iron Curtain"),
        ],
        formation: 4,
        skill: (0.0, 0.0),
        system: |w| {
            w.pass_threshold = 0.58;
            w.long_ball = 0.15;
            w.dribble = -0.15;
        },
        color: Color::from_hex(0x8fd0a4),
        bare_arms: false,
    },
    Team {
        name: "Fringe Benefits",
        style: "Dribblers",
        detail: "Nobody understands them. Neither will your defence.",
        habits: ["Dribble at you", "Leave decoys behind", "Easy to outmuscle"],
        threat: 2.0,
        names: ["Raven", "Dorian", "Vesper", "Lenore", "Grim"],
        roles: [Trickster, Winger, Trickster, Playmaker, Acrobat],
        star: None,
        lean: &[(S::Dribble, 0.3), (S::Speed, -0.5), (S::Physique, -1.0)],
        traits: [
            "Show-off",
            "Lone Wolf",
            "Stage Fright",
            "Daydreamer",
            "Butterfingers",
        ],
        cards: [
            (0, "Phantom"),
            (2, "Nutmeg"),
            (2, "Phantom"),
            (3, "Maestro"),
            (0, "Nutmeg"),
            (0, "Hall of Mirrors"),
            (4, "Deep Freeze"),
            (1, "Slipstream"),
            (2, "Blink"),
            (1, "Turbo"),
        ],
        formation: 1,
        skill: (0.0, -0.06),
        system: |w| {
            w.pass_threshold = 0.70;
            w.dribble = 0.45;
        },
        color: Color::from_hex(0xf0788f),
        bare_arms: false,
    },
    Team {
        name: "Swole United",
        style: "Straight through you",
        detail: "Leg day was cancelled for this.",
        habits: ["Run straight through you", "Win most duels", "Poor passers"],
        threat: 2.4,
        names: ["Brock", "Chad", "Duke", "Tank", "Moose"],
        roles: [Striker, Enforcer, Enforcer, Anchor, Wall],
        star: None,
        lean: &[
            (S::Physique, 1.2),
            (S::Tackle, 0.4),
            (S::Pass, -1.2),
            (S::Vision, -1.0),
        ],
        traits: [
            "Goal Hungry",
            "Hot Head",
            "Hard as Nails",
            "Two Left Feet",
            "Beanpole",
        ],
        cards: [
            (2, "Bulldozer"),
            (4, "Big Punch"),
            (1, "Bulldozer"),
            (0, "Knuckleball"),
            (1, "Snowball"),
            (2, "Wrecking Ball"),
            (1, "Ground Pound"),
            (0, "Robo Leg"),
            (3, "Iron Curtain"),
            (3, "Fortress"),
        ],
        formation: 3,
        skill: (-0.05, 0.03),
        system: |w| {
            w.pass_threshold = 0.74;
            w.dribble = 0.10;
        },
        color: Color::from_hex(0xff8d80),
        bare_arms: true,
    },
    Team {
        name: "Net Profit",
        style: "Tiki-taka",
        detail: "Accountants. Every pass is a safe investment.",
        habits: [
            "Pass quickly",
            "Bend it round you",
            "Lose every shoulder barge",
        ],
        threat: 3.0,
        names: ["Nigel", "Priya", "Colin", "Janet", "Howard"],
        roles: [Sniper, Playmaker, Engine, Sweeper, Keeper],
        star: None,
        lean: &[
            (S::Pass, 1.0),
            (S::Vision, 0.8),
            (S::Shot, 2.2),
            (S::Composure, 1.5),
            (S::Speed, 2.4),
            (S::Tackle, 2.4),
            (S::Iq, 1.0),
            (S::Physique, -0.4),
        ],
        traits: [
            "Eagle Eye",
            "Provider",
            "Pass and Move",
            "Loudmouth",
            "Glue Hands",
        ],
        cards: [
            (1, "Maestro"),
            (0, "Give and Go"),
            (4, "Sergeant"),
            (3, "Interceptor"),
            (2, "Metronome"),
            (1, "Puppeteer"),
            (0, "Long Shot"),
            (2, "Hot Potato"),
            (1, "Perfect Pitch"),
            (0, "Dead Eye"),
        ],
        formation: 0,
        skill: (0.18, 0.18),
        system: |w| {
            w.pass_threshold = 0.50;
            w.patience = 0.6;
            w.one_two = 0.5;
            w.dribble = -0.35;
            w.lead = 0.2;
        },
        color: Color::from_hex(0xa9bddb),
        bare_arms: false,
    },
    Team {
        name: "Studio Five-a-Side",
        style: "Dribblers",
        detail: "Here for the music. Stayed for the skill moves.",
        habits: [
            "Never stop running",
            "Keeper joins the attack",
            "Rarely tackle",
        ],
        threat: 2.8,
        names: ["Ziggy", "Velvet", "Boogie", "Hustle", "Mirrorball"],
        roles: [Trickster, Engine, Winger, Engine, Rover],
        star: None,
        lean: &[
            (S::Dribble, 0.4),
            (S::Speed, 0.3),
            (S::Stamina, 0.6),
            (S::Tackle, -1.0),
        ],
        traits: [
            "Show-off",
            "Iron Lungs",
            "Golden Left",
            "Pass and Move",
            "On a Roll",
        ],
        cards: [
            (0, "Nutmeg"),
            (4, "Rush Keeper"),
            (2, "Snowball"),
            (1, "Give and Go"),
            (0, "Phantom"),
            (3, "Slipstream"),
            (2, "Avalanche"),
            (4, "Total Football"),
            (0, "Stunt Double"),
            (1, "Perpetual Motion"),
        ],
        formation: 2,
        skill: (0.0, -0.04),
        system: |w| {
            w.pass_threshold = 0.64;
            w.dribble = 0.30;
            w.one_two = 0.2;
        },
        color: Color::from_hex(0xff8cc0),
        bare_arms: false,
    },
    Team {
        name: "Crown Court",
        style: "Wing play",
        detail: "Champions. They bring their own trophy.",
        habits: [
            "Good at everything",
            "Shots that swerve",
            "Quicker with every duel won",
        ],
        threat: 5.0,
        names: [
            "The Duke",
            "The Baron",
            "Her Grace",
            "Sir Nets",
            "The Queen",
        ],
        roles: [Striker, Playmaker, Winger, Anchor, Keeper],
        star: None,
        lean: &[(S::Shot, 0.5), (S::Composure, 0.5), (S::Tackle, 0.2)],
        traits: [
            "Big Game Player",
            "Provider",
            "Golden Left",
            "Loudmouth",
            "Unbeaten",
        ],
        cards: [
            (0, "Knuckleball"),
            (2, "Snowball"),
            (3, "Iron Curtain"),
            (1, "Maestro"),
            (4, "Big Punch"),
            (0, "First Time"),
            (3, "Captain"),
            (0, "Chaos Ball"),
            (2, "Turbo"),
            (4, "Second Sight"),
        ],
        formation: 0,
        skill: (-0.04, -0.03),
        system: |w| {
            w.pass_threshold = 0.60;
            w.cross = 0.5;
            w.lead = 0.4;
            w.one_two = 0.2;
        },
        color: Color::from_hex(0xc3a4f2),
        bare_arms: false,
    },
    Team {
        name: "Prima Donna FC",
        style: "One-man team",
        detail: "Three butlers and one enormous ego.",
        habits: [
            "Everything goes to Maximilian",
            "Maximilian finishes anything",
            "Lost without Maximilian",
        ],
        threat: 4.2,
        names: ["Maximilian", "Jeeves", "Alfred", "Hudson", "Bates"],
        roles: [Striker, Playmaker, Playmaker, Playmaker, Keeper],
        star: Some(Star {
            place: 0,
            lean: &[
                (S::Shot, 2.0),
                (S::Composure, 1.5),
                (S::Physique, 2.5),
                (S::Speed, 1.2),
                (S::Dribble, 1.0),
            ],
            kit: 17,
        }),
        lean: &[(S::Pass, 0.8), (S::Vision, 0.6), (S::Tackle, -0.4)],
        traits: [
            "Goal Hungry",
            "Provider",
            "Provider",
            "Provider",
            "Loudmouth",
        ],
        cards: [
            (0, "Target Man"),
            (1, "On a String"),
            (0, "Knuckleball"),
            (2, "Maestro"),
            (0, "First Time"),
            (3, "Give and Go"),
            (0, "Overcharge"),
            (0, "Chaos Ball"),
            (2, "Puppeteer"),
            (1, "Slow Burn"),
        ],
        formation: 0,
        skill: (0.02, 0.0),
        system: |w| {
            w.pass_threshold = 0.52;
            w.feed = Some(squad::FRONT);
            w.lead = 0.3;
            w.dribble = -0.10;
        },
        color: Color::from_hex(0xf2c768),
        bare_arms: false,
    },
    Team {
        name: "Smash & Grab",
        style: "Counter-attack",
        detail: "Nick it, then leg it.",
        habits: [
            "Two stay back, two stay up",
            "Break fast when they win it",
            "Hands in your pockets",
        ],
        threat: 3.8,
        names: ["Swifty", "Knuckles", "Fingers", "The Fence", "Lookout"],
        // Two quick ones up, two hard ones at the back: see the Box formation.
        roles: [Winger, Anchor, Winger, Sweeper, Keeper],
        star: None,
        lean: &[(S::Speed, 0.1), (S::Pass, 0.2)],
        traits: [
            "Sprinter",
            "Bears a Grudge",
            "Always Offside",
            "Loudmouth",
            "Ice Cold",
        ],
        cards: [
            (0, "Counter Punch"),
            (3, "Interceptor"),
            (2, "Counter Punch"),
            (1, "Magnet"),
            (0, "Slipstream"),
            (2, "Pickpocket"),
            (0, "Turbo"),
            (1, "Black Hole"),
            (4, "Clean Sheet"),
            (3, "Lasso"),
        ],
        formation: 3,
        skill: (-0.03, 0.0),
        system: |w| {
            w.counter = 2.2;
            w.line = -0.10;
            w.compact = 0.5;
            w.lead = 0.3;
        },
        color: Color::from_hex(0xd3d6de),
        bare_arms: false,
    },
    Team {
        name: "The Number 9 Bus",
        style: "Park the bus",
        detail: "Parked in front of goal since 1974.",
        habits: [
            "Everybody defends",
            "Hardly ever come out",
            "Late. Then three goals at once",
        ],
        threat: 1.8,
        names: ["Doris", "Reg", "Maureen", "Stan", "Inspector"],
        roles: [Poacher, Anchor, Anchor, Sweeper, Wall],
        star: None,
        lean: &[(S::Tackle, 0.6), (S::Speed, -0.4), (S::Dribble, -0.4)],
        traits: [
            "Big Game Player",
            "Homebird",
            "Homebird",
            "Old Head",
            "On a Roll",
        ],
        cards: [
            (4, "Cardboard Twin"),
            (3, "Interceptor"),
            (1, "Cactus"),
            (2, "Iron Curtain"),
            (0, "Fox in the Box"),
            (3, "Jet Slide"),
            (1, "Barricade"),
            (4, "Shutter"),
            (4, "Octopus"),
            (2, "Fortress"),
        ],
        formation: 4,
        skill: (-0.02, 0.06),
        system: |w| {
            w.line = -0.18;
            w.pass_threshold = 0.60;
            w.compact = 0.9;
            w.dribble = -0.20;
        },
        color: Color::from_hex(0xff9c86),
        bare_arms: false,
    },
    Team {
        name: "Cloud Nine",
        style: "Route one",
        detail: "The ball has not touched the grass since kick-off.",
        habits: [
            "High balls all match",
            "Aim for Wingnut",
            "Clumsy on the ground",
        ],
        threat: 2.2,
        names: ["Wingnut", "Biggles", "Amelia", "Otto", "Tower"],
        roles: [Striker, Winger, Sniper, Playmaker, Rover],
        star: None,
        lean: &[
            (S::Pass, 0.8),
            (S::Dribble, -0.6),
            (S::Vision, 0.6),
            (S::Speed, 0.4),
            (S::Tackle, 1.0),
            (S::Shot, 1.0),
        ],
        traits: [
            "Beanpole",
            "Golden Left",
            "Golden Left",
            "Loudmouth",
            "Beanpole",
        ],
        cards: [
            (3, "Airmail"),
            (0, "Target Man"),
            (2, "Airmail"),
            (4, "Quarterback"),
            (1, "Wings"),
            (0, "First Time"),
            (3, "On a String"),
            (4, "Launch"),
            (0, "Giraffe Neck"),
            (1, "Archangel"),
        ],
        formation: 1,
        skill: (0.10, 0.08),
        system: |w| {
            w.long_ball = 0.45;
            w.feed = Some(squad::FRONT);
            w.cross = 0.4;
            w.dribble = -0.25;
        },
        color: Color::from_hex(0xe0b98f),
        bare_arms: false,
    },
    Team {
        name: "High Noon",
        style: "Shoot on sight",
        detail: "They shoot first. They also shoot second.",
        habits: [
            "Shoot from anywhere",
            "Hit it very hard",
            "Nobody runs in behind",
        ],
        threat: 3.0,
        names: ["Cactus Jo", "Quickdraw", "Dusty", "Doc", "Sheriff"],
        roles: [Sniper, Sniper, Sniper, Sweeper, Keeper],
        star: None,
        lean: &[
            (S::Shot, 1.2),
            (S::Composure, 0.8),
            (S::Tackle, 1.2),
            (S::Speed, 1.2),
            (S::Pass, 0.6),
        ],
        traits: [
            "Eagle Eye",
            "Eagle Eye",
            "Ice Cold",
            "Bears a Grudge",
            "Unbeaten",
        ],
        cards: [
            (0, "Long Shot"),
            (1, "Long Shot"),
            (0, "Robo Leg"),
            (2, "Bank Shot"),
            (3, "Lasso"),
            (2, "Bullet Time"),
            (0, "Railgun"),
            (1, "Knuckleball"),
            (2, "Dead Eye"),
            (0, "Comet"),
        ],
        formation: 0,
        skill: (0.15, 0.15),
        system: |w| {
            w.range = 500.0;
            w.dribble = -0.10;
        },
        color: Color::from_hex(0xe9b06a),
        bare_arms: false,
    },
    Team {
        name: "Press Gang",
        style: "High press",
        detail: "All hands on your heels.",
        habits: [
            "Two chase the ball at all times",
            "Never tire",
            "Leave space behind them",
        ],
        threat: 3.6,
        names: ["Scurvy", "Bones", "Salty", "Barnacle", "Kraken"],
        roles: [Engine, Engine, Enforcer, Engine, Wall],
        star: None,
        lean: &[(S::Tackle, 0.4), (S::Stamina, 0.5), (S::Shot, 0.8)],
        traits: [
            "Iron Lungs",
            "Early Bird",
            "Hot Head",
            "Iron Lungs",
            "On a Roll",
        ],
        cards: [
            (1, "Jet Slide"),
            (2, "Snowball"),
            (0, "Counter Punch"),
            (4, "Octopus"),
            (3, "Pickpocket"),
            (1, "Vampire"),
            (3, "Adrenaline"),
            (2, "Avalanche"),
            (0, "Hot Potato"),
            (4, "Kraken"),
        ],
        formation: 2,
        skill: (0.0, 0.05),
        system: |w| {
            w.pressers = 2;
            w.line = 0.08;
        },
        color: Color::from_hex(0x6fc4cf),
        bare_arms: false,
    },
    Team {
        name: "Total Nonsense",
        style: "Total football, sort of",
        detail: "Nobody knows who plays where. Least of all them.",
        habits: [
            "Change formation all the time",
            "Even the defender attacks",
            "Silly at the back",
        ],
        threat: 1.8,
        names: ["Bonkers", "Giggles", "Wobble", "Honk", "Custard"],
        roles: [Trickster, Trickster, Poacher, Trickster, Acrobat],
        star: None,
        lean: &[(S::Tackle, -0.6), (S::Iq, -1.0)],
        traits: [
            "Poser",
            "Show-off",
            "Always Offside",
            "Daydreamer",
            "Butterfingers",
        ],
        cards: [
            (0, "Bank Shot"),
            (1, "Nutmeg"),
            (2, "Knuckleball"),
            (3, "Phantom"),
            (4, "Big Punch"),
            (1, "Stunt Double"),
            (2, "Chaos Ball"),
            (3, "Hall of Mirrors"),
            (0, "Nutmeg"),
            (0, "Pinball"),
        ],
        formation: 2,
        skill: (0.0, -0.05),
        system: |w| {
            w.shuffle = 7.0;
            w.overload = true;
            w.dribble = 0.25;
        },
        color: Color::from_hex(0xffc04d),
        bare_arms: false,
    },
    Team {
        name: "Ctrl Alt Defeat",
        style: "Tiki-taka",
        detail: "Have you tried turning your defence off and on again?",
        habits: [
            "One touch, then pass",
            "Heat up with every pass",
            "Never put a foot wrong",
        ],
        threat: 4.2,
        names: ["Unit 9", "Unit 10", "Unit 7", "Unit 4", "Firewall"],
        roles: [Sniper, Playmaker, Engine, Sweeper, Keeper],
        star: None,
        lean: &[
            (S::Pass, 1.0),
            (S::Vision, 1.0),
            (S::Iq, 1.5),
            (S::Dribble, -0.8),
        ],
        traits: [
            "Eagle Eye",
            "Provider",
            "Pass and Move",
            "Loudmouth",
            "Ice Cold",
        ],
        cards: [
            (0, "Hot Potato"),
            (0, "Robo Leg"),
            (1, "Give and Go"),
            (3, "Magnet"),
            (4, "Second Sight"),
            (2, "Hot Potato"),
            (0, "Railgun"),
            (0, "Inferno"),
            (1, "Perfect Pitch"),
            (3, "Grandmaster"),
        ],
        formation: 0,
        skill: (0.10, 0.04),
        system: |w| {
            w.pass_threshold = 0.42;
            w.patience = 0.5;
            w.one_two = 0.6;
            w.dribble = -0.40;
            w.lead = 0.3;
        },
        color: Color::from_hex(0x7fe0d8),
        bare_arms: false,
    },
    Team {
        name: "Nosferatu Nil",
        style: "Slow burn",
        detail: "Slow starters. Do not let it get dark.",
        habits: [
            "Get better as the clock runs",
            "Tackles drain your stamina",
            "Win it, bite, run",
        ],
        threat: 4.0,
        names: ["Vlad", "Carmilla", "Orlok", "Igor", "The Count"],
        roles: [Striker, Trickster, Winger, Enforcer, Acrobat],
        star: None,
        lean: &[(S::Speed, 0.3), (S::Tackle, 0.4), (S::Physique, 0.3)],
        traits: [
            "Slow Starter",
            "Slow Starter",
            "Slow Starter",
            "Bears a Grudge",
            "Unbeaten",
        ],
        cards: [
            (3, "Vampire"),
            (0, "Vampire"),
            (2, "Slipstream"),
            (1, "Phantom"),
            (1, "Blink"),
            (3, "The Count"),
            (4, "Deep Freeze"),
            (0, "The Count"),
            (2, "Counter Punch"),
            (0, "Fashionably Late"),
        ],
        formation: 0,
        skill: (-0.06, -0.04),
        system: |w| {
            w.late = 0.05;
            w.dribble = 0.15;
        },
        color: Color::from_hex(0xf26d7d),
        bare_arms: false,
    },
    Team {
        name: "Area 51-a-Side",
        style: "Suffocation",
        detail: "This match never happened.",
        habits: [
            "The ball bends to them",
            "You slow down near them",
            "Three eyes on every pass",
        ],
        threat: 4.7,
        names: ["Zorp", "Blip", "Glorb", "Vex", "Mothership"],
        roles: [Trickster, Sniper, Playmaker, Sweeper, Rover],
        star: None,
        lean: &[(S::Vision, 0.8), (S::Iq, 1.0), (S::Shot, 0.3)],
        traits: [
            "Show-off",
            "Eagle Eye",
            "Provider",
            "Loudmouth",
            "Glue Hands",
        ],
        cards: [
            (3, "Magnet"),
            (0, "Blink"),
            (2, "On a String"),
            (1, "Long Shot"),
            (3, "Black Hole"),
            (4, "Portal"),
            (2, "Slow Burn"),
            (2, "Magnet"),
            (1, "Refraction"),
            (4, "Wormhole"),
        ],
        formation: 3,
        skill: (0.02, 0.02),
        system: |w| {
            w.pass_threshold = 0.54;
            w.compact = 0.4;
            w.one_two = 0.3;
            w.lead = 0.2;
        },
        color: Color::from_hex(0x9be08a),
        bare_arms: false,
    },
];

/// Teams of the leagues come after the ones that travel. Their outfits are drawn, not
/// painted, so their kits start here.
pub(crate) const DRAWN_KITS: usize = 100;

pub(crate) fn team(id: usize) -> &'static Team {
    static TRAVELLING: [Team; 16] = TEAMS;
    static AT_HOME: [Team; 9] = bosses::BOSSES;
    TRAVELLING
        .get(id)
        .unwrap_or_else(|| &AT_HOME[(id - TRAVELLING.len()) % AT_HOME.len()])
}

/// The team that owns a ground of a league.
pub(crate) fn boss_of(league: usize, ground: usize) -> usize {
    TEAMS.len() + league * 3 + ground
}

pub(crate) fn is_boss(id: usize) -> bool {
    id >= TEAMS.len()
}

pub(crate) fn kit_of(id: usize) -> usize {
    match id.checked_sub(TEAMS.len()) {
        Some(boss) => DRAWN_KITS + boss,
        None => id + 1,
    }
}

#[cfg(test)]
pub(crate) fn by_name(name: &str) -> Option<usize> {
    (0..TEAMS.len() + bosses::BOSSES.len()).find(|id| team(*id).name == name)
}

// How far a team may turn up from where its threat belongs. Small keeps runs strictly
// in order of threat, large mixes them up.
const SURPRISE: f32 = 0.85;

/// The opponents of a run. Every match has a threat it should have, rising evenly from
/// 1 to 5. The closer a team's own threat is to it, the likelier the team is drawn, so
/// two runs differ but the hard teams still wait near the end. New teams only need a
/// threat to take part.
pub(crate) fn draw_fixtures(seed: &Seed) -> Vec<usize> {
    draw_between(seed, "fixtures", RUN_LENGTH, 1.0, 5.0)
}

/// So many teams, whose threat rises from one number to another.
pub(crate) fn draw_between(
    seed: &Seed,
    purpose: &str,
    count: usize,
    first: f32,
    last: f32,
) -> Vec<usize> {
    let stream = seed.stream(purpose, 0);
    let mut left: Vec<usize> = (0..TEAMS.len()).collect();
    let draw = |n: usize| {
        let wanted = first + (last - first) * n as f32 / (count - 1).max(1) as f32;
        let weight = |team: &usize| {
            let off = (TEAMS[*team].threat - wanted) / SURPRISE;
            (-off * off).exp()
        };
        let total: f32 = left.iter().map(weight).sum();
        let mut ticket = stream.gen_range(0.0, total);
        let drawn = left.iter().position(|team| {
            ticket -= weight(team);
            ticket <= 0.0
        });
        left.swap_remove(drawn.unwrap_or(0))
    };
    (0..count).map(draw).collect()
}

/// How many of their cards a team brings: one more for every match of a run.
fn cards_by(late: f32) -> usize {
    1 + (late * (RUN_LENGTH - 1) as f32).round() as usize
}

/// Puts the team for the current match on the pitch as the away side.
pub(crate) fn line_up(game: &mut Game) {
    let id = game.fixtures[game.stage - 1];
    let team = team(id);
    game.players.truncate(5);
    // From 0 in the first match of a cup to 1 in the last.
    let late = game.late();
    for (place, name) in team.names.iter().enumerate() {
        let role = team.roles[place];
        let earlier = team.roles[..place].iter().filter(|r| **r == role);
        let mut p = squad::recruit(name, role, earlier.count(), Side::Away);
        let star = team.star.as_ref().filter(|s| s.place == place);
        p.kit = star.map_or(kit_of(id), |s| s.kit);
        // Below your own five in the first match, then better every match. The steps
        // are largest early on, when your upgrades count most.
        let first = 0.25 * (1.0 - late).powi(6);
        let level =
            1.85 * late.powf(0.8) + 0.4 * late.powi(4) - first - if p.keeper { 0.55 } else { 0.8 };
        let own = star.map_or(&[][..], |s| s.lean);
        for stat in squad::used_stats(p.keeper) {
            if p.keeper && matches!(stat, S::Stamina | S::Vision | S::Iq) {
                continue;
            }
            let leans = team.lean.iter().chain(own).filter(|(s, _)| s == stat);
            let lean: f32 = leans.map(|(_, by)| by).sum();
            p.extra.push((*stat, level + lean));
        }
        p.person.traits.extend(traits::by_name(team.traits[place]));
        let known = team.cards.iter().take(cards_by(late));
        for (_, title) in known.filter(|(owner, _)| *owner == place) {
            upgrades::grant(&mut p, title);
        }
        upgrades::rebuild(&mut p);
        game.players.push(p);
    }
    game.skill[1] = mind::Skill::opponents(late, game.settings.difficulty);
    game.skill[1].add(team.skill.0, team.skill.1);
    game.formations[1] = team.formation;
    game.weights[1] = Weights::default();
    (team.system)(&mut game.weights[1]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_differ_never_repeat_a_team_and_get_harder_toward_the_end() {
        let runs: Vec<_> = (0..300)
            .map(|n| draw_fixtures(&Seed::typed(&format!("RUN{n}")).unwrap()))
            .collect();
        assert!(runs.iter().all(|run| run.len() == RUN_LENGTH));
        let mut average = [0.0; RUN_LENGTH];
        let mut seen = [0; TEAMS.len()];
        for run in &runs {
            for (n, team) in run.iter().enumerate() {
                assert!(!run[..n].contains(team));
                average[n] += TEAMS[*team].threat / runs.len() as f32;
                seen[*team] += 1;
            }
        }
        assert!(average.windows(2).all(|w| w[1] > w[0]), "{average:?}");
        assert!(
            average[0] < 2.1 && average[RUN_LENGTH - 1] > 4.2,
            "{average:?}"
        );
        // Nobody is left out, and nobody is always there.
        assert!(seen.iter().all(|n| (60..300).contains(n)), "{seen:?}");
        let mut firsts: Vec<usize> = runs.iter().map(|run| run[0]).collect();
        firsts.sort();
        firsts.dedup();
        assert!(firsts.len() >= 4);
        let again = draw_fixtures(&Seed::typed("run7").unwrap());
        assert_eq!(again, runs[7]);
    }

    #[test]
    fn every_team_lines_up_complete_and_gets_stronger_and_smarter() {
        for (team, about) in TEAMS.iter().enumerate() {
            let mut before = (f32::MIN, 0, 0.0);
            for stage in 1..=RUN_LENGTH {
                let mut game = Game::new();
                game.stage = stage;
                game.fixtures[stage - 1] = team;
                line_up(&mut game);
                assert_eq!(game.players.len(), 10);
                assert!(game.players[9].keeper && !game.players[8].keeper);
                let away = &game.players[5..];
                assert!(away.iter().all(|p| p.side == Side::Away));
                let total: f32 = away[..4]
                    .iter()
                    .flat_map(|p| &p.extra)
                    .map(|(_, by)| by)
                    .sum();
                let cards: usize = away.iter().map(|p| p.cards.len()).sum();
                assert!(cards >= stage, "{}", about.name);
                assert!(away.iter().all(|p| p.person.traits.len() == 1));
                let now = (total, cards, game.skill[1].attack);
                assert!(now.0 > before.0 && now.1 >= before.1 && now.2 > before.2);
                before = now;
            }
            // Everybody gets something they can use, and nothing twice.
            let mut mates = Vec::new();
            for (n, (place, title)) in about.cards.iter().enumerate() {
                assert!(!about.cards[..n].contains(&(*place, *title)), "{title}");
                let card = upgrades::by_title(title).unwrap_or_else(|| panic!("{title}?"));
                let mut p = squad::recruit("x", about.roles[*place], 0, Side::Away);
                assert!(card.suits(&p), "{}: {title}", about.name);
                upgrades::grant(&mut p, title);
                mates.push(card.power.is_some());
            }
            assert!(mates.contains(&true), "{} have no key", about.name);
        }
    }
}
