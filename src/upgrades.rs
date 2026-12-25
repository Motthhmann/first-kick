//! Upgrade cards. Quality 1 is a stat boost, 2 a trade or a small ability, 3 an
//! ability that changes play, and 4 an evolved quality 3. Quality 5 is reserved
//! for secret upgrades and is never offered yet.
use super::*;
use macroquad::rand::gen_range;

#[derive(Clone, Copy)]
pub(super) struct Upgrade {
    pub(super) title: &'static str,
    pub(super) detail: &'static str,
    pub(super) drawback: &'static str,
    pub(super) quality: u8,
    keeper: bool,
    /// Picks the card's colour and letter.
    pub(super) stat: UpgradeStat,
    pub(super) ability: Option<Ability>,
    apply: fn(&mut Player),
}

fn add(stat: &mut f32, amount: f32) {
    *stat = (*stat + amount).clamp(1.0, 10.0);
}

const fn stats(
    title: &'static str,
    detail: &'static str,
    keeper: bool,
    stat: UpgradeStat,
    apply: fn(&mut Player),
) -> Upgrade {
    Upgrade {
        title,
        detail,
        drawback: "",
        quality: 1,
        keeper,
        stat,
        ability: None,
        apply,
    }
}

const fn ability(
    quality: u8,
    title: &'static str,
    detail: &'static str,
    drawback: &'static str,
    keeper: bool,
    stat: UpgradeStat,
    ability: Ability,
) -> Upgrade {
    Upgrade {
        title,
        detail,
        drawback,
        quality,
        keeper,
        stat,
        ability: Some(ability),
        apply: |_| {},
    }
}

use Ability as A;
use UpgradeStat as S;

