//! Every upgrade card there is. A new card is one more entry, and `after` puts it on a path.
//! Most of the newer ones are nothing but rules: when this is so, that many points.
use crate::cosmetics::{Cosmetic, looks as l};
use crate::powers::{Power, Power as P};
use crate::rules::{Event as E, Gain as G, Rule, To, When, me, rule};
use crate::upgrades::Upgrade;
use crate::wardrobe as w;
use crate::*;
use Ability as A;
use PlayerRole as R;
use UpgradeStat as S;

/// The one card nobody gets by accident.
pub(crate) const DRAGON_SHOES: &str = "Dragon Shoes";

fn add(stat: &mut f32, amount: f32) {
    *stat = (*stat + amount).clamp(1.0, 10.0);
}

const fn blank(quality: u8, title: &'static str, detail: &'static str) -> Upgrade {
    Upgrade {
        title,
        detail,
        drawback: "",
        quality,
        keeper: false,
        stat: S::Iq,
        ability: None,
        look: l::RED_BOOTS,
        apply: |_| {},
        rules: &[],
        only: &[],
        from: &[],
        strict: false,
        power: None,
    }
}

const fn stats(
    title: &'static str,
    detail: &'static str,
    keeper: bool,
    stat: UpgradeStat,
    look: Cosmetic,
    apply: fn(&mut Player),
) -> Upgrade {
    Upgrade {
        keeper,
        stat,
        look,
        apply,
        ..blank(1, title, detail)
    }
}

#[allow(clippy::too_many_arguments)]
const fn ability(
    quality: u8,
    title: &'static str,
    detail: &'static str,
    drawback: &'static str,
    keeper: bool,
    stat: UpgradeStat,
    ability: Ability,
    look: Cosmetic,
) -> Upgrade {
    Upgrade {
        drawback,
        keeper,
        stat,
        ability: Some(ability),
        look,
        ..blank(quality, title, detail)
    }
}

/// A card that is all rules, for somebody on the pitch.
const fn knack(
    quality: u8,
    title: &'static str,
    detail: &'static str,
    stat: UpgradeStat,
    look: Cosmetic,
    rules: &'static [Rule],
) -> Upgrade {
    Upgrade {
        stat,
        look,
        rules,
        ..blank(quality, title, detail)
    }
}

/// The same for a keeper.
const fn glove(
    quality: u8,
    title: &'static str,
    detail: &'static str,
    stat: UpgradeStat,
    look: Cosmetic,
    rules: &'static [Rule],
) -> Upgrade {
    Upgrade {
        keeper: true,
        ..knack(quality, title, detail, stat, look, rules)
    }
}

/// A card with an active ability.
const fn key(
    quality: u8,
    title: &'static str,
    detail: &'static str,
    stat: UpgradeStat,
    power: Power,
    look: Cosmetic,
    rules: &'static [Rule],
) -> Upgrade {
    Upgrade {
        power: Some(power),
        ..knack(quality, title, detail, stat, look, rules)
    }
}

const fn up(stat: UpgradeStat, by: f32) -> (G, f32) {
    (G::Stat(stat), by)
}

