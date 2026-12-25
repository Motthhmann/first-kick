//! The six teams of a run. Each has its own look, line-up, habits and abilities. How
//! strong they are depends only on when in the run you meet them.
use crate::*;
use Ability as A;
use PlayerRole::{Anchor, Playmaker, Striker, Winger};
use UpgradeStat as S;
use macroquad::rand::gen_range;

pub(crate) struct Team {
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    /// What to expect, in a few words each.
    pub(crate) habits: [&'static str; 3],
    /// Front, left, right, back and the keeper.
    names: [&'static str; 5],
    roles: [PlayerRole; 4],
    // Added to everyone's stats.
    lean: &'static [(UpgradeStat, f32)],
    // Who has what. They bring the first few, and more of them later in the run.
    abilities: [(usize, Ability); 6],
    formation: usize,
    // Added to their skill in attack and defence.
    skill: (f32, f32),
    // How good a pass has to look before they play it: low moves the ball quickly.
    patience: f32,
    /// Text colour that goes with the kit.
    pub(crate) color: Color,
    /// Sleeveless, so their arms show.
    pub(crate) bare_arms: bool,
}

pub(crate) const TEAMS: [Team; RUN_LENGTH] = [
    Team {
        name: "The Dog & Duck",
        detail: "Pub side. Warmed up with a pint.",
        habits: ["Slow", "Hard to shove off the ball", "Defend deep"],
        names: ["Baz", "Terry", "Nobby", "Big Kev", "Clive"],
        roles: [Striker, Anchor, Playmaker, Anchor],
        lean: &[(S::Tackle, 0.6), (S::Physique, 1.0), (S::Speed, -0.8)],
        abilities: [
            (3, A::Reckless),
            (0, A::BankShot),
            (1, A::Bulldozer),
            (0, A::Knuckleball),
            (2, A::GiveAndGo),
            (4, A::BigPunch),
        ],
        formation: 4,
        skill: (0.0, 0.0),
        patience: 0.58,
        color: Color::from_hex(0x8fd0a4),
        bare_arms: false,
    },
    Team {
        name: "Fringe Benefits",
        detail: "Nobody understands them. Neither will your defence.",
        habits: ["Dribble at you", "Leave decoys behind", "Easy to outmuscle"],
        names: ["Raven", "Dorian", "Vesper", "Lenore", "Grim"],
        roles: [Striker, Winger, Winger, Playmaker],
        lean: &[(S::Dribble, 1.0), (S::Speed, -0.6), (S::Physique, -1.6)],
        abilities: [
            (0, A::Phantom),
            (1, A::Nutmeg),
            (2, A::Phantom),
            (3, A::Maestro),
            (2, A::Nutmeg),
            (0, A::HallOfMirrors),
        ],
        formation: 1,
        skill: (0.0, -0.08),
        patience: 0.72,
        color: Color::from_hex(0xf0788f),
        bare_arms: false,
    },
    Team {
        name: "Swole United",
        detail: "Leg day was cancelled for this.",
        habits: ["Run straight through you", "Win most duels", "Poor passers"],
        names: ["Brock", "Chad", "Duke", "Tank", "Moose"],
        roles: [Striker, Winger, Anchor, Anchor],
        lean: &[
            (S::Physique, 2.2),
            (S::Tackle, 0.8),
            (S::Pass, -1.4),
            (S::Vision, -1.0),
        ],
        abilities: [
            (3, A::Bulldozer),
            (4, A::BigPunch),
            (2, A::Bulldozer),
            (0, A::Knuckleball),
            (1, A::Snowball),
            (3, A::WreckingBall),
        ],
        formation: 3,
        skill: (-0.05, 0.03),
        patience: 0.74,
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
        names: ["Nigel", "Priya", "Colin", "Janet", "Howard"],
        roles: [Playmaker, Playmaker, Winger, Anchor],
        lean: &[
            (S::Pass, 1.8),
            (S::Vision, 1.6),
            (S::Shot, 1.4),
            (S::Speed, 0.3),
            (S::Physique, -1.0),
        ],
        abilities: [
            (1, A::Maestro),
            (0, A::GiveAndGo),
            (4, A::Quarterback),
            (3, A::Interceptor),
            (2, A::OnAString),
            (1, A::Puppeteer),
        ],
        formation: 0,
        skill: (0.10, 0.08),
        patience: 0.48,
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
        names: ["Ziggy", "Velvet", "Boogie", "Hustle", "Mirrorball"],
        roles: [Winger, Playmaker, Winger, Anchor],
        lean: &[
            (S::Dribble, 0.6),
            (S::Speed, 0.3),
            (S::Stamina, 1.0),
            (S::Tackle, -1.4),
        ],
        abilities: [
            (0, A::Nutmeg),
            (4, A::RushKeeper),
            (2, A::Snowball),
            (1, A::GiveAndGo),
            (0, A::Phantom),
            (3, A::Interceptor),
        ],
        formation: 2,
        skill: (0.0, -0.04),
        patience: 0.64,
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
        names: [
            "The Duke",
            "The Baron",
            "Her Grace",
            "Sir Nets",
            "The Queen",
        ],
        roles: [Striker, Playmaker, Winger, Anchor],
        lean: &[(S::Shot, 0.5), (S::Composure, 0.5), (S::Tackle, 0.2)],
        abilities: [
            (0, A::Knuckleball),
            (2, A::Snowball),
            (3, A::Bulldozer),
            (1, A::Maestro),
            (4, A::BigPunch),
            (0, A::FirstTime),
        ],
        formation: 0,
        skill: (-0.04, -0.03),
        patience: 0.60,
        color: Color::from_hex(0xc3a4f2),
        bare_arms: false,
    },
];

/// The pub first, the champions last, and the other four in any order.
pub(crate) fn draw_fixtures() -> [usize; RUN_LENGTH] {
    let mut order = std::array::from_fn(|i| i);
    for i in 1..RUN_LENGTH - 1 {
        order.swap(i, gen_range(i, RUN_LENGTH - 1));
    }
    order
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
    for (place, name) in team.names.iter().enumerate() {
        let role = *team.roles.get(place).unwrap_or(&PlayerRole::Keeper);
        let earlier = team.roles[..place.min(4)].iter().filter(|r| **r == role);
        let mut p = squad::recruit(name, role, earlier.count(), Side::Away);
        p.kit = game.fixtures[game.stage - 1] + 1;
        // A little below your own five in the first match, and better every match.
        let level = 0.2 * (game.stage as f32 - 1.0) - if p.keeper { 0.25 } else { 0.35 };
        for stat in used_stats(p.keeper) {
            let lean = team.lean.iter().find(|(s, _)| s == stat);
            let value = p.stats.get_mut(*stat);
            *value = (*value + level + lean.map_or(0.0, |(_, by)| *by)).clamp(1.0, 10.0);
        }
        let known = team.abilities.iter().take(game.stage);
        let mine = known.filter(|(owner, _)| *owner == place);
        p.abilities = mine.map(|(_, ability)| *ability).collect();
        game.players.push(p);
    }
    let level = ai::Skill::opponents(game.stage);
    game.skill[1] = ai::Skill {
        attack: level.attack + team.skill.0,
        defence: level.defence + team.skill.1,
    };
    game.formations[1] = team.formation;
    game.weights[1] = ai::Weights::default();
    game.weights[1].pass_threshold = team.patience;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_meets_every_team_once_with_the_champions_last() {
        for _ in 0..40 {
            let mut fixtures = draw_fixtures();
            assert!(fixtures[0] == 0 && fixtures[RUN_LENGTH - 1] == RUN_LENGTH - 1);
            fixtures.sort();
            assert_eq!(fixtures, std::array::from_fn(|i| i));
        }
    }

    #[test]
    fn every_team_lines_up_complete_and_gets_stronger_and_smarter() {
        for team in 0..TEAMS.len() {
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
                let total: f32 = away[..4].iter().map(|p| p.stats.shot + p.stats.speed).sum();
                let abilities: usize = away.iter().map(|p| p.abilities.len()).sum();
                assert_eq!(abilities, stage);
                let now = (total, abilities, game.skill[1].attack);
                assert!(now.0 > before.0 && now.1 > before.1 && now.2 > before.2);
                before = now;
                // An evolved ability only makes sense on top of the one it grew from.
                for p in away {
                    for (at, a) in p.abilities.iter().enumerate() {
                        let earlier = &p.abilities[..at];
                        assert!(!earlier.contains(a), "{} twice on {}", at, p.name);
                    }
                }
            }
        }
    }
}