const CARDS: &[Upgrade] = &[
    // ---- Quality 1, outfield
    stats(
        "Driven Finish",
        "+1 Shot. Harder shots that home in on goal more.",
        false,
        S::Shot,
        |p| {
            add(&mut p.stats.shot, 1.0);
            p.shot_power += 0.20;
        },
    ),
    stats(
        "Bending Finish",
        "+1 Shot. Unlocks curled shots: drag sideways while you aim.",
        false,
        S::Shot,
        |p| {
            add(&mut p.stats.shot, 1.0);
            p.shot_curve += 20.0;
        },
    ),
    stats(
        "Velvet Touch",
        "+1 Dribble. Pressure builds slower.",
        false,
        S::Dribble,
        |p| {
            add(&mut p.stats.dribble, 1.0);
            p.control += 4.0;
        },
    ),
    stats(
        "Crisp Passing",
        "+1 Pass. Harder passes that home in on teammates more.",
        false,
        S::Pass,
        |p| {
            add(&mut p.stats.pass, 1.0);
            p.pass_speed += 0.20;
        },
    ),
    stats(
        "Slide Tackle",
        "+1 Tackle. Presses from further away.",
        false,
        S::Tackle,
        |p| {
            add(&mut p.stats.tackle, 1.0);
            p.tackle_reach += 9.0;
        },
    ),
    stats(
        "Power Base",
        "+1 Physique. Bigger pressure bar.",
        false,
        S::Physique,
        |p| {
            add(&mut p.stats.physique, 1.0);
            p.retention += 0.12;
        },
    ),
    stats("Quickstep", "+1.5 Speed.", false, S::Speed, |p| {
        add(&mut p.stats.speed, 1.5);
    }),
    stats(
        "Deep Tank",
        "+1 Stamina. Sprint bar refills faster.",
        false,
        S::Stamina,
        |p| {
            add(&mut p.stats.stamina, 1.0);
            p.recovery += 0.25;
        },
    ),
    stats(
        "Bending Passes",
        "+1 Vision. Unlocks passes that bend around opponents.",
        false,
        S::Vision,
        |p| {
            add(&mut p.stats.vision, 1.0);
            p.pass_curve += 18.0;
        },
    ),
    stats(
        "Ice in Veins",
        "+2 Composure. Cleaner, harder shots.",
        false,
        S::Composure,
        |p| {
            add(&mut p.stats.composure, 2.0);
        },
    ),
    // ---- Quality 1, keeper
    stats(
        "Full-stretch Dive",
        "+1.5 Dive. Dives cover more goal.",
        true,
        S::Dive,
        |p| {
            add(&mut p.stats.dive, 1.5);
        },
    ),
    stats(
        "Safe Hands",
        "+1.5 Hands. Holds more shots.",
        true,
        S::Hands,
        |p| {
            add(&mut p.stats.hands, 1.5);
        },
    ),
    stats(
        "Tall Frame",
        "+2 Height. Longer reach.",
        true,
        S::Height,
        |p| {
            add(&mut p.stats.height, 2.0);
        },
    ),
    stats(
        "Agile Feet",
        "+1.5 Agility. Moves across goal faster.",
        true,
        S::Agility,
        |p| {
            add(&mut p.stats.agility, 1.5);
        },
    ),
    stats(
        "Lightning Reflexes",
        "+1.5 Reaction. Reads shots sooner.",
        true,
        S::Reaction,
        |p| {
            add(&mut p.stats.reaction, 1.5);
        },
    ),
    stats(
        "Quick Recovery",
        "+1 Stamina. Gets up from dives faster.",
        true,
        S::Stamina,
        |p| {
            add(&mut p.stats.stamina, 1.0);
            p.recovery += 0.25;
        },
    ),
    // ---- Quality 2
    Upgrade {
        quality: 2,
        drawback: "-3 Physique.",
        ..stats("Glass Cannon", "+4 Shot.", false, S::Shot, |p| {
            add(&mut p.stats.shot, 4.0);
            add(&mut p.stats.physique, -3.0);
        })
    },
    Upgrade {
        quality: 2,
        drawback: "-3 Stamina.",
        ..stats("Speed Demon", "+3 Speed.", false, S::Speed, |p| {
            add(&mut p.stats.speed, 3.0);
            add(&mut p.stats.stamina, -3.0);
        })
    },
    Upgrade {
        quality: 2,
        drawback: "-2 Speed.",
        ..stats(
            "Brick Wall",
            "+3 Tackle and +2 Physique.",
            false,
            S::Tackle,
            |p| {
                add(&mut p.stats.tackle, 3.0);
                add(&mut p.stats.physique, 2.0);
                add(&mut p.stats.speed, -2.0);
            },
        )
    },
    ability(
        2,
        "Give and Go",
        "After you pass, sprint faster for free for a moment.",
        "",
        false,
        S::Pass,
        A::GiveAndGo,
    ),
    ability(
        2,
        "Bank Shot",
        "Your kicks keep all their speed when they bounce off a wall.",
        "",
        false,
        S::Shot,
        A::BankShot,
    ),
    ability(
        2,
        "Nutmeg",
        "Bursting past a defender leaves them stunned.",
        "Bursting past nobody adds pressure.",
        false,
        S::Dribble,
        A::Nutmeg,
    ),
    ability(
        2,
        "Reckless",
        "Get up from a missed slide twice as fast.",
        "Your tackle zone is smaller.",
        false,
        S::Tackle,
        A::Reckless,
    ),
    ability(
        2,
        "First Time",
        "Shoot right after receiving the ball for 25% more power.",
        "",
        false,
        S::Composure,
        A::FirstTime,
    ),
    ability(
        2,
        "Big Punch",
        "Saves are punched far upfield.",
        "Never holds on to a real shot.",
        true,
        S::Hands,
        A::BigPunch,
    ),
    ability(
        2,
        "Quarterback",
        "Keeper passes are 40% faster and reach anyone.",
        "",
        true,
        S::Pass,
        A::Quarterback,
    ),
    // ---- Quality 3
    ability(
        3,
        "Knuckleball",
        "Full-power shots swing side to side but land where you aim. Keepers misread them and cannot hold them.",
        "Full-power shots cannot be curled.",
        false,
        S::Shot,
        A::Knuckleball,
    ),
    ability(
        3,
        "Phantom",
        "Bursting leaves a decoy that defenders chase.",
        "Bursts cost double stamina.",
        false,
        S::Dribble,
        A::Phantom,
    ),
    ability(
        3,
        "Bullet Time",
        "Time slows down while you charge a kick.",
        "Drains stamina while it lasts.",
        false,
        S::Composure,
        A::BulletTime,
    ),
    ability(
        3,
        "Maestro",
        "Passes bend around defenders by themselves.",
        "Shots are 25% weaker.",
        false,
        S::Vision,
        A::Maestro,
    ),
    ability(
        3,
        "Bulldozer",
        "Sprinting into opponents knocks them down.",
        "Your pressure bar is 30% shorter.",
        false,
        S::Physique,
        A::Bulldozer,
    ),
    ability(
        3,
        "Snowball",
        "Each duel you win adds 4% speed this match.",
        "Losing a duel resets it.",
        false,
        S::Speed,
        A::Snowball,
    ),
    Upgrade {
        apply: |p| {
            // Enough to be useful with the ball at their feet.
            p.stats.speed = p.stats.speed.max(6.0);
            p.stats.dribble = p.stats.dribble.max(5.0);
            p.stats.physique = p.stats.physique.max(5.0);
            p.stats.shot = p.stats.shot.max(5.0);
        },
        ..ability(
            3,
            "Rush Keeper",
            "Your keeper joins the attack as an extra player.",
            "Leaves the goal empty.",
            true,
            S::Agility,
            A::RushKeeper,
        )
    },
    // ---- Quality 4
    ability(
        4,
        "Chaos Ball",
        "Knuckleballs split in two. The keeper may dive for the fake.",
        "",
        false,
        S::Shot,
        A::ChaosBall,
    ),
    ability(
        4,
        "Hall of Mirrors",
        "Bursting leaves three decoys.",
        "",
        false,
        S::Dribble,
        A::HallOfMirrors,
    ),
    ability(
        4,
        "Frozen Moment",
        "You keep moving at full speed while time is slowed.",
        "",
        false,
        S::Composure,
        A::FrozenMoment,
    ),
    ability(
        4,
        "Puppeteer",
        "Whoever you pass to gets a burst of speed.",
        "",
        false,
        S::Vision,
        A::Puppeteer,
    ),
    ability(
        4,
        "Wrecking Ball",
        "Opponents you hit fly back and flatten others.",
        "",
        false,
        S::Physique,
        A::WreckingBall,
    ),
    ability(
        4,
        "Avalanche",
        "Losing a duel only costs half your Snowball speed.",
        "",
        false,
        S::Speed,
        A::Avalanche,
    ),
    ability(
        4,
        "Total Football",
        "Your rushing keeper also shoots, from long range.",
        "",
        true,
        S::Agility,
        A::TotalFootball,
    ),
];

