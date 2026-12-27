//! Cards that go together. When two teammates each have one half of a pair in play, both
//! get something for it. The names are paths: whatever grew out of a card counts as it.
use crate::rules::{Event as E, Gain as G, Rule, To, When, me, rule};
use crate::upgrades::{Upgrade, by_title, in_play};
use crate::*;
use UpgradeStat as S;

pub(crate) struct Synergy {
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    /// The card one of them needs, and the card the other needs.
    pub(crate) cards: [&'static str; 2],
    /// What each of the two gets.
    rules: [&'static [Rule]; 2],
}

/// A pair at work, and who the two are.
pub(crate) struct Link {
    pub(crate) synergy: &'static Synergy,
    pub(crate) players: [usize; 2],
}

const fn up(stat: UpgradeStat, by: f32) -> (G, f32) {
    (G::Stat(stat), by)
}

pub(crate) const SYNERGIES: [Synergy; 20] = [
    Synergy {
        name: "Telepathy",
        detail: "One-twos make the first faster, and the second shoots better straight after a pass.",
        cards: ["Give and Go", "First Time"],
        rules: [
            &[me(When::After(E::OneTwo, 4.0), &[(G::Pace, 0.12)])],
            &[me(
                When::After(E::Received, 2.0),
                &[up(S::Shot, 1.5), (G::Aim, 0.2)],
            )],
        ],
    },
    Synergy {
        name: "Special Delivery",
        detail: "Better crosses for one, better headers for the other.",
        cards: ["Byline", "Target Man"],
        rules: [
            &[me(
                When::Wide,
                &[up(S::Vision, 1.5), up(S::Pass, 1.0), (G::Bend, 8.0)],
            )],
            &[me(When::NearGoal, &[(G::Spring, 0.3), up(S::Shot, 1.0)])],
        ],
    },
    Synergy {
        name: "Puppet Show",
        detail: "Sharper passes for one. The other finishes better for three seconds after getting the ball.",
        cards: ["On a String", "Fox in the Box"],
        rules: [
            &[me(When::Always, &[up(S::Vision, 1.0), (G::Zip, 0.12)])],
            &[me(
                When::After(E::Received, 3.0),
                &[up(S::Shot, 2.0), up(S::Composure, 1.0)],
            )],
        ],
    },
    Synergy {
        name: "Good Cop, Bad Cop",
        detail: "One tackles harder and the other from further away while you defend.",
        cards: ["Reckless", "Interceptor"],
        rules: [
            &[me(
                When::Defending,
                &[up(S::Tackle, 1.0), up(S::Speed, 0.5)],
            )],
            &[me(When::Defending, &[(G::Reach, 7.0), up(S::Iq, 1.0)])],
        ],
    },
    Synergy {
        name: "Haunted House",
        detail: "Opponents near either of them lose the plot: -1.5 IQ and -1 Composure.",
        cards: ["Ghost", "Phantom"],
        rules: [
            &[rule(
                When::Always,
                To::Rivals(170.0),
                &[up(S::Iq, -1.5), up(S::Composure, -1.0)],
            )],
            &[rule(
                When::Always,
                To::Rivals(170.0),
                &[up(S::Iq, -1.5), up(S::Composure, -1.0)],
            )],
        ],
    },
    Synergy {
        name: "Two Is a Pack",
        detail: "Two wolves hunt better: +1 Tackle and +0.7 Speed each while you defend.",
        cards: ["Wolf Pack", "Wolf Pack"],
        rules: [
            &[me(
                When::Defending,
                &[up(S::Tackle, 1.0), up(S::Speed, 0.7)],
            )],
            &[me(
                When::Defending,
                &[up(S::Tackle, 1.0), up(S::Speed, 0.7)],
            )],
        ],
    },
    Synergy {
        name: "Breakfast Club",
        detail: "They share their snacks: both recover stamina 40% faster.",
        cards: ["Sugar Rush", "Triple Espresso"],
        rules: [
            &[me(When::Always, &[(G::Breath, 0.4), up(S::Stamina, 1.0)])],
            &[me(When::Always, &[(G::Breath, 0.4), up(S::Stamina, 1.0)])],
        ],
    },
    Synergy {
        name: "Bouncy Castle",
        detail: "Harder, straighter shots for one and +1.5 Agility for the keeper.",
        cards: ["Bank Shot", "Trampoline"],
        rules: [
            &[me(When::Always, &[(G::Aim, 0.2), (G::Power, 0.2)])],
            &[me(When::Always, &[up(S::Agility, 1.5)])],
        ],
    },
    Synergy {
        name: "Locked Up",
        detail: "Until you let one in: +1.5 Tackle for one and +1.5 Reaction for the keeper.",
        cards: ["Cactus", "Clean Sheet"],
        rules: [
            &[me(When::CleanSheet, &[up(S::Tackle, 1.5)])],
            &[me(When::CleanSheet, &[up(S::Reaction, 1.5)])],
        ],
    },
    Synergy {
        name: "Route One",
        detail: "+2 Pass for the keeper, and a 10% faster start for the other when you win the ball.",
        cards: ["Quarterback", "Counter Punch"],
        rules: [
            &[me(When::Always, &[up(S::Pass, 2.0)])],
            &[me(When::After(E::Won, 4.0), &[(G::Pace, 0.10)])],
        ],
    },
    Synergy {
        name: "Orchestra",
        detail: "After three passes in a row, both lift the whole team by 0.6 Pass and Composure.",
        cards: ["Metronome", "Captain"],
        rules: [
            &[rule(
                When::Flowing(3),
                To::Mates,
                &[up(S::Pass, 0.6), up(S::Composure, 0.6)],
            )],
            &[rule(
                When::Flowing(3),
                To::Mates,
                &[up(S::Pass, 0.6), up(S::Composure, 0.6)],
            )],
        ],
    },
    Synergy {
        name: "Chaos Theory",
        detail: "Every shot of theirs makes the next one harder, up to four times.",
        cards: ["Knuckleball", "Bank Shot"],
        rules: [
            &[me(When::Each(E::Shot, 4), &[(G::Power, 0.09)])],
            &[me(When::Each(E::Shot, 4), &[(G::Power, 0.09)])],
        ],
    },
    Synergy {
        name: "Yin and Yang",
        detail: "Light and darkness on one pitch: +1 Shot, Pass, Tackle and Speed for both.",
        cards: ["Dragon of Light", "Dragon of Darkness"],
        rules: [
            &[me(
                When::Always,
                &[
                    up(S::Shot, 1.0),
                    up(S::Pass, 1.0),
                    up(S::Tackle, 1.0),
                    up(S::Speed, 1.0),
                ],
            )],
            &[me(
                When::Always,
                &[
                    up(S::Shot, 1.0),
                    up(S::Pass, 1.0),
                    up(S::Tackle, 1.0),
                    up(S::Speed, 1.0),
                ],
            )],
        ],
    },
    Synergy {
        name: "Circus Act",
        detail: "Whoever beats somebody makes the teammates around them 6% faster.",
        cards: ["Bullfighter", "Nutmeg"],
        rules: [
            &[rule(
                When::After(E::Beat, 4.0),
                To::Mates,
                &[(G::Pace, 0.06)],
            )],
            &[rule(
                When::After(E::Beat, 4.0),
                To::Mates,
                &[(G::Pace, 0.06)],
            )],
        ],
    },
    Synergy {
        name: "Daylight Robbery",
        detail: "A ball won by one is worth +1.5 Dribble and Shot to them, and speed to the other.",
        cards: ["Pickpocket", "Slipstream"],
        rules: [
            &[me(
                When::After(E::Tackle, 5.0),
                &[up(S::Dribble, 1.5), up(S::Shot, 1.5)],
            )],
            &[me(When::After(E::Won, 4.0), &[(G::Pace, 0.08)])],
        ],
    },
    Synergy {
        name: "Late Show",
        detail: "In the last minute both shoot straighter, with +1.5 Shot.",
        cards: ["Fashionably Late", "Long Shot"],
        rules: [
            &[me(When::Late, &[up(S::Shot, 1.5), (G::Aim, 0.25)])],
            &[me(When::Late, &[up(S::Shot, 1.5), (G::Aim, 0.25)])],
        ],
    },
    Synergy {
        name: "Which Is Which",
        detail: "Nobody knows who to aim at: opponents near either of them lose 1.5 Composure.",
        cards: ["Stunt Double", "Cardboard Twin"],
        rules: [
            &[rule(
                When::Always,
                To::Rivals(190.0),
                &[up(S::Composure, -1.5)],
            )],
            &[rule(
                When::Always,
                To::Rivals(230.0),
                &[up(S::Composure, -1.5)],
            )],
        ],
    },
    Synergy {
        name: "Chain of Command",
        detail: "While you defend, both give every teammate +0.5 IQ and Tackle.",
        cards: ["Sergeant", "Captain"],
        rules: [
            &[rule(
                When::Defending,
                To::Mates,
                &[up(S::Iq, 0.5), up(S::Tackle, 0.5)],
            )],
            &[rule(
                When::Defending,
                To::Mates,
                &[up(S::Iq, 0.5), up(S::Tackle, 0.5)],
            )],
        ],
    },
    Synergy {
        name: "Relay Race",
        detail: "Both run 5% faster in their own half and tire later.",
        cards: ["Box to Box", "Overlap"],
        rules: [
            &[me(When::OwnHalf, &[(G::Pace, 0.05), (G::Breath, 0.25)])],
            &[me(When::OwnHalf, &[(G::Pace, 0.05), (G::Breath, 0.25)])],
        ],
    },
    Synergy {
        name: "Nothing to Lose",
        detail: "One goal down or more: +1.5 Shot for one, +1.5 Speed for the other.",
        cards: ["Underdog", "Snowball"],
        rules: [
            &[me(When::Behind, &[up(S::Shot, 1.5)])],
            &[me(When::Behind, &[up(S::Speed, 1.5)])],
        ],
    },
];

/// Whether a card is this one, or grew out of it.
fn is_from(card: &Upgrade, root: &str) -> bool {
    card.title == root
        || card
            .from
            .iter()
            .filter_map(|t| by_title(t))
            .any(|parent| is_from(parent, root))
}

fn has(p: &Player, root: &str) -> bool {
    in_play(p).into_iter().any(|n| is_from(&p.cards[n], root))
}

/// Every pair that works for one side at the moment.
pub(crate) fn links(players: &[Player], side: Side) -> Vec<Link> {
    let team: Vec<usize> = (0..players.len())
        .filter(|i| players[*i].side == side)
        .collect();
    let mut found = Vec::new();
    for synergy in &SYNERGIES {
        let [a, b] = synergy.cards;
        let pairs = team.iter().flat_map(|i| team.iter().map(move |j| (*i, *j)));
        let pair = pairs
            .filter(|(i, j)| i != j)
            .find(|(i, j)| has(&players[*i], a) && has(&players[*j], b));
        if let Some((i, j)) = pair {
            found.push(Link {
                synergy,
                players: [i, j],
            });
        }
    }
    found
}

/// Hands out what the pairs of both sides are worth. Called whenever play starts, so it
/// always fits the cards in play.
pub(crate) fn join(players: &mut [Player]) {
    let mut all = links(players, Side::Home);
    all.extend(links(players, Side::Away));
    for p in players.iter_mut() {
        p.ledger.shared.clear();
    }
    for link in all {
        for (i, rules) in link.players.into_iter().zip(link.synergy.rules) {
            players[i].ledger.shared.push((rules, 1.0));
        }
    }
}

/// The pairs that somebody would start by taking a card.
pub(crate) fn started_by(players: &[Player], i: usize, card: &Upgrade) -> Vec<Link> {
    let side = players[i].side;
    let before: Vec<&str> = links(players, side)
        .iter()
        .map(|l| l.synergy.name)
        .collect();
    let mut after = players.to_vec();
    upgrades::take(&mut after[i], *card);
    let mut new = links(&after, side);
    new.retain(|l| !before.contains(&l.synergy.name));
    new
}

/// The other halves of the pairs a card is part of.
pub(crate) fn wanted_by(card: &Upgrade) -> Vec<(&'static str, &'static Synergy)> {
    let mut found: Vec<(&'static str, &'static Synergy)> = Vec::new();
    for synergy in &SYNERGIES {
        let [a, b] = synergy.cards;
        if is_from(card, a) {
            found.push((b, synergy));
        } else if is_from(card, b) {
            found.push((a, synergy));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrades::{grant, take};

    #[test]
    fn a_pair_needs_two_players_and_both_get_something() {
        let mut game = Game::new();
        for p in &mut game.players[..5] {
            p.person.traits.clear();
        }
        grant(&mut game.players[0], "Give and Go");
        grant(&mut game.players[0], "First Time");
        assert!(links(&game.players, Side::Home).is_empty());
        // Whatever comes later on the path counts too, even with a step left out.
        let knuckleball = by_title("Knuckleball").unwrap();
        let new = started_by(&game.players, 1, knuckleball);
        assert_eq!((new.len(), new[0].synergy.name), (1, "Telepathy"));
        take(&mut game.players[1], *knuckleball);
        assert_eq!(links(&game.players, Side::Home)[0].players, [0, 1]);
        join(&mut game.players);
        assert_eq!(game.players[0].ledger.shared.len(), 1);
        assert_eq!(game.players[1].ledger.shared.len(), 1);
        let shot = game.players[1].stats.shot;
        rules::happened(&mut game, 1, E::Received);
        rules::update(&mut game, 0.01);
        assert!(game.players[1].stats.shot >= shot + 1.4);
        // One of them rests the card, and it is over.
        let tip = upgrades::tips(&game.players[1])[0];
        upgrades::toggle(&mut game.players[1], tip);
        join(&mut game.players);
        assert!(game.players[0].ledger.shared.is_empty());
    }

    #[test]
    fn every_pair_can_come_up() {
        for s in &SYNERGIES {
            for title in s.cards {
                let card = by_title(title).unwrap_or_else(|| panic!("{title}?"));
                assert!(!wanted_by(card).is_empty());
            }
            let mut game = Game::new();
            for (i, title) in s.cards.into_iter().enumerate() {
                let i = if by_title(title).unwrap().keeper {
                    4
                } else {
                    i
                };
                grant(&mut game.players[i], title);
            }
            let found = links(&game.players, Side::Home);
            assert!(found.iter().any(|l| l.synergy.name == s.name), "{}", s.name);
            assert!(s.detail.len() < 100 && s.detail.ends_with('.'));
        }
    }
}
