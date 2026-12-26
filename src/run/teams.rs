//! The sixteen teams a run can bring. Each has its own look, line-up, abilities and a
//! system it plays by. A run picks eight of them; how strong they are also depends on
//! when you meet them.
use crate::ai::Weights;
use crate::seed::Seed;
use crate::*;
use Ability as A;
use PlayerRole::{
    Acrobat, Anchor, Enforcer, Engine, Keeper, Playmaker, Poacher, Rover, Sniper, Striker, Sweeper,
    Trickster, Wall, Winger,
};
use UpgradeStat as S;

/// One player the whole team is built around.
struct Star {
    place: usize,
    lean: &'static [(UpgradeStat, f32)],
    /// Column of their own look in the kit pictures.
    kit: usize,
}

pub(crate) struct Team {
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    /// What to expect, in a few words each.
    pub(crate) habits: [&'static str; 3],
    /// How hard they are, from 1 to 5. Decides how late in a run they tend to turn up.
    pub(crate) threat: f32,
    /// Front, left, right, back and the keeper.
    names: [&'static str; 5],
    roles: [PlayerRole; 5],
    star: Option<Star>,
    // Added to everyone's stats.
    lean: &'static [(UpgradeStat, f32)],
    // Who has what. They bring the first few, and one more for every match played.
    abilities: [(usize, Ability); RUN_LENGTH],
    formation: usize,
    // Added to their skill in attack and defence.
    skill: (f32, f32),
    /// Their system: how these weights differ from the usual.
    system: fn(&mut Weights),
    /// Text colour that goes with the kit.
    pub(crate) color: Color,
    /// Sleeveless, so their arms show.
    pub(crate) bare_arms: bool,
}

pub(crate) const TEAMS: [Team; 16] = [
    Team {
        name: "The Dog & Duck",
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
        abilities: [
            (3, A::Reckless),
            (0, A::FoxInTheBox),
            (1, A::Bulldozer),
            (0, A::BankShot),
            (2, A::GiveAndGo),
            (4, A::BigPunch),
            (3, A::Cactus),
            (2, A::TargetMan),
        ],
        formation: 4,
        skill: (0.0, 0.0),
        system: |w| w.pass_threshold = 0.58,
        color: Color::from_hex(0x8fd0a4),
        bare_arms: false,
    },
    Team {
        name: "Fringe Benefits",
        detail: "Nobody understands them. Neither will your defence.",
        habits: ["Dribble at you", "Leave decoys behind", "Easy to outmuscle"],
        threat: 2.0,
        names: ["Raven", "Dorian", "Vesper", "Lenore", "Grim"],
        roles: [Trickster, Winger, Trickster, Playmaker, Acrobat],
        star: None,
        lean: &[(S::Dribble, 0.3), (S::Speed, -0.5), (S::Physique, -1.0)],
        abilities: [
            (0, A::Phantom),
            (1, A::Nutmeg),
            (2, A::Phantom),
            (3, A::Maestro),
            (2, A::Nutmeg),
            (0, A::HallOfMirrors),
            (4, A::NineLives),
            (1, A::Slipstream),
        ],
        formation: 1,
        skill: (0.0, -0.06),
        system: |w| w.pass_threshold = 0.72,
        color: Color::from_hex(0xf0788f),
        bare_arms: false,
    },
    Team {
        name: "Swole United",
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
        abilities: [
            (3, A::Bulldozer),
            (4, A::BigPunch),
            (2, A::Bulldozer),
            (0, A::Knuckleball),
            (1, A::Snowball),
            (3, A::WreckingBall),
            (1, A::Reckless),
            (0, A::RoboLeg),
        ],
        formation: 3,
        skill: (-0.05, 0.03),
        system: |w| w.pass_threshold = 0.74,
        color: Color::from_hex(0xff8d80),
        bare_arms: true,
    },
    Team {
        name: "Net Profit",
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
        abilities: [
            (1, A::Maestro),
            (0, A::GiveAndGo),
            (4, A::Quarterback),
            (3, A::Interceptor),
            (2, A::OnAString),
            (1, A::Puppeteer),
            (0, A::LongShot),
            (2, A::HotPotato),
        ],
        formation: 0,
        skill: (0.18, 0.18),
        system: |w| w.pass_threshold = 0.50,
        color: Color::from_hex(0xa9bddb),
        bare_arms: false,
    },
    Team {
        name: "Studio Five-a-Side",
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
        abilities: [
            (0, A::Nutmeg),
            (4, A::RushKeeper),
            (2, A::Snowball),
            (1, A::GiveAndGo),
            (0, A::Phantom),
            (3, A::Slipstream),
            (2, A::Avalanche),
            (4, A::TotalFootball),
        ],
        formation: 2,
        skill: (0.0, -0.04),
        system: |w| w.pass_threshold = 0.64,
        color: Color::from_hex(0xff8cc0),
        bare_arms: false,
    },
    Team {
        name: "Crown Court",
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
        abilities: [
            (0, A::Knuckleball),
            (2, A::Snowball),
            (3, A::Bulldozer),
            (1, A::Maestro),
            (4, A::BigPunch),
            (0, A::FirstTime),
            (3, A::Captain),
            (0, A::ChaosBall),
        ],
        formation: 0,
        skill: (-0.04, -0.03),
        system: |w| w.pass_threshold = 0.60,
        color: Color::from_hex(0xc3a4f2),
        bare_arms: false,
    },
    Team {
        name: "Prima Donna FC",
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
        abilities: [
            (0, A::TargetMan),
            (1, A::OnAString),
            (0, A::Knuckleball),
            (2, A::Maestro),
            (0, A::FirstTime),
            (3, A::GiveAndGo),
            (2, A::Puppeteer),
            (0, A::ChaosBall),
        ],
        formation: 0,
        skill: (0.02, 0.0),
        system: |w| {
            w.pass_threshold = 0.52;
            w.feed = Some(squad::FRONT);
        },
        color: Color::from_hex(0xf2c768),
        bare_arms: false,
    },
    Team {
        name: "Smash & Grab",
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
        abilities: [
            (0, A::CounterPunch),
            (3, A::Interceptor),
            (2, A::CounterPunch),
            (1, A::Magnet),
            (0, A::Slipstream),
            (4, A::Quarterback),
            (2, A::Nutmeg),
            (1, A::BlackHole),
        ],
        formation: 3,
        skill: (-0.03, 0.0),
        system: |w| {
            w.counter = 2.2;
            w.line = -0.10;
        },
        color: Color::from_hex(0xd3d6de),
        bare_arms: false,
    },
    Team {
        name: "The Number 9 Bus",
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
        abilities: [
            (4, A::Cutout),
            (3, A::Interceptor),
            (1, A::Cactus),
            (2, A::Reckless),
            (0, A::FoxInTheBox),
            (3, A::JetSlide),
            (4, A::NineLives),
            (1, A::Bulldozer),
        ],
        formation: 4,
        skill: (-0.02, 0.06),
        system: |w| {
            w.line = -0.18;
            w.pass_threshold = 0.60;
        },
        color: Color::from_hex(0xff9c86),
        bare_arms: false,
    },
    Team {
        name: "Cloud Nine",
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
        abilities: [
            (3, A::Airmail),
            (0, A::TargetMan),
            (2, A::Airmail),
            (4, A::Quarterback),
            (1, A::Wings),
            (0, A::FirstTime),
            (3, A::OnAString),
            (1, A::Archangel),
        ],
        formation: 1,
        skill: (0.10, 0.08),
        system: |w| {
            w.long_ball = 0.45;
            w.feed = Some(squad::FRONT);
        },
        color: Color::from_hex(0xe0b98f),
        bare_arms: false,
    },
    Team {
        name: "High Noon",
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
        abilities: [
            (0, A::LongShot),
            (1, A::LongShot),
            (0, A::RoboLeg),
            (2, A::BankShot),
            (3, A::Cactus),
            (2, A::BulletTime),
            (0, A::Railgun),
            (1, A::Knuckleball),
        ],
        formation: 0,
        skill: (0.15, 0.15),
        system: |w| w.range = 500.0,
        color: Color::from_hex(0xe9b06a),
        bare_arms: false,
    },
    Team {
        name: "Press Gang",
        detail: "All hands on your heels.",
        habits: [
            "Two chase the ball at all times",
            "Never tire",
            "Leave space behind them",
        ],
        threat: 3.6,
        names: ["Scurvy", "Bones", "Salty", "Barnacle", "Kraken"],
        roles: [Engine, Engine, Enforcer, Engine, Acrobat],
        star: None,
        lean: &[(S::Tackle, 0.4), (S::Stamina, 0.5), (S::Shot, 0.8)],
        abilities: [
            (1, A::JetSlide),
            (2, A::Snowball),
            (0, A::CounterPunch),
            (4, A::Octopus),
            (3, A::Interceptor),
            (1, A::Vampire),
            (2, A::Avalanche),
            (0, A::HotPotato),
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
        abilities: [
            (0, A::BankShot),
            (1, A::Nutmeg),
            (2, A::Knuckleball),
            (3, A::Phantom),
            (4, A::BigPunch),
            (2, A::ChaosBall),
            (0, A::Nutmeg),
            (3, A::HallOfMirrors),
        ],
        formation: 2,
        skill: (0.0, -0.05),
        system: |w| {
            w.shuffle = 7.0;
            w.overload = true;
        },
        color: Color::from_hex(0xffc04d),
        bare_arms: false,
    },
    Team {
        name: "Ctrl Alt Defeat",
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
        abilities: [
            (0, A::HotPotato),
            (0, A::RoboLeg),
            (1, A::GiveAndGo),
            (3, A::Magnet),
            (4, A::DeepFreeze),
            (2, A::HotPotato),
            (0, A::Railgun),
            (0, A::Inferno),
        ],
        formation: 0,
        skill: (0.10, 0.04),
        system: |w| w.pass_threshold = 0.40,
        color: Color::from_hex(0x7fe0d8),
        bare_arms: false,
    },
    Team {
        name: "Nosferatu Nil",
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
        abilities: [
            (3, A::Vampire),
            (0, A::Vampire),
            (2, A::Slipstream),
            (1, A::Phantom),
            (3, A::VampireLord),
            (4, A::NineLives),
            (0, A::VampireLord),
            (2, A::CounterPunch),
        ],
        formation: 0,
        skill: (-0.06, -0.04),
        system: |w| w.late = 0.075,
        color: Color::from_hex(0xf26d7d),
        bare_arms: false,
    },
    Team {
        name: "Area 51-a-Side",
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
        abilities: [
            (3, A::Magnet),
            (0, A::Wings),
            (2, A::OnAString),
            (1, A::LongShot),
            (3, A::BlackHole),
            (4, A::Portal),
            (0, A::Archangel),
            (2, A::Magnet),
        ],
        formation: 3,
        skill: (0.02, 0.02),
        system: |w| w.pass_threshold = 0.54,
        color: Color::from_hex(0x9be08a),
        bare_arms: false,
    },
];

// How far a team may turn up from where its threat belongs. Small keeps runs strictly
// in order of threat, large mixes them up.
const SURPRISE: f32 = 0.85;

/// The opponents of a run. Every match has a threat it should have, rising evenly from
/// 1 to 5. The closer a team's own threat is to it, the likelier the team is drawn, so
/// two runs differ but the hard teams still wait near the end. New teams only need a
/// threat to take part.
pub(crate) fn draw_fixtures(seed: &Seed) -> [usize; RUN_LENGTH] {
    let stream = seed.stream("fixtures", 0);
    let mut left: Vec<usize> = (0..TEAMS.len()).collect();
    std::array::from_fn(|n| {
        let wanted = 1.0 + 4.0 * n as f32 / (RUN_LENGTH - 1) as f32;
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
    })
}

/// Every stat a player of this kind makes use of.
fn used_stats(keeper: bool) -> &'static [UpgradeStat] {
    if keeper {
        &[
            S::Dive,
            S::Hands,
            S::Height,
            S::Agility,
            S::Reaction,
            S::Pass,
        ]
    } else {
        &[
            S::Shot,
            S::Dribble,
            S::Pass,
            S::Tackle,
            S::Physique,
            S::Speed,
            S::Stamina,
            S::Vision,
            S::Iq,
            S::Composure,
        ]
    }
}

/// Puts the team for the current match on the pitch as the away side.
pub(crate) fn line_up(game: &mut Game) {
    let team = &TEAMS[game.fixtures[game.stage - 1]];
    game.players.truncate(5);
    // From 0 in the first match to 1 in the last.
    let late = (game.stage - 1) as f32 / (RUN_LENGTH - 1) as f32;
    for (place, name) in team.names.iter().enumerate() {
        let role = team.roles[place];
        let earlier = team.roles[..place].iter().filter(|r| **r == role);
        let mut p = squad::recruit(name, role, earlier.count(), Side::Away);
        let star = team.star.as_ref().filter(|s| s.place == place);
        p.kit = star.map_or(game.fixtures[game.stage - 1] + 1, |s| s.kit);
        // Below your own five in the first match, then better every match. The steps
        // are largest early on, when your upgrades count most.
        let first = 0.25 * (1.0 - late).powi(6);
        let level =
            1.85 * late.powf(0.8) + 0.4 * late.powi(4) - first - if p.keeper { 0.55 } else { 0.8 };
        let own = star.map_or(&[][..], |s| s.lean);
        for stat in used_stats(p.keeper) {
            let leans = team.lean.iter().chain(own).filter(|(s, _)| s == stat);
            let lean: f32 = leans.map(|(_, by)| by).sum();
            let value = p.stats.get_mut(*stat);
            *value = (*value + level + lean).clamp(1.0, 10.0);
        }
        let known = team.abilities.iter().take(game.stage);
        let mine = known.filter(|(owner, _)| *owner == place);
        p.abilities = mine.map(|(_, ability)| *ability).collect();
        game.players.push(p);
    }
    let level = ai::Skill::opponents(late);
    game.skill[1] = ai::Skill {
        attack: level.attack + team.skill.0,
        defence: level.defence + team.skill.1,
    };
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
            let mut before = (0.0, 0, 0.0);
            for stage in 1..=RUN_LENGTH {
                let mut game = Game::new();
                game.stage = stage;
                game.fixtures[stage - 1] = team;
                line_up(&mut game);
                assert_eq!(game.players.len(), 10);
                assert!(game.players[9].keeper && !game.players[8].keeper);
                let away = &game.players[5..];
                assert!(away.iter().all(|p| p.side == Side::Away));
                let total: f32 = away[..4].iter().map(|p| p.stats.iq + p.stats.speed).sum();
                let abilities: usize = away.iter().map(|p| p.abilities.len()).sum();
                assert_eq!(abilities, stage);
                let now = (total, abilities, game.skill[1].attack);
                assert!(now.0 > before.0 && now.1 > before.1 && now.2 > before.2);
                before = now;
            }
            // Nobody has something twice, or grown out of an ability they never had.
            for (n, (place, ability)) in about.abilities.iter().enumerate() {
                let earlier: Vec<Ability> = about.abilities[..n]
                    .iter()
                    .filter(|(owner, _)| owner == place)
                    .map(|(_, a)| *a)
                    .collect();
                assert!(!earlier.contains(ability), "{}: {ability:?}", about.name);
                let keeper = upgrades::card_of(*ability).keeper;
                assert_eq!(keeper, *place == 4, "{}: {ability:?}", about.name);
                let grown = upgrades::card_of(*ability).quality == 4;
                let root = earlier
                    .iter()
                    .any(|a| abilities::evolution(*a).is_some_and(|e| e.into == *ability));
                assert!(!grown || root, "{}: {ability:?} from nothing", about.name);
            }
        }
    }
}