#[cfg(test)]
pub(super) fn all_abilities(keeper: bool) -> Vec<Ability> {
    let mine = CARDS.iter().filter(|c| c.keeper == keeper);
    mine.filter_map(|c| c.ability).collect()
}

pub(super) fn title_of(ability: Ability) -> &'static str {
    CARDS
        .iter()
        .find(|c| c.ability == Some(ability))
        .map_or("", |c| c.title)
}

pub(super) fn upgrade_apply(p: &mut Player, upgrade: Upgrade) {
    (upgrade.apply)(p);
    p.abilities.extend(upgrade.ability);
    p.upgrade_marks.push(upgrade.stat);
}

fn roll_quality(win_pick: bool) -> u8 {
    let (one, two) = if win_pick { (25, 75) } else { (60, 90) };
    match gen_range(0, 100) {
        n if n < one => 1,
        n if n < two => 2,
        _ => 3,
    }
}

fn roll_cards(p: &Player, win_pick: bool) -> Vec<Upgrade> {
    // A finished feat always puts its evolution on the table.
    let mut cards: Vec<Upgrade> = p
        .ready_to_evolve()
        .and_then(|a| CARDS.iter().find(|c| c.ability == Some(a)))
        .copied()
        .into_iter()
        .collect();
    while cards.len() < 3 {
        let mut quality = roll_quality(win_pick);
        loop {
            let pool: Vec<&Upgrade> = CARDS
                .iter()
                .filter(|c| c.quality == quality && c.keeper == p.keeper)
                .filter(|c| c.ability.is_none_or(|a| !p.has(a)))
                .filter(|c| cards.iter().all(|taken| taken.title != c.title))
                .collect();
            if !pool.is_empty() {
                cards.push(*pool[gen_range(0, pool.len())]);
                break;
            }
            // Nothing new left at this quality: offer one lower. Quality 1 never runs out.
            quality -= 1;
        }
    }
    cards
}

pub(super) fn upgrade_target(game: &mut Game, target: usize) {
    game.pending_target = Some(target);
    game.cards = roll_cards(&game.players[target], game.win_pick);
    game.phase = Phase::ChooseUpgrade;
}

