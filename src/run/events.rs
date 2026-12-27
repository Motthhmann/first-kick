//! What can happen on the road between two matches. Every event is about one of your
//! players and offers two ways out of it. How well some of them go depends on what that
//! player is good at.
use crate::season::Season;
use crate::*;
use UpgradeStat as S;
use macroquad::rand::RandGenerator;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Effect {
    Coins(i32),
    /// For good, for whoever the event is about.
    Stat(UpgradeStat, i8),
    Trait(&'static str),
    /// A card of this quality that they can use.
    Card(u8),
    /// Lost matches that can be played again.
    Replay,
    /// Makes the next opponents better, or worse if it is below zero.
    Next(f32),
}
use Effect::{Card, Coins, Next, Replay, Stat, Trait};

pub(crate) struct Outcome {
    pub(crate) text: &'static str,
    pub(crate) effects: &'static [Effect],
}

pub(crate) struct Choice {
    pub(crate) label: &'static str,
    pub(crate) price: u32,
    /// Chance in a hundred that it goes well, with 5 of whatever helps.
    pub(crate) odds: u32,
    pub(crate) helps: Option<UpgradeStat>,
    pub(crate) good: Outcome,
    pub(crate) bad: Outcome,
}

pub(crate) struct Event {
    pub(crate) title: &'static str,
    pub(crate) text: &'static str,
    /// The first league it can happen in.
    pub(crate) from: usize,
    pub(crate) choices: [Choice; 2],
}

const fn to(text: &'static str, effects: &'static [Effect]) -> Outcome {
    Outcome { text, effects }
}

const NOTHING: Outcome = to("", &[]);

/// A choice that can go wrong.
const fn risk(label: &'static str, odds: u32, good: Outcome, bad: Outcome) -> Choice {
    Choice {
        label,
        price: 0,
        odds,
        helps: None,
        good,
        bad,
    }
}

/// One that somebody has to be good at.
const fn test(
    label: &'static str,
    helps: UpgradeStat,
    odds: u32,
    good: Outcome,
    bad: Outcome,
) -> Choice {
    Choice {
        helps: Some(helps),
        ..risk(label, odds, good, bad)
    }
}

/// One where everybody knows what happens.
const fn sure(label: &'static str, good: Outcome) -> Choice {
    risk(label, 100, good, NOTHING)
}

const fn costs(price: u32, choice: Choice) -> Choice {
    Choice { price, ..choice }
}

/// {who} stands for the player it is about.
pub(crate) const EVENTS: &[Event] = &[
    Event {
        title: "Dog on the pitch",
        text: "A dog has run onto the training pitch and taken the ball. It is better than {who}.",
        from: 0,
        choices: [
            test(
                "Chase it",
                S::Speed,
                50,
                to(
                    "Four laps later {who} has the ball back, and new legs.",
                    &[Stat(S::Speed, 1)],
                ),
                to("The dog wins. It was always going to.", &[Next(0.04)]),
            ),
            costs(
                4,
                risk(
                    "Offer it a contract",
                    75,
                    to(
                        "The dog shows {who} how it is done.",
                        &[Stat(S::Dribble, 1)],
                    ),
                    to("It ate the contract.", &[]),
                ),
            ),
        ],
    },
    Event {
        title: "Burger van",
        text: "Everybody is hungry. The next match is soon, and so is the burger van.",
        from: 0,
        choices: [
            costs(
                6,
                sure(
                    "A round for everybody",
                    to("Nobody has ever run this happily.", &[Next(-0.09)]),
                ),
            ),
            risk(
                "Make {who} eat a salad",
                60,
                to("It works, annoyingly.", &[Stat(S::Stamina, 1)]),
                to(
                    "{who} is not talking to you, and plays like it.",
                    &[Next(0.04)],
                ),
            ),
        ],
    },
    Event {
        title: "Old man on the touchline",
        text: "He played for the county once. He can tell you about it for two hours.",
        from: 0,
        choices: [
            risk(
                "Listen to all of it",
                70,
                to(
                    "Somewhere in the second hour there was a good tip in it.",
                    &[Stat(S::Iq, 1)],
                ),
                to("It was the same story four times.", &[]),
            ),
            risk(
                "Ask him to show {who}",
                50,
                to("He still has it.", &[Card(2)]),
                to("He no longer has it. You pay for the taxi.", &[Coins(-3)]),
            ),
        ],
    },
    Event {
        title: "Ticket tout",
        text: "Somebody outside the ground is selling tickets for your own match. To you.",
        from: 0,
        choices: [
            costs(
                8,
                risk(
                    "Buy the lot",
                    60,
                    to("You sell them on for twice as much.", &[Coins(20)]),
                    to("They are for last year.", &[]),
                ),
            ),
            sure("Report him", to("There is a small reward.", &[Coins(4)])),
        ],
    },
    Event {
        title: "The bus breaks down",
        text: "It has stopped halfway up a hill. {who} says they know about engines.",
        from: 0,
        choices: [
            test(
                "Have {who} push",
                S::Physique,
                50,
                to(
                    "{who} pushes it up the hill alone.",
                    &[Stat(S::Physique, 1)],
                ),
                to("The bus pushes {who} down the hill.", &[Next(0.05)]),
            ),
            risk(
                "Walk the rest",
                60,
                to("Nine miles. {who} hardly noticed.", &[Stat(S::Stamina, 1)]),
                to("Nine miles. Blisters.", &[Next(0.05)]),
            ),
        ],
    },
    Event {
        title: "The sponsor",
        text: "A hot dog stand wants to sponsor you. There is a costume, and it would fit {who}.",
        from: 0,
        choices: [
            sure(
                "Put {who} in the costume",
                to(
                    "It pays well. It does not breathe well.",
                    &[Coins(14), Next(0.05)],
                ),
            ),
            risk(
                "Keep your dignity",
                55,
                to(
                    "Word gets round, and the crowd likes you for it.",
                    &[Next(-0.07)],
                ),
                to("Nobody noticed.", &[]),
            ),
        ],
    },
    Event {
        title: "Boots from 1974",
        text: "In a box under the stand: leather, steel and a little moss. They are {who}'s size.",
        from: 0,
        choices: [
            risk(
                "Lace them up",
                55,
                to(
                    "They weigh as much as a goat, and hit like one.",
                    &[Stat(S::Shot, 1)],
                ),
                to(
                    "{who} can take them off again in a week or two.",
                    &[Stat(S::Speed, -1)],
                ),
            ),
            sure(
                "Sell them to a museum",
                to("The museum is delighted.", &[Coins(8)]),
            ),
        ],
    },
    Event {
        title: "Own goal",
        text: "{who} has dreamt of an own goal, three nights running.",
        from: 0,
        choices: [
            test(
                "Talk about it",
                S::Composure,
                55,
                to(
                    "On the fourth night they save it on the line.",
                    &[Stat(S::Composure, 1)],
                ),
                to("Now everybody dreams of it.", &[Next(0.06)]),
            ),
            risk(
                "Say it was a lovely goal",
                45,
                to(
                    "{who} laughs, and is never nervous again.",
                    &[Trait("Ice Cold")],
                ),
                to("That did not help.", &[Trait("Stage Fright")]),
            ),
        ],
    },
    Event {
        title: "A scout in a tree",
        text: "Somebody with binoculars has been watching {who} all morning.",
        from: 0,
        choices: [
            test(
                "Have {who} show off",
                S::Dribble,
                50,
                to("He pays you to keep it up.", &[Coins(12)]),
                to("{who} falls over the ball. The tree is laughing.", &[]),
            ),
            risk(
                "Shake the tree",
                65,
                to(
                    "Out falls a notebook with everything about your next opponents.",
                    &[Next(-0.09)],
                ),
                to("It was somebody watching birds.", &[Coins(-2)]),
            ),
        ],
    },
    Event {
        title: "Fortune teller",
        text: "She sees a ball. She sees a net. She sees that you have coins.",
        from: 0,
        choices: [
            costs(
                9,
                risk(
                    "Cross her palm",
                    65,
                    to(
                        "She has seen you lose, and seen you play it again.",
                        &[Replay],
                    ),
                    to("She has seen rain.", &[Next(0.03)]),
                ),
            ),
            sure(
                "Tell her fortune instead",
                to("She likes it. She pays.", &[Coins(3)]),
            ),
        ],
    },
    Event {
        title: "Ninety degrees",
        text: "Somebody washed the shirts far too hot. {who} can still breathe, but only in.",
        from: 0,
        choices: [
            risk(
                "Play in them",
                55,
                to("No air resistance at all.", &[Stat(S::Speed, 1)]),
                to(
                    "A sleeve goes, then a shoulder, then everything else.",
                    &[Next(0.06)],
                ),
            ),
            costs(
                7,
                sure(
                    "Buy new ones",
                    to("You look like a proper team.", &[Next(-0.08)]),
                ),
            ),
        ],
    },
    Event {
        title: "School visit",
        text: "Thirty children, one ball and {who}.",
        from: 0,
        choices: [
            test(
                "Play to win",
                S::Pass,
                55,
                to("Eleven two. {who} saw every run.", &[Stat(S::Pass, 1)]),
                to(
                    "They lose eleven two. It is in the local paper.",
                    &[Next(0.05)],
                ),
            ),
            sure(
                "Let them win",
                to("The headteacher has a small budget for this.", &[Coins(6)]),
            ),
        ],
    },
    Event {
        title: "Moths",
        text: "Something has been eating the pennants in the cabinet.",
        from: 0,
        choices: [
            risk(
                "Let them stay",
                65,
                to(
                    "One sits on {who}'s shoulder and points things out.",
                    &[Stat(S::Vision, 1)],
                ),
                to("They have found the petty cash.", &[Coins(-6)]),
            ),
            sure(
                "Open a window",
                to("Good luck leaves with them, slowly.", &[Next(-0.03)]),
            ),
        ],
    },
    Event {
        title: "A bet",
        text: "The other manager bets that {who} cannot keep the ball up fifty times.",
        from: 0,
        choices: [
            test(
                "Take the bet",
                S::Dribble,
                45,
                to("Fifty-one. He pays in small change.", &[Coins(16)]),
                to("Forty-nine.", &[Coins(-8)]),
            ),
            sure(
                "Say you would rather not",
                to("Wise. Dull, but wise.", &[Coins(1)]),
            ),
        ],
    },
    Event {
        title: "The groundskeeper",
        text: "Nobody touches his grass. He looks at your boots, and then at you.",
        from: 0,
        choices: [
            risk(
                "Send {who} to help him mow",
                60,
                to("Two acres by lunch.", &[Stat(S::Physique, 1)]),
                to(
                    "There is a stripe going the wrong way. He knows who it was.",
                    &[Next(0.05)],
                ),
            ),
            sure(
                "Compliment the grass",
                to("He tells you which corner to avoid.", &[Next(-0.05)]),
            ),
        ],
    },
    Event {
        title: "Thunder",
        text: "Everybody runs inside. {who} stays out there with the ball.",
        from: 1,
        choices: [
            risk(
                "Leave them to it",
                50,
                to(
                    "There is a flash. {who} comes in smoking, and different.",
                    &[Card(3)],
                ),
                to(
                    "There is a flash. {who} would rather not talk about it.",
                    &[Trait("Stage Fright")],
                ),
            ),
            sure("Drag them inside", to("There is tea.", &[Next(-0.04)])),
        ],
    },
    Event {
        title: "The other manager's car",
        text: "It is parked across your bus. The keys are in it, and {who} is looking at you.",
        from: 1,
        choices: [
            test(
                "Move it",
                S::Iq,
                50,
                to("They arrive an hour late and very cross.", &[Next(-0.13)]),
                to(
                    "There was a dog in the car. It has told everybody.",
                    &[Coins(-7)],
                ),
            ),
            sure("Leave a note", to("It is a very good note.", &[Coins(3)])),
        ],
    },
    Event {
        title: "A door in the pitch",
        text: "It was not there yesterday. {who} says it is warm.",
        from: 2,
        choices: [
            risk(
                "Send {who} through",
                50,
                to(
                    "{who} is back within a minute, and has a beard.",
                    &[Card(3), Stat(S::Iq, 1)],
                ),
                to("{who} comes out three towns away.", &[Next(0.08)]),
            ),
            sure(
                "Lock it",
                to("Somebody had left change in the lock.", &[Coins(7)]),
            ),
        ],
    },
    Event {
        title: "Night training",
        text: "The floodlights have failed. There is a moon, and there are a lot of eyes.",
        from: 2,
        choices: [
            test(
                "Train anyway",
                S::Vision,
                50,
                to(
                    "{who} learns to hear the ball.",
                    &[Stat(S::Vision, 1), Stat(S::Tackle, 1)],
                ),
                to("Whatever it was, it has the ball now.", &[Coins(-5)]),
            ),
            sure(
                "Sing until it goes away",
                to("It joins in.", &[Next(-0.06)]),
            ),
        ],
    },
];

/// Chance in a hundred that it goes well for this player.
pub(crate) fn odds(choice: &Choice, p: &Player) -> u32 {
    let Some(stat) = choice.helps else {
        return choice.odds;
    };
    let mut stats = p.stats;
    let better = (*stats.get_mut(stat) - 5.0) * 6.0;
    (choice.odds as f32 + better).clamp(10.0, 95.0).round() as u32
}

/// Different ones for a whole season.
pub(crate) fn draw(stream: &RandGenerator, league: usize, count: usize) -> Vec<usize> {
    let mut all: Vec<usize> = (0..EVENTS.len())
        .filter(|n| EVENTS[*n].from <= league)
        .collect();
    (0..count.min(all.len()))
        .map(|_| all.swap_remove(stream.gen_range(0, all.len())))
        .collect()
}

/// Whoever this step of the season is about, if it turns out to be about somebody.
pub(crate) fn who(season: &Season) -> usize {
    season.seed.stream("who", season.at).gen_range(0, 4)
}

pub(crate) fn told(text: &str, name: &str) -> String {
    text.replace("{who}", name)
}

/// Does all of it. Returns the coins that come or go, and what changed, in words.
pub(crate) fn apply(game: &mut Game, who: usize, effects: &[Effect]) -> (i32, Vec<String>) {
    let mut coins = 0;
    let mut told = Vec::new();
    let name = game.players[who].name;
    for effect in effects {
        match *effect {
            Coins(by) => {
                coins += by;
                let what = if by < 0 { "lost" } else { "earned" };
                told.push(format!("{} coins {what}", by.abs()));
            }
            Stat(stat, by) => {
                if game.players[who].person.raise(stat, by) {
                    told.push(format!("{name}: {by:+} {} for good", stat.name()));
                } else {
                    told.push(format!("{name} is as good at {} as it gets", stat.name()));
                }
            }
            Trait(title) => {
                let person = &mut game.players[who].person;
                let new = traits::by_name(title).filter(|t| !person.traits.contains(t));
                person.traits.extend(new);
                told.push(match new {
                    Some(_) => format!("{name} is now: {title}"),
                    None => format!("{name} was like that already"),
                });
            }
            Card(quality) => {
                let luck = game.seed.stream("found", game.picks);
                game.picks += 1;
                let p = &game.players[who];
                if let Some(card) = upgrades::found(&luck, p, quality, &game.locked) {
                    upgrades::take(&mut game.players[who], card);
                    told.push(format!("{name} has {}", card.title));
                }
            }
            Replay => {
                if let Some(season) = &mut game.season {
                    season.replays += 1;
                }
                told.push("One more replay this season".to_owned());
            }
            Next(by) => {
                if let Some(season) = &mut game.season {
                    season.tilt += by;
                }
                let how = if by < 0.0 { "easier" } else { "harder" };
                told.push(format!("The next match will be {how}"));
            }
        }
    }
    upgrades::rebuild(&mut game.players[who]);
    (coins, told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_is_worth_stopping_for_and_can_be_told() {
        for (n, e) in EVENTS.iter().enumerate() {
            assert!(EVENTS[..n].iter().all(|o| o.title != e.title));
            for c in &e.choices {
                assert!(!c.good.text.is_empty(), "{}", e.title);
                assert_eq!(c.odds == 100, c.bad.text.is_empty(), "{}", e.title);
                assert!(!c.good.effects.is_empty(), "{}", e.title);
                for effect in c.good.effects.iter().chain(c.bad.effects) {
                    if let Trait(name) = effect {
                        assert!(traits::by_name(name).is_some(), "{name}?");
                    }
                }
            }
            // One of the two never costs anything, so nobody gets stuck.
            assert!(e.choices.iter().any(|c| c.price == 0), "{}", e.title);
        }
        for league in 0..worlds::LEAGUES.len() {
            let stream = seed::Seed::typed("ROAD").unwrap().stream("events", league);
            let mut drawn = draw(&stream, league, 6);
            drawn.sort();
            drawn.dedup();
            assert_eq!(drawn.len(), 6);
        }
    }

    #[test]
    fn being_good_at_something_helps_and_effects_reach_the_right_one() {
        let mut game = Game::new();
        let chase = &EVENTS[0].choices[0];
        game.players[1].stats.speed = 9.0;
        game.players[2].stats.speed = 2.0;
        assert!(odds(chase, &game.players[1]) > odds(chase, &game.players[2]) + 30);
        let before = game.players[0].stats.speed;
        apply(&mut game, 0, &[Stat(S::Speed, 1)]);
        assert_eq!(game.players[0].stats.speed, before + 1.0);
        // The card may change stats as well, so it comes after that.
        let (coins, told) = apply(&mut game, 0, &[Coins(-3), Card(2), Trait("Ice Cold")]);
        assert_eq!(coins, -3);
        assert_eq!(told.len(), 3, "{told:?}");
        assert!(game.players[0].cards.iter().any(|c| c.quality == 2));
        assert_eq!(game.players[0].person.traits.len(), 1);
    }
}