pub(crate) const CARDS: &[Upgrade] = &[
    // ---- Quality 1, outfield
    stats(
        "Driven Finish",
        "+1 Shot. Much harder shots that home in on goal more.",
        false,
        S::Shot,
        l::RED_BOOTS,
        |p| {
            add(&mut p.stats.shot, 1.0);
            p.shot_power += 0.35;
        },
    ),
    stats(
        "Thunder Thighs",
        "+1 Physique. By far the hardest shots of any quality 1 card.",
        false,
        S::Physique,
        l::THUNDER_THIGHS,
        |p| {
            add(&mut p.stats.physique, 1.0);
            p.shot_power += 0.60;
        },
    ),
    stats(
        "Laser Sight",
        "+0.5 Composure. Shots stray a third less.",
        false,
        S::Composure,
        l::LASER_SIGHT,
        |p| {
            add(&mut p.stats.composure, 0.5);
            p.steady *= 0.67;
        },
    ),
    stats(
        "Bending Finish",
        "+1 Shot. Unlocks curled shots, which stray less: drag sideways while you aim.",
        false,
        S::Shot,
        l::CURLED_BOOTS,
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
        l::SLIPPERS,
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
        l::SHIRT_AND_TIE,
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
        l::MUDDY_KNEES,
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
        l::LIFTING_BELT,
        |p| {
            add(&mut p.stats.physique, 1.0);
            p.retention += 0.12;
        },
    ),
    stats(
        "Quickstep",
        "+1.5 Speed.",
        false,
        S::Speed,
        l::RUNNING_SHOES,
        |p| {
            add(&mut p.stats.speed, 1.5);
        },
    ),
    stats(
        "Deep Tank",
        "+1 Stamina. Sprint bar refills faster.",
        false,
        S::Stamina,
        l::WATER_TANK,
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
        l::MONOCLE,
        |p| {
            add(&mut p.stats.vision, 1.0);
            p.pass_curve += 18.0;
        },
    ),
    stats(
        "Ice in Veins",
        "+2 Composure. A defender in your face hardly spoils your aim.",
        false,
        S::Composure,
        l::SHADES,
        |p| {
            add(&mut p.stats.composure, 2.0);
        },
    ),
    stats(
        "Street Smarts",
        "+1 Dribble and +1 IQ.",
        false,
        S::Dribble,
        l::BACKWARDS_CAP,
        |p| {
            add(&mut p.stats.dribble, 1.0);
            add(&mut p.stats.iq, 1.0);
        },
    ),
    stats(
        "Shin Pads",
        "+1 Tackle and +0.5 Physique.",
        false,
        S::Tackle,
        l::SHIN_PADS,
        |p| {
            add(&mut p.stats.tackle, 1.0);
            add(&mut p.stats.physique, 0.5);
        },
    ),
    stats(
        "Second Wind",
        "+1.5 Stamina.",
        false,
        S::Stamina,
        l::SWEATBAND,
        |p| add(&mut p.stats.stamina, 1.5),
    ),
    stats(
        "Study Hall",
        "+1 Vision and +1 IQ. Picks out better passes.",
        false,
        S::Vision,
        l::GLASSES,
        |p| {
            add(&mut p.stats.vision, 1.0);
            add(&mut p.stats.iq, 1.0);
        },
    ),
    stats(
        "Team Player",
        "+1 Pass and +1 Composure.",
        false,
        S::Pass,
        l::FOAM_FINGER,
        |p| {
            add(&mut p.stats.pass, 1.0);
            add(&mut p.stats.composure, 1.0);
        },
    ),
    stats(
        "Lucky Socks",
        "+0.5 Shot, Dribble, Pass and Speed.",
        false,
        S::Speed,
        l::ODD_SOCKS,
        |p| {
            for stat in [S::Shot, S::Dribble, S::Pass, S::Speed] {
                add(p.stats.get_mut(stat), 0.5);
            }
        },
    ),
    // ---- Quality 1, keeper
    stats(
        "Full-stretch Dive",
        "+1.5 Dive. Dives cover more goal.",
        true,
        S::Dive,
        l::GOGGLES,
        |p| {
            add(&mut p.stats.dive, 1.5);
        },
    ),
    stats(
        "Safe Hands",
        "+1.5 Hands. Holds more shots.",
        true,
        S::Hands,
        l::GLOVES,
        |p| {
            add(&mut p.stats.hands, 1.5);
        },
    ),
    stats(
        "Tall Frame",
        "+2 Height. Longer reach.",
        true,
        S::Height,
        l::TOP_HAT,
        |p| {
            add(&mut p.stats.height, 2.0);
        },
    ),
    stats(
        "Agile Feet",
        "+1.5 Agility. Moves across goal faster.",
        true,
        S::Agility,
        l::BALLET_SHOES,
        |p| {
            add(&mut p.stats.agility, 1.5);
        },
    ),
    stats(
        "Lightning Reflexes",
        "+1.5 Reaction. Reads shots sooner.",
        true,
        S::Reaction,
        l::LIGHTNING_ROD,
        |p| {
            add(&mut p.stats.reaction, 1.5);
        },
    ),
    stats(
        "Quick Recovery",
        "+1 Stamina. Gets up from dives faster.",
        true,
        S::Stamina,
        l::PLASTER,
        |p| {
            add(&mut p.stats.stamina, 1.0);
            p.recovery += 0.25;
        },
    ),
    stats(
        "Sticky Gum",
        "+1 Hands and +0.5 Reaction.",
        true,
        S::Hands,
        l::BUBBLE_GUM,
        |p| {
            add(&mut p.stats.hands, 1.0);
            add(&mut p.stats.reaction, 0.5);
        },
    ),
    stats(
        "Long Throw",
        "+2 Pass. Starts attacks from the goal line.",
        true,
        S::Pass,
        l::BASEBALL_GLOVE,
        |p| add(&mut p.stats.pass, 2.0),
    ),
    stats(
        "Oven Mitts",
        "+1 Hands and +1 Stamina. Nothing is too hot to hold.",
        true,
        S::Hands,
        l::OVEN_MITTS,
        |p| {
            add(&mut p.stats.hands, 1.0);
            add(&mut p.stats.stamina, 1.0);
        },
    ),
    stats(
        "Grasshopper",
        "+1 Dive and +1 Agility.",
        true,
        S::Dive,
        l::GRASSHOPPER,
        |p| {
            add(&mut p.stats.dive, 1.0);
            add(&mut p.stats.agility, 1.0);
        },
    ),
    stats(
        "Periscope",
        "+1 Reaction and +1 Vision.",
        true,
        S::Vision,
        l::PERISCOPE,
        |p| {
            add(&mut p.stats.reaction, 1.0);
            add(&mut p.stats.vision, 1.0);
        },
    ),
    stats(
        "Traffic Cone",
        "+1 Height and +1 IQ. Everybody goes around you.",
        true,
        S::Height,
        l::TRAFFIC_CONE,
        |p| {
            add(&mut p.stats.height, 1.0);
            add(&mut p.stats.iq, 1.0);
        },
    ),
    // ---- Quality 2
    Upgrade {
        quality: 2,
        drawback: "-3 Physique.",
        ..stats(
            "Glass Cannon",
            "+4 Shot, and more power on top.",
            false,
            S::Shot,
            l::GLASS_CANNONS,
            |p| {
                add(&mut p.stats.shot, 4.0);
                p.shot_power += 0.40;
                add(&mut p.stats.physique, -3.0);
            },
        )
    }
    .after(&["Thunder Thighs"]),
    Upgrade {
        quality: 2,
        drawback: "-3 Stamina.",
        ..stats(
            "Speed Demon",
            "+3 Speed.",
            false,
            S::Speed,
            l::DEVIL_HORNS,
            |p| {
                add(&mut p.stats.speed, 3.0);
                add(&mut p.stats.stamina, -3.0);
            },
        )
    }
    .after(&["Quickstep"]),
    Upgrade {
        quality: 2,
        drawback: "-2 Speed.",
        ..stats(
            "Brick Wall",
            "+3 Tackle and +2 Physique.",
            false,
            S::Tackle,
            l::BRICKS,
            |p| {
                add(&mut p.stats.tackle, 3.0);
                add(&mut p.stats.physique, 2.0);
                add(&mut p.stats.speed, -2.0);
            },
        )
    }
    .after(&["Shin Pads"]),
    ability(
        2,
        "Give and Go",
        "After you pass, sprint faster for free for a moment.",
        "",
        false,
        S::Pass,
        A::GiveAndGo,
        l::ROLLER_SKATES,
    )
    .after(&["Crisp Passing"]),
    ability(
        2,
        "Bank Shot",
        "Aim at a wall to shoot off it. The ball comes back faster and turns toward the goal.",
        "",
        false,
        S::Shot,
        A::BankShot,
        l::BOWLER,
    )
    .after(&["Lucky Socks"]),
    ability(
        2,
        "Nutmeg",
        "Bursting past a defender leaves them stunned.",
        "Bursting past nobody adds pressure.",
        false,
        S::Dribble,
        A::Nutmeg,
        l::ACORN_CAP,
    )
    .after(&["Velvet Touch", "Party Piece"])
    .only(&[R::Trickster]),
    ability(
        2,
        "Reckless",
        "Get up from a missed slide twice as fast.",
        "Your tackle zone is smaller.",
        false,
        S::Tackle,
        A::Reckless,
        l::CRASH_HELMET,
    )
    .after(&["Slide Tackle", "Sunday Roast"])
    .only(&[R::Enforcer]),
    ability(
        2,
        "First Time",
        "Shots and headers are 25% harder right after you receive the ball.",
        "",
        false,
        S::Composure,
        A::FirstTime,
        l::STOPWATCH,
    )
    .after(&["Driven Finish"]),
    ability(
        2,
        "Airmail",
        "High passes fly 35% faster.",
        "",
        false,
        S::Pass,
        A::Airmail,
        l::PROPELLER_CAP,
    )
    .after(&["Bending Passes"]),
    ability(
        2,
        "On a String",
        "Passes home in on teammates twice as much, from further away.",
        "",
        false,
        S::Vision,
        A::OnAString,
        l::YARN_SCARF,
    )
    .after(&["Bending Passes", "Little Black Book"])
    .only(&[R::Playmaker]),
    ability(
        2,
        "Interceptor",
        "Reach further to cut out opponents' passes.",
        "",
        false,
        S::Tackle,
        A::Interceptor,
        l::SATELLITE_DISH,
    )
    .after(&["Study Hall", "Crossword"])
    .only(&[R::Sweeper]),
    ability(
        2,
        "Big Punch",
        "Saves are punched far upfield.",
        "Never holds on to a real shot.",
        true,
        S::Hands,
        A::BigPunch,
        l::BOXING_GLOVES,
    )
    .after(&["Quick Recovery"]),
    ability(
        2,
        "Quarterback",
        "Keeper passes are 40% faster and reach anyone.",
        "",
        true,
        S::Pass,
        A::Quarterback,
        l::GRIDIRON_HELMET,
    )
    .after(&["Long Throw", "Passport"])
    .only(&[R::Rover]),
    Upgrade {
        quality: 2,
        drawback: "-3 Composure.",
        ..stats(
            "Triple Espresso",
            "+2 Speed and +2 Stamina.",
            false,
            S::Stamina,
            l::COFFEE_CUP,
            |p| {
                add(&mut p.stats.speed, 2.0);
                add(&mut p.stats.stamina, 2.0);
                add(&mut p.stats.composure, -3.0);
            },
        )
    }
    .after(&["Second Wind"]),
    Upgrade {
        quality: 2,
        drawback: "-2 Physique.",
        ..stats(
            "Egghead",
            "+3 Vision, +2 IQ and +1 Pass.",
            false,
            S::Vision,
            l::BIG_BRAIN,
            |p| {
                add(&mut p.stats.vision, 3.0);
                add(&mut p.stats.iq, 2.0);
                add(&mut p.stats.pass, 1.0);
                add(&mut p.stats.physique, -2.0);
            },
        )
    }
    .after(&["Study Hall"]),
    ability(
        2,
        "Long Shot",
        "Shots from far out fly 20% faster and stray a third less.",
        "",
        false,
        S::Shot,
        A::LongShot,
        l::SCOPE_EYE,
    )
    .after(&["Laser Sight", "Steady Breath"])
    .only(&[R::Sniper]),
    ability(
        2,
        "Fox in the Box",
        "Shots from close to goal home in on it twice as hard.",
        "",
        false,
        S::Composure,
        A::FoxInTheBox,
        l::FOX_EARS,
    )
    .after(&["Loiterer"])
    .only(&[R::Poacher]),
    ability(
        2,
        "Top Bins",
        "High shots never go over the bar, always go in near the top of the goal and lose no speed.",
        "",
        false,
        S::Shot,
        A::TopBins,
        l::WHEELIE_BIN,
    )
    .after(&["Bending Finish"]),
    Upgrade {
        apply: |p| p.shot_curve += 30.0,
        ..ability(
            2,
            "Fine Art",
            "Unlocks big curls. A curled shot hardly strays at all.",
            "",
            false,
            S::Shot,
            A::Finesse,
            l::BERET,
        )
    }
    .after(&["Bending Finish"]),
    ability(
        2,
        "Toe Poke",
        "Shots charge twice as fast.",
        "",
        false,
        S::Composure,
        A::ToePoke,
        l::BIG_TOE,
    )
    .after(&["Ice in Veins"]),
    Upgrade {
        quality: 2,
        ..stats(
            "Battering Ram",
            "+1.5 Physique. Wins headers from further away and heads the ball a third harder.",
            false,
            S::Physique,
            l::RAM_HORNS,
            |p| {
                add(&mut p.stats.physique, 1.5);
                p.spring += 1.0;
            },
        )
    }
    .after(&["Power Base"]),
    ability(
        2,
        "Jet Slide",
        "Slide tackles go much faster and further.",
        "",
        false,
        S::Tackle,
        A::JetSlide,
        l::JETPACK,
    )
    .after(&["Slide Tackle"]),
    ability(
        2,
        "Cactus",
        "Whoever takes the ball off you is hurt and stands still for a moment.",
        "",
        false,
        S::Physique,
        A::Cactus,
        l::CACTUS,
    )
    .after(&["Shin Pads", "Concrete Socks"])
    .only(&[R::Anchor]),
    ability(
        2,
        "Slipstream",
        "Sprinting without the ball costs half the stamina.",
        "",
        false,
        S::Stamina,
        A::Slipstream,
        l::AERO_HELMET,
    )
    .after(&["Deep Tank"]),
    ability(
        2,
        "Counter Punch",
        "18% faster for three seconds after your team wins the ball.",
        "",
        false,
        S::Speed,
        A::CounterPunch,
        l::SPRING_GLOVES,
    )
    .after(&["Quickstep"]),
    ability(
        2,
        "Captain",
        "The whole team runs 10% faster while you have the ball.",
        "",
        false,
        S::Iq,
        A::Captain,
        l::CAPTAINS_HAT,
    )
    .after(&["Team Player"]),
    ability(
        2,
        "Target Man",
        "Passes to you home in twice as hard, and teammates look for you first.",
        "",
        false,
        S::Physique,
        A::TargetMan,
        l::BULLSEYE,
    )
    .after(&["Power Base"]),
    ability(
        2,
        "Cardboard Twin",
        "A cardboard copy of you stands in the goal and stops one shot.",
        "Once hit, it stays down until the next kick-off.",
        true,
        S::Height,
        A::Cutout,
        l::CARDBOARD_BOX,
    )
    .after(&["Tall Frame", "Big Breakfast"])
    .only(&[R::Wall]),
    Upgrade {
        apply: |p| add(&mut p.stats.agility, -1.0),
        ..ability(
            2,
            "Honey Trap",
            "Your box is covered in honey. Shots slow down as they come through it.",
            "-1 Agility. It is your box too.",
            true,
            S::Dive,
            A::HoneyTrap,
            l::HONEY_POT,
        )
    }
    .after(&["Sticky Gum"]),
    ability(
        2,
        "Foghorn",
        "Blasts everyone who shoots from your half, so they aim worse.",
        "",
        true,
        S::Vision,
        A::Foghorn,
        l::FOGHORN,
    )
    .after(&["Periscope"]),
    // ---- Quality 3
    ability(
        3,
        "Knuckleball",
        "Full-power shots wobble all over the place on their way. Keepers misread them and cannot hold them.",
        "Full-power shots cannot be curled.",
        false,
        S::Shot,
        A::Knuckleball,
        l::STONE_FISTS,
    )
    .after(&["First Time"]),
    ability(
        3,
        "Phantom",
        "Bursting leaves a decoy that defenders chase.",
        "Bursts cost double stamina.",
        false,
        S::Dribble,
        A::Phantom,
        l::PHANTOM_MASK,
    )
    .after(&["Nutmeg"])
    .only(&[R::Trickster]),
    ability(
        3,
        "Bullet Time",
        "Time slows down while you charge a kick.",
        "Drains stamina while it lasts.",
        false,
        S::Composure,
        A::BulletTime,
        l::CLOCK,
    )
    .after(&["Toe Poke"]),
    ability(
        3,
        "Maestro",
        "Passes bend around defenders by themselves.",
        "Shots are 25% weaker.",
        false,
        S::Vision,
        A::Maestro,
        l::CONDUCTOR,
    )
    .after(&["On a String"])
    .only(&[R::Playmaker]),
    ability(
        3,
        "Bulldozer",
        "Sprinting into opponents knocks them down.",
        "Your pressure bar is 30% shorter.",
        false,
        S::Physique,
        A::Bulldozer,
        l::DOZER_BLADE,
    )
    .after(&["Reckless"])
    .only(&[R::Enforcer]),
    ability(
        3,
        "Snowball",
        "Each duel you win adds 4% speed this match.",
        "Losing a duel resets it.",
        false,
        S::Speed,
        A::Snowball,
        l::SNOW_HAT,
    )
    .after(&["Speed Demon"]),
    Upgrade {
        apply: |p| {
            // Enough to be useful with the ball at their feet.
            p.stats.speed = p.stats.speed.max(6.0);
            p.stats.dribble = p.stats.dribble.max(5.0);
            p.stats.physique = p.stats.physique.max(5.0);
            p.stats.pass = p.stats.pass.max(8.0);
            p.stats.vision = p.stats.vision.max(8.0);
            p.pass_curve += 15.0;
        },
        ..ability(
            3,
            "Rush Keeper",
            "Joins the midfield as a playmaker, and you can play as them. Bends passes and lifts them, but never shoots.",
            "Leaves the goal empty.",
            true,
            S::Agility,
            A::RushKeeper,
            l::HERO_CAPE,
        )
    }
    .after(&["Quarterback"])
    .only(&[R::Rover]),
    ability(
        3,
        "Robo Leg",
        "Full-power shots fly 30% faster.",
        "Shots take a third longer to charge.",
        false,
        S::Shot,
        A::RoboLeg,
        l::ROBO_LEG,
    )
    .after(&["Glass Cannon"]),
    ability(
        3,
        "Wings",
        "Pressure builds almost half as fast while you sprint with the ball.",
        "Sprinting costs 30% more stamina.",
        false,
        S::Speed,
        A::Wings,
        l::WINGS,
    )
    .after(&["Byline"])
    .only(&[R::Winger]),
    Upgrade {
        apply: |p| add(&mut p.stats.pass, -1.0),
        ..ability(
            3,
            "Vampire",
            "Each duel you win drains the loser's stamina into yours.",
            "-1 Pass.",
            false,
            S::Tackle,
            A::Vampire,
            l::VAMPIRE_CAPE,
        )
    }
    .after(&["Triple Espresso"]),
    Upgrade {
        apply: |p| add(&mut p.stats.speed, -1.0),
        ..ability(
            3,
            "Magnet",
            "Loose balls nearby roll to your feet.",
            "-1 Speed.",
            false,
            S::Iq,
            A::Magnet,
            l::MAGNET,
        )
    }
    .after(&["Study Hall"]),
    ability(
        3,
        "Hot Potato",
        "Every pass your team completes in a row adds 7% to your next shot, up to 35%.",
        "Losing the ball cools it down.",
        false,
        S::Pass,
        A::HotPotato,
        l::FLAME_HAIR,
    )
    .after(&["Give and Go"]),
    Upgrade {
        apply: |p| {
            add(&mut p.stats.hands, -1.0);
            p.lives = p.lives.max(1);
        },
        ..ability(
            3,
            "Nine Lives",
            "Claws the first goal of every match off the line.",
            "-1 Hands.",
            true,
            S::Reaction,
            A::NineLives,
            l::CAT_EARS,
        )
    }
    .after(&["Clean Sheet"])
    .only(&[R::Keeper]),
    Upgrade {
        apply: |p| p.gear.tentacles = gadgets::TENTACLES,
        ..ability(
            3,
            "Octopus",
            "Six tentacles. When a shot is going past you, one shoots out and slaps it away.",
            "Every save costs a tentacle until the next match.",
            true,
            S::Height,
            A::Octopus,
            l::OCTOPUS,
        )
    }
    .after(&["Cardboard Twin"])
    .only(&[R::Wall]),
    ability(
        3,
        "Portal",
        "A portal glides along your goal line. What goes in comes out on the halfway line.",
        "Shooters can see it too.",
        true,
        S::Pass,
        A::Portal,
        l::PORTAL_FRAME,
    )
    .after(&["Foghorn"]),
    ability(
        3,
        "Deep Freeze",
        "A shot that is about to beat you freezes in mid-air, and only you can pick it up.",
        "Takes 25 seconds to get cold again.",
        true,
        S::Agility,
        A::DeepFreeze,
        l::ICE_CROWN,
    )
    .after(&["Trampoline"])
    .only(&[R::Acrobat]),
    ability(
        3,
        "Comet",
        "Full-power shots from far out get faster and faster as they fly. Nobody can hold them.",
        "They cannot be curled.",
        false,
        S::Shot,
        A::Comet,
        l::COMET,
    )
    .after(&["Long Shot"])
    .only(&[R::Sniper]),
    // ---- Quality 4
    ability(
        4,
        "Meteor",
        "Even a keeper who stops your comet is knocked flat by it.",
        "",
        false,
        S::Shot,
        A::Meteor,
        l::METEOR,
    )
    .after(&["Comet"])
    .only(&[R::Sniper]),
    ability(
        4,
        "Chaos Ball",
        "Knuckleballs split in two. The keeper may dive for the fake.",
        "",
        false,
        S::Shot,
        A::ChaosBall,
        l::CHAOS_FISTS,
    )
    .after(&["Knuckleball"]),
    ability(
        4,
        "Hall of Mirrors",
        "Bursting leaves three decoys.",
        "",
        false,
        S::Dribble,
        A::HallOfMirrors,
        l::MIRROR_MASK,
    )
    .after(&["Phantom"])
    .only(&[R::Trickster]),
    ability(
        4,
        "Frozen Moment",
        "You keep moving at full speed while time is slowed.",
        "",
        false,
        S::Composure,
        A::FrozenMoment,
        l::FROZEN_CLOCK,
    )
    .after(&["Bullet Time"]),
    ability(
        4,
        "Puppeteer",
        "Whoever you pass to gets a burst of speed.",
        "",
        false,
        S::Vision,
        A::Puppeteer,
        l::PUPPETEER,
    )
    .after(&["Maestro"])
    .only(&[R::Playmaker]),
    ability(
        4,
        "Wrecking Ball",
        "Opponents you hit fly back and flatten others.",
        "",
        false,
        S::Physique,
        A::WreckingBall,
        l::WRECKING_BALL,
    )
    .after(&["Bulldozer"])
    .only(&[R::Enforcer]),
    ability(
        4,
        "Avalanche",
        "Losing a duel only costs half your Snowball speed.",
        "",
        false,
        S::Speed,
        A::Avalanche,
        l::MOUNTAIN,
    )
    .after(&["Snowball"]),
    Upgrade {
        apply: |p| {
            p.stats.speed = p.stats.speed.max(7.0);
            p.stats.dribble = p.stats.dribble.max(8.0);
            p.stats.composure = p.stats.composure.max(7.0);
            p.stats.shot = p.stats.shot.max(7.0);
            p.trickery = p.trickery.max(0.5);
        },
        ..ability(
            4,
            "Total Football",
            "Now they dribble past people, run into the box and finish what falls to them there.",
            "",
            true,
            S::Agility,
            A::TotalFootball,
            l::GOLDEN_CAPE,
        )
    }
    .after(&["Rush Keeper"])
    .only(&[R::Rover]),
    ability(
        4,
        "Railgun",
        "Full-power shots go straight through defenders, and keepers cannot hold them.",
        "",
        false,
        S::Shot,
        A::Railgun,
        l::RAILGUN_LEGS,
    )
    .after(&["Robo Leg"]),
    ability(
        4,
        "Archangel",
        "Slides pass underneath you while you sprint.",
        "",
        false,
        S::Speed,
        A::Archangel,
        l::ARCHANGEL_WINGS,
    )
    .after(&["Wings"])
    .only(&[R::Winger]),
    ability(
        4,
        "The Count",
        "Each duel you win also adds 3% speed for the rest of the match.",
        "",
        false,
        S::Tackle,
        A::VampireLord,
        l::BAT_WINGS,
    )
    .after(&["Vampire"]),
    ability(
        4,
        "Black Hole",
        "Opponents close to you are 25% slower.",
        "",
        false,
        S::Iq,
        A::BlackHole,
        l::BLACK_HOLE,
    )
    .after(&["Magnet"]),
    ability(
        4,
        "Inferno",
        "After five passes in a row your shots burn through the keeper's gloves.",
        "",
        false,
        S::Pass,
        A::Inferno,
        l::INFERNO,
    )
    .after(&["Hot Potato"]),
    ability(
        4,
        "Cat King",
        "Every fourth save in a match brings back a life.",
        "",
        true,
        S::Reaction,
        A::CatKing,
        l::CAT_CROWN,
    )
    .after(&["Nine Lives"])
    .only(&[R::Keeper]),
    ability(
        4,
        "Kraken",
        "Tentacles grow back during the match, reach further and throw the ball to your striker.",
        "",
        true,
        S::Height,
        A::Kraken,
        l::KRAKEN,
    )
    .after(&["Octopus"])
    .only(&[R::Wall]),
    ability(
        4,
        "Wormhole",
        "Shots that go into your portal come out in front of their goal, still flying.",
        "",
        true,
        S::Pass,
        A::Wormhole,
        l::WORMHOLE,
    )
    .after(&["Portal"]),
    ability(
        4,
        "Ice Age",
        "Freezing a shot also freezes every opponent near your goal.",
        "",
        true,
        S::Agility,
        A::IceAge,
        l::MAMMOTH,
    )
    .after(&["Deep Freeze"])
    .only(&[R::Acrobat]),
    // ---- Quality 1 for one class only
    knack(1, "Number Nine", "+1 Shot, and +1 more in front of goal.", S::Shot, w::NUMBER_NINE,
        &[me(When::NearGoal, &[up(S::Shot, 1.0)])])
    .with(|p| add(&mut p.stats.shot, 1.0)).only(&[R::Striker]),
    knack(1, "Loiterer", "+1 Speed, and +1 more in the other half.", S::Speed, w::HAMMOCK_SOCKS,
        &[me(When::TheirHalf, &[up(S::Speed, 1.0)])])
    .with(|p| add(&mut p.stats.speed, 1.0)).only(&[R::Poacher]),
    knack(1, "Steady Breath", "+1 Composure. Shots from far out stray a fifth less.", S::Composure, w::SNORKEL,
        &[me(When::FarOut, &[(G::Aim, 0.20)])])
    .with(|p| add(&mut p.stats.composure, 1.0)).only(&[R::Sniper]),
    knack(1, "Little Black Book", "+1 Vision. Passes to whoever you found last are firmer.", S::Vision, w::BLACK_BOOK,
        &[me(When::After(E::Pass, 4.0), &[(G::Zip, 0.25)])])
    .with(|p| add(&mut p.stats.vision, 1.0)).only(&[R::Playmaker]),
    knack(1, "Chalk on Your Boots", "+1 Dribble. +1.5 Speed near the touchline.", S::Speed, w::CHALKY_BOOTS,
        &[me(When::Wide, &[up(S::Speed, 1.5)])])
    .with(|p| add(&mut p.stats.dribble, 1.0)).only(&[R::Winger]),
    knack(1, "Party Piece", "+1 Dribble. Skill moves cost a tenth less stamina.", S::Dribble, w::PARTY_HAT,
        &[me(When::Always, &[(G::Tricks, 0.10)])])
    .with(|p| add(&mut p.stats.dribble, 1.0)).only(&[R::Trickster]),
    knack(1, "Third Lung", "+1 Stamina. Gets it back a quarter faster.", S::Stamina, w::THIRD_LUNG,
        &[me(When::Always, &[(G::Breath, 0.25)])])
    .with(|p| add(&mut p.stats.stamina, 1.0)).only(&[R::Engine]),
    knack(1, "Sunday Roast", "+1 Physique. Slides reach a little further.", S::Physique, w::GRAVY_BIB,
        &[me(When::Always, &[(G::Reach, 4.0)])])
    .with(|p| add(&mut p.stats.physique, 1.0)).only(&[R::Enforcer]),
    knack(1, "Concrete Socks", "+1 Tackle. +1.5 Physique in your own half.", S::Tackle, w::CONCRETE_SOCKS,
        &[me(When::OwnHalf, &[up(S::Physique, 1.5)])])
    .with(|p| add(&mut p.stats.tackle, 1.0)).only(&[R::Anchor]),
    knack(1, "Crossword", "+1 IQ. +1 Vision while the others have the ball.", S::Iq, w::PENCIL,
        &[me(When::Defending, &[up(S::Vision, 1.0)])])
    .with(|p| add(&mut p.stats.iq, 1.0)).only(&[R::Sweeper]),
    glove(1, "Pre-match Nap", "+1 Reaction, and +1 Dive until somebody scores.", S::Reaction, w::SLEEP_MASK,
        &[me(When::CleanSheet, &[up(S::Dive, 1.0)])])
    .with(|p| add(&mut p.stats.reaction, 1.0)).only(&[R::Keeper]),
    glove(1, "Big Breakfast", "+1 Hands and +0.5 Height.", S::Hands, w::FRYING_PAN, &[])
    .with(|p| {
        add(&mut p.stats.hands, 1.0);
        add(&mut p.stats.height, 0.5);
    }).only(&[R::Wall]),
    glove(1, "Leotard", "+1 Agility and +0.5 Dive.", S::Agility, w::LEOTARD, &[])
    .with(|p| {
        add(&mut p.stats.agility, 1.0);
        add(&mut p.stats.dive, 0.5);
    }).only(&[R::Acrobat]),
    glove(1, "Passport", "+1 Pass. Quicker on their feet outside the box.", S::Pass, w::PASSPORT,
        &[me(When::Always, &[(G::Pace, 0.08)])])
    .with(|p| add(&mut p.stats.pass, 1.0)).only(&[R::Rover]),
    // The secret one.
    knack(1, DRAGON_SHOES, "They do nothing. They look very good doing it.", S::Speed, w::DRAGON_SHOES, &[]),

    // ---- Striker
    knack(2, "Nose for Goal", "+2 Shot and +1 Composure for 2 seconds after receiving the ball.", S::Shot, w::BIG_NOSE,
        &[me(When::After(E::Received, 2.0), &[up(S::Shot, 2.0), up(S::Composure, 1.0)])])
    .after(&["Driven Finish", "Number Nine"]).only(&[R::Striker]),
    knack(3, "Hat-trick Hero", "Every goal gives +1.2 Shot, Speed and Composure for the rest of the match, three times.", S::Shot, w::THREE_HATS,
        &[me(When::Each(E::Goal, 3), &[up(S::Shot, 1.2), up(S::Speed, 1.2), up(S::Composure, 1.2)])])
    .after(&["Nose for Goal"]).only(&[R::Striker]),
    knack(4, "Golden Boot", "+1.5 Shot, harder shots, and every goal lifts the whole team as well.", S::Shot, w::GOLDEN_BOOTS,
        &[
            me(When::Always, &[up(S::Shot, 1.5), (G::Power, 0.25)]),
            rule(When::Each(E::Goal, 3), To::Mates, &[up(S::Shot, 0.7), up(S::Speed, 0.5)]),
        ])
    .after(&["Hat-trick Hero"]).only(&[R::Striker]),
    knack(5, "Statue Outside the Ground", "Two in one. Opponents near you freeze up in awe, and every ball you receive is a chance.", S::Shot, w::STATUE,
        &[
            rule(When::Always, To::Rivals(210.0), &[up(S::Tackle, -2.0), up(S::Speed, -0.8), up(S::Reaction, -1.5)]),
            me(When::After(E::Received, 4.0), &[up(S::Shot, 3.0), up(S::Composure, 3.0), (G::Aim, 0.3)]),
        ])
    .after(&["Golden Boot"]).only(&[R::Striker]),
    key(3, "Overcharge", "Your next shot within 5 seconds flies half as fast again and goes exactly where you aim.", S::Shot, P::Overcharge, w::BATTERY, &[])
    .after(&["Nose for Goal"]).only(&[R::Striker]),
    // ---- Poacher
    knack(3, "Ghost", "Markers lose track of you. +2 Speed and +1.5 Shot while nobody is near.", S::Speed, w::BEDSHEET,
        &[me(When::Free, &[up(S::Speed, 2.0), up(S::Shot, 1.5)])])
    .does(A::Ghost).after(&["Fox in the Box"]).only(&[R::Poacher]),
    knack(4, "Poltergeist", "Whoever is near you gets the shivers: -2 Tackle, and the keeper -2 Reaction and Dive.", S::Composure, w::POLTERGEIST,
        &[
            rule(When::Always, To::Rivals(230.0), &[up(S::Tackle, -2.0), up(S::Iq, -1.0), up(S::Reaction, -2.0), up(S::Dive, -2.0)]),
            me(When::NearGoal, &[up(S::Shot, 1.5)]),
        ])
    .after(&["Ghost"]).only(&[R::Poacher]),
    key(3, "Vanish", "Nobody can see or press you for 3 seconds. They run after a copy of you instead.", S::Composure, P::Vanish, w::INVISIBLE_PAINT, &[])
    .after(&["Fox in the Box"]).only(&[R::Poacher]),
    // ---- Sniper
    key(3, "Dead Eye", "For 4 seconds shots go exactly where you aim, and keepers see them late.", S::Shot, P::DeadEye, w::EYEPATCH, &[])
    .after(&["Long Shot"]).only(&[R::Sniper]),
    ability(5, "Extinction Event", "Two in one. Meteors sweep aside everybody they fly past, and take off from anywhere.", "", false, S::Shot, A::Extinction, w::DINOSAUR)
    .after(&["Meteor"]).only(&[R::Sniper]),
    // ---- Playmaker
    key(3, "Slow Burn", "Time slows down for everybody but you.", S::Vision, P::SlowBurn, w::CANDLE, &[])
    .after(&["On a String"]).only(&[R::Playmaker]),
    // ---- Winger
    knack(2, "Byline", "+1.5 Speed and +2 Pass near the touchline. Your passes bend.", S::Speed, w::WINDSOCK,
        &[
            me(When::Wide, &[up(S::Speed, 1.5), up(S::Pass, 2.0)]),
            me(When::Always, &[(G::Bend, 15.0)]),
        ])
    .after(&["Quickstep", "Chalk on Your Boots"]).only(&[R::Winger]),
    knack(5, "Seraph", "Two in one. Teammates near you fly along: +2 Speed and a calmer first touch. Your breath never runs out.", S::Speed, w::SERAPH,
        &[
            rule(When::Always, To::Near(270.0), &[up(S::Speed, 2.0), up(S::Composure, 1.5), (G::Hold, 0.25)]),
            me(When::Always, &[(G::Breath, 2.5), up(S::Speed, 1.5), up(S::Dribble, 1.5)]),
        ])
    .after(&["Archangel"]).only(&[R::Winger]),
    key(3, "Turbo", "2.6 seconds of free sprinting, a third faster than you have any right to be.", S::Speed, P::Turbo, w::EXHAUST_PIPES,
        &[me(When::Active, &[(G::Pace, 0.22)])])
    .after(&["Byline"]).only(&[R::Winger]),
    // ---- Trickster
    key(3, "Blink", "Jump a few steps ahead in no time at all. A copy of you stays behind.", S::Dribble, P::Blink, w::MAGIC_WAND, &[])
    .after(&["Nutmeg"]).only(&[R::Trickster]),
    // ---- Engine
    knack(2, "Box to Box", "+1.5 Tackle and Physique in your own half, +1.5 Shot and Dribble in the other.", S::Stamina, w::TWO_TONE_SOCKS,
        &[
            me(When::OwnHalf, &[up(S::Tackle, 1.5), up(S::Physique, 1.5)]),
            me(When::TheirHalf, &[up(S::Shot, 1.5), up(S::Dribble, 1.5)]),
        ])
    .after(&["Second Wind", "Third Lung"]).only(&[R::Engine]),
    knack(3, "Perpetual Motion", "Stamina comes back twice as fast. +1.5 Speed and Tackle while fresh.", S::Stamina, w::HAMSTER_WHEEL,
        &[
            me(When::Always, &[(G::Breath, 1.0)]),
            me(When::Fresh, &[up(S::Speed, 1.5), up(S::Tackle, 1.5)]),
        ])
    .after(&["Box to Box"]).only(&[R::Engine]),
    knack(4, "Ninety Minutes", "The last minute is yours: +2.5 Speed, Tackle, Shot and Dribble. Teammates find their second wind too.", S::Stamina, w::ALARM_CLOCK,
        &[
            me(When::Late, &[up(S::Speed, 2.5), up(S::Tackle, 2.5), up(S::Shot, 2.5), up(S::Dribble, 2.5)]),
            me(When::Always, &[up(S::Speed, 0.7), up(S::Physique, 1.0)]),
            rule(When::Always, To::Mates, &[(G::Breath, 0.5)]),
        ])
    .after(&["Perpetual Motion"]).only(&[R::Engine]),
    key(3, "Adrenaline", "Stamina back to full, and +2 Speed, Tackle and Physique for 5 seconds.", S::Stamina, P::Adrenaline, w::HEART_MONITOR,
        &[me(When::Active, &[up(S::Speed, 2.0), up(S::Tackle, 2.0), up(S::Physique, 2.0)])])
    .after(&["Box to Box"]).only(&[R::Engine]),
    // ---- Enforcer
    key(3, "Ground Pound", "Jump up, land hard. Everybody near falls over and drops the ball.", S::Physique, P::GroundPound, w::MOON_BOOTS, &[])
    .after(&["Reckless"]).only(&[R::Enforcer]),
    // ---- Anchor
    knack(3, "Iron Curtain", "Opponents near you get -1.5 Dribble and Shot. +1.5 Tackle in your own half.", S::Tackle, w::IRON_CURTAIN,
        &[
            rule(When::Always, To::Rivals(200.0), &[up(S::Dribble, -1.5), up(S::Shot, -1.5)]),
            me(When::OwnHalf, &[up(S::Tackle, 1.5)]),
        ])
    .after(&["Cactus"]).only(&[R::Anchor]),
    knack(4, "Fortress", "The curtain hangs wider, slows people down, and your keeper gets +1.5 Reaction and Dive.", S::Physique, w::CASTLE,
        &[
            rule(When::Always, To::Rivals(290.0), &[up(S::Dribble, -1.0), up(S::Shot, -1.0), up(S::Speed, -1.0)]),
            rule(When::Always, To::Keeper, &[up(S::Reaction, 1.5), up(S::Dive, 1.5)]),
            me(When::Always, &[up(S::Physique, 1.5)]),
        ])
    .after(&["Iron Curtain"]).only(&[R::Anchor]),
    key(3, "Barricade", "Throw up a row of sandbags for 5 seconds. Shots, passes and people stop there.", S::Tackle, P::Barricade, w::SANDBAG, &[])
    .after(&["Cactus"]).only(&[R::Anchor]),
    // ---- Sweeper
    knack(3, "Sixth Sense", "+1.5 IQ and Speed while the others have the ball. An interception gives +3 Pass and Vision.", S::Vision, w::THIRD_EYE,
        &[
            me(When::Defending, &[up(S::Iq, 1.5), up(S::Speed, 1.5)]),
            me(When::After(E::Interception, 4.0), &[up(S::Pass, 3.0), up(S::Vision, 3.0)]),
        ])
    .after(&["Interceptor"]).only(&[R::Sweeper]),
    knack(4, "Grandmaster", "Everybody stands where you would: teammates get +1.5 IQ, Tackle and Speed while defending.", S::Iq, w::CHESS_CROWN,
        &[
            rule(When::Defending, To::Mates, &[up(S::Iq, 1.5), up(S::Tackle, 1.5), up(S::Speed, 1.0)]),
            me(When::Always, &[up(S::Tackle, 1.5), (G::Reach, 6.0)]),
        ])
    .after(&["Sixth Sense"]).only(&[R::Sweeper]),
    key(3, "Lasso", "Rope in a loose ball or a pass, or drag back whoever has it.", S::Tackle, P::Lasso, w::LASSO, &[])
    .after(&["Interceptor"]).only(&[R::Sweeper]),
    // ---- Neutral paths
    knack(2, "Overlap", "Pass and go: +2.5 Speed for 3 seconds after a pass gets there.", S::Speed, w::OVERLAP_BIB,
        &[me(When::After(E::Pass, 3.0), &[up(S::Speed, 2.5)])])
    .after(&["Quickstep", "Team Player"]),
    knack(3, "Libero", "+2 Tackle and IQ in your own half, +2 Shot and Pass in the other.", S::Iq, w::LIBERO_SCARF,
        &[
            me(When::OwnHalf, &[up(S::Tackle, 2.0), up(S::Iq, 2.0)]),
            me(When::TheirHalf, &[up(S::Shot, 2.0), up(S::Pass, 2.0)]),
        ])
    .after(&["Overlap"]),
    knack(4, "Total Player", "+1.3 to every single thing you do.", S::Iq, w::SWISS_KNIFE,
        &[me(When::Always, &[
            up(S::Shot, 1.3), up(S::Dribble, 1.3), up(S::Pass, 1.3), up(S::Tackle, 1.3), up(S::Physique, 1.3),
            up(S::Speed, 1.3), up(S::Stamina, 1.3), up(S::Vision, 1.3), up(S::Iq, 1.3), up(S::Composure, 1.3),
        ])])
    .after(&["Libero"]),
    knack(5, "One-Man Eleven", "Two in one. Whatever you do well makes you better at everything, and the whole team at half of it.", S::Iq, w::ONE_MAN_BAND,
        &[
            me(When::Each(E::Pass, 4), &[up(S::Pass, 0.4), up(S::Shot, 0.4), up(S::Speed, 0.3)]),
            me(When::Each(E::Tackle, 4), &[up(S::Tackle, 0.5), up(S::Physique, 0.5), up(S::Dribble, 0.4)]),
            rule(When::Each(E::Pass, 4), To::Mates, &[up(S::Pass, 0.2), up(S::Shot, 0.2), up(S::Speed, 0.2)]),
            rule(When::Each(E::Tackle, 4), To::Mates, &[up(S::Tackle, 0.25), up(S::Physique, 0.25)]),
        ])
    .after(&["Total Player"]),
    knack(2, "Pickpocket", "Winning the ball gives +2.5 Speed and Dribble for 3 seconds.", S::Tackle, w::STRIPED_JUMPER,
        &[me(When::After(E::Tackle, 3.0), &[up(S::Speed, 2.5), up(S::Dribble, 2.5)])])
    .after(&["Street Smarts", "Slide Tackle"]),
    knack(3, "Cat Burglar", "Slides reach further, and a won ball also gives +3 Shot and Pass for 4 seconds.", S::Tackle, w::BURGLAR_MASK,
        &[
            me(When::Always, &[(G::Reach, 8.0)]),
            me(When::After(E::Tackle, 4.0), &[up(S::Shot, 3.0), up(S::Pass, 3.0)]),
        ])
    .after(&["Pickpocket"]),
    knack(4, "Grand Theft Football", "Every ball you win is worth +0.8 Speed, Dribble, Tackle and Shot until full time, four times.", S::Tackle, w::LOOT_BAG,
        &[me(When::Each(E::Tackle, 4), &[up(S::Speed, 0.6), up(S::Dribble, 0.8), up(S::Tackle, 0.8), up(S::Shot, 0.8)])])
    .after(&["Cat Burglar"]),
    knack(2, "Understudy", "+0.5 Pass, Shot and Tackle. From now on you are dealt the cards of every class.", S::Iq, w::THEATRE_MASKS,
        &[me(When::Always, &[up(S::Pass, 0.5), up(S::Shot, 0.5), up(S::Tackle, 0.5)])])
    .with(|p| p.understudy = true)
    .after(&["Study Hall", "Team Player"]),
    knack(2, "Wolf Pack", "+1.5 Tackle and Speed with a teammate near, and they get +0.7.", S::Tackle, w::WOLF_EARS,
        &[
            me(When::Together, &[up(S::Tackle, 1.5), up(S::Speed, 1.5)]),
            rule(When::Always, To::Near(220.0), &[up(S::Tackle, 0.7), up(S::Speed, 0.7)]),
        ])
    .after(&["Team Player", "Shin Pads"]),
    knack(3, "Alpha", "Teammates within shouting distance get +1.5 Tackle, Dribble and Composure.", S::Physique, w::ALPHA_MANE,
        &[
            rule(When::Always, To::Near(260.0), &[up(S::Tackle, 1.5), up(S::Dribble, 1.5), up(S::Composure, 1.5)]),
            me(When::Always, &[up(S::Physique, 1.0)]),
        ])
    .after(&["Wolf Pack"]),
    knack(2, "Metronome", "+2 Pass and Vision once your team has made 3 passes in a row.", S::Pass, w::METRONOME,
        &[me(When::Flowing(3), &[up(S::Pass, 2.0), up(S::Vision, 2.0)])])
    .after(&["Crisp Passing"]),
    knack(3, "Perfect Pitch", "After 3 passes in a row everybody gets +1 Pass and Composure. After 5, +2 Shot.", S::Pass, w::HEADPHONES,
        &[
            rule(When::Flowing(3), To::Mates, &[up(S::Pass, 1.0), up(S::Composure, 1.0)]),
            rule(When::Flowing(5), To::Mates, &[up(S::Shot, 2.0)]),
            me(When::Flowing(5), &[up(S::Shot, 2.0)]),
        ])
    .after(&["Metronome"]),
    knack(2, "Sugar Rush", "+2 Speed and Dribble for the first 45 seconds.", S::Speed, w::LOLLIPOP,
        &[
            me(When::Early, &[up(S::Speed, 2.0), up(S::Dribble, 2.0)]),
            me(When::Late, &[up(S::Speed, -0.7)]),
        ])
    .but("-0.7 Speed in the last minute.").after(&["Second Wind"]),
    knack(2, "Fashionably Late", "+2.5 Shot and +1.5 Speed in the last minute and in sudden death.", S::Composure, w::BOW_TIE,
        &[me(When::Late, &[up(S::Shot, 2.5), up(S::Speed, 1.5)])])
    .after(&["Ice in Veins"]),
    knack(3, "Extra Time", "The whole team gets +1.5 Speed, Shot and Tackle in the last minute and in sudden death.", S::Stamina, w::HOURGLASS,
        &[
            rule(When::Late, To::Mates, &[up(S::Speed, 1.5), up(S::Shot, 1.5), up(S::Tackle, 1.5)]),
            me(When::Late, &[up(S::Speed, 1.0), up(S::Tackle, 1.5)]),
        ])
    .after(&["Sugar Rush", "Fashionably Late"]),
    knack(3, "Giraffe Neck", "Reach balls nobody else can, and head them half as hard again.", S::Physique, w::GIRAFFE_NECK,
        &[me(When::Always, &[(G::Spring, 1.4)])])
    .after(&["Battering Ram", "Target Man"]),
    knack(4, "Skyscraper", "Nobody wins a header against you. +2.5 Shot in front of goal, +1.5 Tackle in front of your own.", S::Physique, w::SKYSCRAPER,
        &[
            me(When::Always, &[(G::Spring, 1.3)]),
            me(When::NearGoal, &[up(S::Shot, 2.5)]),
            me(When::OwnHalf, &[up(S::Tackle, 1.5)]),
        ])
    .after(&["Giraffe Neck"]),
    ability(3, "Trick of the Light", "Your shots shimmer. Keepers see them late, and +10 degrees of curl.", "", false, S::Shot, A::TrickOfLight, w::KALEIDOSCOPE)
    .with(|p| p.shot_curve += 10.0)
    .after(&["Fine Art"]),
    ability(4, "Refraction", "Full shots change direction twice on the way, like light through a prism, and still end up where you aimed.", "", false, S::Shot, A::Refraction, w::PRISM)
    .after(&["Trick of the Light"]),
    ability(3, "Pinball", "Shots come off the walls a quarter faster and turn much further toward goal.", "", false, S::Shot, A::Pinball, w::PINBALL_BUMPERS)
    .after(&["Bank Shot"]),
    ability(4, "Tilt", "Every wall is a trampoline. The keeper keeps staring at where the ball came from.", "", false, S::Shot, A::Tilt, w::JACKPOT)
    .after(&["Pinball"]),
    key(3, "Rallying Cry", "Everybody gets their breath back, and +1.5 Speed and +1 Tackle for 5 seconds.", S::Iq, P::RallyingCry, w::MEGAPHONE,
        &[
            rule(When::Active, To::Mates, &[up(S::Speed, 1.5), up(S::Tackle, 1.0)]),
            me(When::Active, &[up(S::Speed, 1.5), up(S::Tackle, 1.0)]),
        ])
    .after(&["Captain"]),
    key(4, "Skipper's Speech", "The cry lasts longer, comes back sooner, and gives +2 Shot, Pass and Composure on top.", S::Iq, P::Speech, w::MEDALS,
        &[
            rule(When::Active, To::Mates, &[up(S::Speed, 1.0), up(S::Shot, 2.0), up(S::Pass, 2.0), up(S::Composure, 2.0)]),
            me(When::Active, &[up(S::Speed, 1.0), up(S::Shot, 2.0), up(S::Pass, 2.0), up(S::Composure, 2.0)]),
        ])
    .after(&["Rallying Cry"]),
    key(3, "Stunt Double", "Two copies of you run off in different directions. Defenders have to pick one.", S::Dribble, P::StuntDouble, w::STUNT_HELMET, &[])
    .after(&["Counter Punch", "Slipstream"]),
    key(3, "Referee's Whistle", "Blow it. Every opponent near stops for a second out of pure habit.", S::Iq, P::Whistle, w::REFEREE_KIT, &[])
    .after(&["Egghead", "Brick Wall"]),
    knack(2, "Underdog", "While behind: +1.5 Shot, Speed, Tackle and Dribble.", S::Composure, w::PUPPY_EARS,
        &[me(When::Behind, &[up(S::Shot, 1.5), up(S::Speed, 1.5), up(S::Tackle, 1.5), up(S::Dribble, 1.5)])])
    .after(&["Street Smarts", "Ice in Veins"]),
    knack(3, "Giant Killer", "While behind or level, opponents near you get -1.5 Tackle and Physique, and you +2 Shot.", S::Composure, w::SLINGSHOT,
        &[
            rule(When::Behind, To::Rivals(240.0), &[up(S::Tackle, -1.5), up(S::Physique, -1.5)]),
            rule(When::Level, To::Rivals(240.0), &[up(S::Tackle, -1.5), up(S::Physique, -1.5)]),
            me(When::Behind, &[up(S::Shot, 2.0)]),
            me(When::Level, &[up(S::Shot, 2.0)]),
        ])
    .after(&["Underdog"]),
    knack(2, "Front Runner", "While ahead: +1.5 Dribble, Pass and Composure for you, +0.7 for everybody else.", S::Pass, w::YELLOW_JERSEY,
        &[
            me(When::Ahead, &[up(S::Dribble, 1.5), up(S::Pass, 1.5), up(S::Composure, 1.5)]),
            rule(When::Ahead, To::Mates, &[up(S::Dribble, 0.7), up(S::Pass, 0.7), up(S::Composure, 0.7)]),
        ])
    .after(&["Crisp Passing", "Quickstep"]),
    knack(2, "Bullfighter", "+2.5 Dribble as soon as somebody presses you.", S::Dribble, w::RED_CLOTH,
        &[me(When::Pressed, &[up(S::Dribble, 2.5)])])
    .after(&["Velvet Touch"]),
    knack(3, "Matador", "Going past somebody gives +2 Speed and Shot for 3 seconds. The pressure bar is a fifth bigger.", S::Dribble, w::MATADOR_HAT,
        &[
            me(When::After(E::Beat, 3.0), &[up(S::Speed, 2.0), up(S::Shot, 2.0)]),
            me(When::Always, &[(G::Hold, 0.20)]),
        ])
    .after(&["Bullfighter"]),
    knack(4, "Ole", "Everybody you go past makes you better until full time, five times. Those near you lunge at nothing.", S::Dribble, w::BULL_HORNS,
        &[
            me(When::Each(E::Beat, 5), &[up(S::Dribble, 0.6), up(S::Speed, 0.4), up(S::Shot, 0.5)]),
            rule(When::Always, To::Rivals(150.0), &[up(S::Tackle, -2.0)]),
        ])
    .after(&["Matador"]),
    // ---- Keepers
    glove(2, "Clean Sheet", "+1.5 Reaction and Dive until somebody scores.", S::Reaction, w::BEDDING,
        &[me(When::CleanSheet, &[up(S::Reaction, 1.5), up(S::Dive, 1.5)])])
    .after(&["Lightning Reflexes", "Pre-match Nap"]).only(&[R::Keeper]),
    knack(5, "Sphinx", "Two in one. A second spare life in every match, and whoever comes near has to solve a riddle first.", S::Reaction, w::SPHINX,
        &[rule(When::Always, To::Rivals(400.0), &[up(S::Shot, -1.8), up(S::Composure, -2.0), up(S::Iq, -2.0)])])
    .in_goal().does(A::Sphinx).after(&["Cat King"]).only(&[R::Keeper]),
    key(3, "Second Sight", "For 4 seconds: +4 Reaction, +3 Agility and +2 Dive.", S::Reaction, P::SecondSight, w::CRYSTAL_BALL,
        &[me(When::Active, &[up(S::Reaction, 4.0), up(S::Agility, 3.0), up(S::Dive, 2.0)])])
    .in_goal().after(&["Clean Sheet"]).only(&[R::Keeper]),
    key(3, "Shutter", "Pull it down for a moment. Nothing goes in.", S::Height, P::Shutter, w::SHUTTER, &[])
    .in_goal().after(&["Cardboard Twin"]).only(&[R::Wall]),
    glove(2, "Trampoline", "+1.5 Agility and +1 Height. Gets up from a dive much faster.", S::Agility, w::TRAMPOLINE,
        &[me(When::Always, &[up(S::Agility, 1.5), up(S::Height, 1.0), (G::Breath, 0.5)])])
    .after(&["Agile Feet", "Leotard", "Grasshopper"]).only(&[R::Acrobat]),
    key(3, "Full Stretch", "For 3 seconds no dive falls short, and arms are half as long again.", S::Dive, P::FullStretch, w::RUBBER_ARMS, &[])
    .in_goal().after(&["Trampoline"]).only(&[R::Acrobat]),
    key(3, "Launch", "Hurl the ball to whoever is furthest forward, who sets off at once.", S::Pass, P::Launch, w::CATAPULT, &[])
    .in_goal().after(&["Quarterback"]).only(&[R::Rover]),
    key(3, "Time Out", "Your five get their breath back and +1 Speed, and the other team gets -1 for 4 seconds.", S::Reaction, P::TimeOut, w::WHITE_TOWEL,
        &[
            rule(When::Active, To::Mates, &[up(S::Speed, 1.0)]),
            rule(When::Active, To::Rivals(3000.0), &[up(S::Speed, -1.0)]),
        ])
    .in_goal().after(&["Big Punch", "Sergeant"]),
    glove(2, "Mind Games", "Opponents within shooting distance get -1.2 Shot and Composure.", S::Reaction, w::POKER_FACE,
        &[rule(When::Always, To::Rivals(330.0), &[up(S::Shot, -1.2), up(S::Composure, -1.2)])])
    .after(&["Traffic Cone", "Lightning Reflexes"]),
    glove(3, "Hypnosis", "The mind games reach half the pitch, and nobody near you can think straight.", S::Reaction, w::SPIRAL_EYES,
        &[
            rule(When::Always, To::Rivals(560.0), &[up(S::Shot, -0.8), up(S::Composure, -1.5)]),
            rule(When::Always, To::Rivals(260.0), &[up(S::Shot, -1.0), up(S::Iq, -2.0), up(S::Speed, -0.8)]),
        ])
    .after(&["Mind Games"]),
    glove(2, "Sergeant", "Teammates near you get +1.2 Tackle and IQ.", S::Vision, w::SERGEANT_CAP,
        &[rule(When::Always, To::Near(380.0), &[up(S::Tackle, 1.2), up(S::Iq, 1.2)])])
    .after(&["Long Throw", "Safe Hands"]),
    glove(3, "General", "Your voice reaches everywhere: +1 Tackle, IQ and Speed for all four while defending.", S::Vision, w::GENERAL_HAT,
        &[rule(When::Defending, To::Mates, &[up(S::Tackle, 1.0), up(S::Iq, 1.0), up(S::Speed, 1.0)])])
    .after(&["Sergeant"]),

    // ---- The dragon
    knack(2, "Ember", "Your feet are warm. Winning the ball or beating somebody gives +1.5 Speed and harder shots for 3 seconds. +0.5 Shot.", S::Speed, w::EMBER,
        &[
            me(When::After(E::Tackle, 3.0), &[up(S::Speed, 1.5), (G::Power, 0.35)]),
            me(When::After(E::Beat, 3.0), &[up(S::Speed, 1.5), (G::Power, 0.35)]),
        ])
    .with(|p| add(&mut p.stats.shot, 0.5))
    .grown_from(&[DRAGON_SHOES]),
    knack(3, "Dragon Heart", "The fire burns for 5 seconds and gives +2 Shot, Dribble, Pass and Tackle as well.", S::Speed, w::DRAGON_HEART,
        &[
            me(When::After(E::Tackle, 5.0), &[up(S::Shot, 2.0), up(S::Dribble, 2.0), up(S::Pass, 2.0), up(S::Tackle, 1.5), up(S::Speed, 0.5)]),
            me(When::After(E::Beat, 5.0), &[up(S::Shot, 1.5), up(S::Dribble, 1.0), up(S::Pass, 1.5), up(S::Speed, 0.5)]),
        ])
    .grown_from(&["Ember"]),
    key(4, "Dragon Soul", "The fire never goes out: +1.2 Shot, Dribble, Pass, Tackle and Speed. Roar to throw everybody near off their feet.", S::Speed, P::Roar, w::DRAGON_SOUL,
        &[
            me(When::Always, &[up(S::Shot, 1.2), up(S::Dribble, 1.2), up(S::Pass, 1.2), up(S::Tackle, 1.2), up(S::Speed, 1.0)]),
            me(When::Active, &[up(S::Shot, 1.5), up(S::Speed, 1.5)]),
        ])
    .grown_from(&["Dragon Heart"]),
    key(5, "Dragon of Light", "Three in one. Passes of pure light never stray. Doubles of light defend and play one-twos. Full shots bend like light through a prism. Dash through people.", S::Pass, P::LightDash, w::DRAGON_OF_LIGHT,
        &[
            me(When::Always, &[up(S::Speed, 1.5), up(S::Pass, 3.0), up(S::Vision, 3.0), (G::Zip, 0.8)]),
            rule(When::After(E::Pass, 3.0), To::Found, &[up(S::Shot, 2.0), up(S::Composure, 2.0)]),
        ])
    .does(A::DragonOfLight).grown_from(&["Dragon Soul"]),
    key(5, "Dragon of Darkness", "Three in one. Full shots are cannonballs that no gloves can stop. Claws hold whoever you dribble at. Scales that nobody moves.", S::Shot, P::DragonClaw, w::DRAGON_OF_DARKNESS,
        &[me(When::Always, &[
            up(S::Shot, 3.0), up(S::Physique, 3.0), up(S::Tackle, 2.0), up(S::Speed, -1.8), (G::Hold, 0.35), (G::Reach, 10.0),
        ])])
    .does(A::DragonOfDarkness).but("Slow.").grown_from(&["Dragon Soul"]),
];