/// Set up the next match of the run against a stronger team with a new ability.
pub(super) fn next_match(game: &mut Game) {
    game.stage += 1;
    game.win_pick = false;
    game.skill[1] = ai::Skill::opponents(game.stage);
    game.score = [0, 0];
    game.time_left = 180.0;
    game.overtime = false;
    game.winner = None;
    game.stats = Default::default();
    for p in &mut game.players {
        p.snowball = 0.0;
        if p.side == Side::Away {
            strengthen(&mut p.stats, p.keeper);
        }
    }
    // Only abilities the computer gets full use of.
    let small = [
        A::GiveAndGo,
        A::BankShot,
        A::Nutmeg,
        A::Reckless,
        A::FirstTime,
    ];
    let big = [
        A::Knuckleball,
        A::Phantom,
        A::Maestro,
        A::Bulldozer,
        A::Snowball,
    ];
    let pool = if game.stage <= 3 { small } else { big };
    let learned = pool[gen_range(0, pool.len())];
    let free: Vec<usize> = (5..9).filter(|i| !game.players[*i].has(learned)).collect();
    let mut news = String::new();
    if !free.is_empty() {
        let p = &mut game.players[free[gen_range(0, free.len())]];
        p.abilities.push(learned);
        news = format!("  Their {} has {}.", p.name, title_of(learned));
    }
    game.phase = Phase::Playing;
    game.reset_kickoff(Side::Home);
    game.toast(&format!("Match {} of {RUN_LENGTH}.{news}", game.stage));
    game.message_time = 5.0;
}

fn strengthen(s: &mut Stats, keeper: bool) {
    let used: Vec<&mut f32> = if keeper {
        vec![
            &mut s.dive,
            &mut s.hands,
            &mut s.height,
            &mut s.agility,
            &mut s.reaction,
            &mut s.pass,
        ]
    } else {
        vec![
            &mut s.shot,
            &mut s.dribble,
            &mut s.pass,
            &mut s.tackle,
            &mut s.physique,
            &mut s.speed,
            &mut s.stamina,
            &mut s.vision,
            &mut s.iq,
            &mut s.composure,
        ]
    };
    for stat in used {
        add(stat, 0.35);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_never_repeat_cards_or_offer_what_is_owned_or_locked() {
        let mut game = Game::new();
        for target in [0, 4] {
            for round in 0..200 {
                game.win_pick = round % 2 == 0;
                upgrade_target(&mut game, target);
                let p = &game.players[target];
                assert_eq!(game.cards.len(), 3);
                for (i, card) in game.cards.iter().enumerate() {
                    assert!(card.quality <= 3 && card.keeper == p.keeper);
                    assert!(card.ability.is_none_or(|a| !p.has(a)));
                    assert!(game.cards[..i].iter().all(|c| c.title != card.title));
                }
                // Collect every ability on the way, so the pools run dry.
                let new = game.cards.iter().find(|c| c.ability.is_some()).copied();
                if let Some(card) = new {
                    upgrade_apply(&mut game.players[target], card);
                }
            }
        }
    }

    #[test]
    fn a_finished_feat_offers_the_evolution_until_it_is_taken() {
        let mut game = Game::new();
        game.players[0].abilities.push(A::Knuckleball);
        let offered = |game: &mut Game| {
            upgrade_target(game, 0);
            game.cards.iter().any(|c| c.ability == Some(A::ChaosBall))
        };
        abilities::add_feat(&mut game, 0, A::Knuckleball);
        assert!(!offered(&mut game));
        abilities::add_feat(&mut game, 0, A::Knuckleball);
        assert!(offered(&mut game));
        let card = *game.cards.iter().find(|c| c.quality == 4).unwrap();
        upgrade_apply(&mut game.players[0], card);
        assert!(!offered(&mut game));
    }

    #[test]
    fn every_quality_three_ability_has_an_evolution_card() {
        for card in CARDS.iter().filter(|c| c.quality == 3) {
            let next = abilities::evolution(card.ability.unwrap()).unwrap().into;
            let evolved = CARDS.iter().find(|c| c.ability == Some(next)).unwrap();
            assert!(evolved.quality == 4 && evolved.keeper == card.keeper);
        }
    }

    #[test]
    fn the_next_match_starts_clean_against_a_stronger_team() {
        let mut game = Game::new();
        let before = game.players[5].stats.shot;
        game.score = [3, 1];
        game.overtime = true;
        next_match(&mut game);
        assert!(game.stage == 2 && game.score == [0, 0] && !game.overtime);
        assert!(game.players[5].stats.shot > before);
        assert_eq!(
            game.players
                .iter()
                .map(|p| p.abilities.len())
                .sum::<usize>(),
            1
        );
    }
}
