//! Upgrade cards. Quality 1 is a stat boost, 2 a trade or a small ability, 3 an
//! ability that changes play, and 4 an evolved quality 3. Quality 5 is reserved
//! for secret upgrades and is never offered yet.
use crate::cosmetics::{Cosmetic, looks as l};
use crate::*;
use macroquad::rand::RandGenerator;

#[derive(Clone, Copy)]
pub(crate) struct Upgrade {
    pub(crate) title: &'static str,
    pub(crate) detail: &'static str,
    pub(crate) drawback: &'static str,
    pub(crate) quality: u8,
    pub(crate) keeper: bool,
    /// Picks the card's colour, and which archetypes are dealt it most.
    pub(crate) stat: UpgradeStat,
    pub(crate) ability: Option<Ability>,
    /// What whoever takes it wears from then on.
    pub(crate) look: Cosmetic,
    apply: fn(&mut Player),
}

// How often a card comes from what the player's archetype is good at.
const OWN_CARD_PERCENT: u32 = 65;

fn add(stat: &mut f32, amount: f32) {
    *stat = (*stat + amount).clamp(1.0, 10.0);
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
        title,
        detail,
        drawback: "",
        quality: 1,
        keeper,
        stat,
        ability: None,
        look,
        apply,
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
        title,
        detail,
        drawback,
        quality,
        keeper,
        stat,
        ability: Some(ability),
        look,
        apply: |_| {},
    }
}

use Ability as A;
use UpgradeStat as S;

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
    },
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
    },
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
    },
    ability(
        2,
        "Give and Go",
        "After you pass, sprint faster for free for a moment.",
        "",
        false,
        S::Pass,
        A::GiveAndGo,
        l::ROLLER_SKATES,
    ),
    ability(
        2,
        "Bank Shot",
        "Aim at a wall to shoot off it. The ball comes back faster and turns toward the goal.",
        "",
        false,
        S::Shot,
        A::BankShot,
        l::BOWLER,
    ),
    ability(
        2,
        "Nutmeg",
        "Bursting past a defender leaves them stunned.",
        "Bursting past nobody adds pressure.",
        false,
        S::Dribble,
        A::Nutmeg,
        l::ACORN_CAP,
    ),
    ability(
        2,
        "Reckless",
        "Get up from a missed slide twice as fast.",
        "Your tackle zone is smaller.",
        false,
        S::Tackle,
        A::Reckless,
        l::CRASH_HELMET,
    ),
    ability(
        2,
        "First Time",
        "Shots and headers are 25% harder right after you receive the ball.",
        "",
        false,
        S::Composure,
        A::FirstTime,
        l::STOPWATCH,
    ),
    ability(
        2,
        "Airmail",
        "High passes fly 35% faster.",
        "",
        false,
        S::Pass,
        A::Airmail,
        l::PROPELLER_CAP,
    ),
    ability(
        2,
        "On a String",
        "Passes home in on teammates twice as much, from further away.",
        "",
        false,
        S::Vision,
        A::OnAString,
        l::YARN_SCARF,
    ),
    ability(
        2,
        "Interceptor",
        "Reach further to cut out opponents' passes.",
        "",
        false,
        S::Tackle,
        A::Interceptor,
        l::SATELLITE_DISH,
    ),
    ability(
        2,
        "Big Punch",
        "Saves are punched far upfield.",
        "Never holds on to a real shot.",
        true,
        S::Hands,
        A::BigPunch,
        l::BOXING_GLOVES,
    ),
    ability(
        2,
        "Quarterback",
        "Keeper passes are 40% faster and reach anyone.",
        "",
        true,
        S::Pass,
        A::Quarterback,
        l::GRIDIRON_HELMET,
    ),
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
    },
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
    },
    ability(
        2,
        "Long Shot",
        "Shots from far out fly 20% faster and stray a third less.",
        "",
        false,
        S::Shot,
        A::LongShot,
        l::SCOPE_EYE,
    ),
    ability(
        2,
        "Fox in the Box",
        "Shots from close to goal home in on it twice as hard.",
        "",
        false,
        S::Composure,
        A::FoxInTheBox,
        l::FOX_EARS,
    ),
    ability(
        2,
        "Top Bins",
        "High shots never go over the bar, always go in near the top of the goal and lose no speed.",
        "",
        false,
        S::Shot,
        A::TopBins,
        l::WHEELIE_BIN,
    ),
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
    },
    ability(
        2,
        "Toe Poke",
        "Shots charge twice as fast.",
        "",
        false,
        S::Composure,
        A::ToePoke,
        l::BIG_TOE,
    ),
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
    },
    ability(
        2,
        "Jet Slide",
        "Slide tackles go much faster and further.",
        "",
        false,
        S::Tackle,
        A::JetSlide,
        l::JETPACK,
    ),
    ability(
        2,
        "Cactus",
        "Whoever takes the ball off you is hurt and stands still for a moment.",
        "",
        false,
        S::Physique,
        A::Cactus,
        l::CACTUS,
    ),
    ability(
        2,
        "Slipstream",
        "Sprinting without the ball costs half the stamina.",
        "",
        false,
        S::Stamina,
        A::Slipstream,
        l::AERO_HELMET,
    ),
    ability(
        2,
        "Counter Punch",
        "18% faster for three seconds after your team wins the ball.",
        "",
        false,
        S::Speed,
        A::CounterPunch,
        l::SPRING_GLOVES,
    ),
    ability(
        2,
        "Captain",
        "The whole team runs 10% faster while you have the ball.",
        "",
        false,
        S::Iq,
        A::Captain,
        l::CAPTAINS_HAT,
    ),
    ability(
        2,
        "Target Man",
        "Passes to you home in twice as hard, and teammates look for you first.",
        "",
        false,
        S::Physique,
        A::TargetMan,
        l::BULLSEYE,
    ),
    ability(
        2,
        "Cardboard Twin",
        "A cardboard copy of you stands in the goal and stops one shot.",
        "Once hit, it stays down until the next kick-off.",
        true,
        S::Height,
        A::Cutout,
        l::CARDBOARD_BOX,
    ),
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
    },
    ability(
        2,
        "Foghorn",
        "Blasts everyone who shoots from your half, so they aim worse.",
        "",
        true,
        S::Vision,
        A::Foghorn,
        l::FOGHORN,
    ),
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
    ),
    ability(
        3,
        "Phantom",
        "Bursting leaves a decoy that defenders chase.",
        "Bursts cost double stamina.",
        false,
        S::Dribble,
        A::Phantom,
        l::PHANTOM_MASK,
    ),
    ability(
        3,
        "Bullet Time",
        "Time slows down while you charge a kick.",
        "Drains stamina while it lasts.",
        false,
        S::Composure,
        A::BulletTime,
        l::CLOCK,
    ),
    ability(
        3,
        "Maestro",
        "Passes bend around defenders by themselves.",
        "Shots are 25% weaker.",
        false,
        S::Vision,
        A::Maestro,
        l::CONDUCTOR,
    ),
    ability(
        3,
        "Bulldozer",
        "Sprinting into opponents knocks them down.",
        "Your pressure bar is 30% shorter.",
        false,
        S::Physique,
        A::Bulldozer,
        l::DOZER_BLADE,
    ),
    ability(
        3,
        "Snowball",
        "Each duel you win adds 4% speed this match.",
        "Losing a duel resets it.",
        false,
        S::Speed,
        A::Snowball,
        l::SNOW_HAT,
    ),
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
    },
    ability(
        3,
        "Robo Leg",
        "Full-power shots fly 30% faster.",
        "Shots take a third longer to charge.",
        false,
        S::Shot,
        A::RoboLeg,
        l::ROBO_LEG,
    ),
    ability(
        3,
        "Wings",
        "Pressure builds almost half as fast while you sprint with the ball.",
        "Sprinting costs 30% more stamina.",
        false,
        S::Speed,
        A::Wings,
        l::WINGS,
    ),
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
    },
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
    },
    ability(
        3,
        "Hot Potato",
        "Every pass your team completes in a row adds 7% to your next shot, up to 35%.",
        "Losing the ball cools it down.",
        false,
        S::Pass,
        A::HotPotato,
        l::FLAME_HAIR,
    ),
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
    },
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
    },
    ability(
        3,
        "Portal",
        "A portal glides along your goal line. What goes in comes out on the halfway line.",
        "Shooters can see it too.",
        true,
        S::Pass,
        A::Portal,
        l::PORTAL_FRAME,
    ),
    ability(
        3,
        "Deep Freeze",
        "A shot that is about to beat you freezes in mid-air, and only you can pick it up.",
        "Takes 25 seconds to get cold again.",
        true,
        S::Agility,
        A::DeepFreeze,
        l::ICE_CROWN,
    ),
    ability(
        3,
        "Comet",
        "Full-power shots from far out get faster and faster as they fly. Nobody can hold them.",
        "They cannot be curled.",
        false,
        S::Shot,
        A::Comet,
        l::COMET,
    ),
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
    ),
    ability(
        4,
        "Chaos Ball",
        "Knuckleballs split in two. The keeper may dive for the fake.",
        "",
        false,
        S::Shot,
        A::ChaosBall,
        l::CHAOS_FISTS,
    ),
    ability(
        4,
        "Hall of Mirrors",
        "Bursting leaves three decoys.",
        "",
        false,
        S::Dribble,
        A::HallOfMirrors,
        l::MIRROR_MASK,
    ),
    ability(
        4,
        "Frozen Moment",
        "You keep moving at full speed while time is slowed.",
        "",
        false,
        S::Composure,
        A::FrozenMoment,
        l::FROZEN_CLOCK,
    ),
    ability(
        4,
        "Puppeteer",
        "Whoever you pass to gets a burst of speed.",
        "",
        false,
        S::Vision,
        A::Puppeteer,
        l::PUPPETEER,
    ),
    ability(
        4,
        "Wrecking Ball",
        "Opponents you hit fly back and flatten others.",
        "",
        false,
        S::Physique,
        A::WreckingBall,
        l::WRECKING_BALL,
    ),
    ability(
        4,
        "Avalanche",
        "Losing a duel only costs half your Snowball speed.",
        "",
        false,
        S::Speed,
        A::Avalanche,
        l::MOUNTAIN,
    ),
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
    },
    ability(
        4,
        "Railgun",
        "Full-power shots go straight through defenders, and keepers cannot hold them.",
        "",
        false,
        S::Shot,
        A::Railgun,
        l::RAILGUN_LEGS,
    ),
    ability(
        4,
        "Archangel",
        "Slides pass underneath you while you sprint.",
        "",
        false,
        S::Speed,
        A::Archangel,
        l::ARCHANGEL_WINGS,
    ),
    ability(
        4,
        "The Count",
        "Each duel you win also adds 3% speed for the rest of the match.",
        "",
        false,
        S::Tackle,
        A::VampireLord,
        l::BAT_WINGS,
    ),
    ability(
        4,
        "Black Hole",
        "Opponents close to you are 25% slower.",
        "",
        false,
        S::Iq,
        A::BlackHole,
        l::BLACK_HOLE,
    ),
    ability(
        4,
        "Inferno",
        "After five passes in a row your shots burn through the keeper's gloves.",
        "",
        false,
        S::Pass,
        A::Inferno,
        l::INFERNO,
    ),
    ability(
        4,
        "Cat King",
        "Every fourth save in a match brings back a life.",
        "",
        true,
        S::Reaction,
        A::CatKing,
        l::CAT_CROWN,
    ),
    ability(
        4,
        "Kraken",
        "Tentacles grow back during the match, reach further and throw the ball to your striker.",
        "",
        true,
        S::Height,
        A::Kraken,
        l::KRAKEN,
    ),
    ability(
        4,
        "Wormhole",
        "Shots that go into your portal come out in front of their goal, still flying.",
        "",
        true,
        S::Pass,
        A::Wormhole,
        l::WORMHOLE,
    ),
    ability(
        4,
        "Ice Age",
        "Freezing a shot also freezes every opponent near your goal.",
        "",
        true,
        S::Agility,
        A::IceAge,
        l::MAMMOTH,
    ),
];

#[cfg(test)]
pub(crate) fn all_abilities(keeper: bool) -> Vec<Ability> {
    let mine = CARDS.iter().filter(|c| c.keeper == keeper);
    mine.filter_map(|c| c.ability).collect()
}

/// The card an ability comes from.
pub(crate) fn card_of(ability: Ability) -> &'static Upgrade {
    let card = CARDS.iter().find(|c| c.ability == Some(ability));
    card.unwrap_or(&CARDS[0])
}

pub(crate) fn title_of(ability: Ability) -> &'static str {
    card_of(ability).title
}

pub(crate) fn upgrade_apply(p: &mut Player, upgrade: Upgrade) {
    (upgrade.apply)(p);
    p.abilities.extend(upgrade.ability);
    p.cards.push(upgrade);
}

fn roll_quality(luck: &RandGenerator, win_pick: bool) -> u8 {
    let (one, two) = if win_pick { (25, 75) } else { (60, 90) };
    match luck.gen_range(0, 100) {
        n if n < one => 1,
        n if n < two => 2,
        _ => 3,
    }
}

/// A card from what this archetype is good at.
pub(crate) fn is_favoured(role: PlayerRole, card: &Upgrade) -> bool {
    squad::archetype(role).favours.contains(&card.stat)
}

fn roll_cards(luck: &RandGenerator, p: &Player, win_pick: bool) -> Vec<Upgrade> {
    // A finished feat always puts its evolution on the table.
    let mut cards: Vec<Upgrade> = p
        .ready_to_evolve()
        .and_then(|a| CARDS.iter().find(|c| c.ability == Some(a)))
        .copied()
        .into_iter()
        .collect();
    while cards.len() < 3 {
        let mut quality = roll_quality(luck, win_pick);
        loop {
            let pool: Vec<&Upgrade> = CARDS
                .iter()
                .filter(|c| c.quality == quality && c.keeper == p.keeper)
                .filter(|c| c.ability.is_none_or(|a| !p.has(a)))
                .filter(|c| cards.iter().all(|taken| taken.title != c.title))
                .collect();
            let mut own = pool.clone();
            own.retain(|c| is_favoured(p.role, c));
            let pool = if !own.is_empty() && luck.gen_range(0, 100) < OWN_CARD_PERCENT {
                own
            } else {
                pool
            };
            if !pool.is_empty() {
                cards.push(*pool[luck.gen_range(0, pool.len())]);
                break;
            }
            // Nothing new left at this quality: offer one lower. Quality 1 never runs out.
            quality -= 1;
        }
    }
    cards
}

pub(crate) fn upgrade_target(game: &mut Game, target: usize) {
    game.pending_target = Some(target);
    // The same seed deals the same cards to the same place at the same moment.
    let luck = game.seed.stream("cards", game.picks * 5 + target);
    game.picks += 1;
    game.cards = roll_cards(&luck, &game.players[target], game.win_pick);
    game.cue(Cue::Deal);
    game.phase = Phase::ChooseUpgrade;
}

/// On to the next team of the run, starting from the team sheet.
pub(crate) fn next_match(game: &mut Game) {
    game.stage += 1;
    game.win_pick = false;
    game.score = [0, 0];
    game.overtime = false;
    game.winner = None;
    game.stats = Default::default();
    game.last_goal = None;
    for p in &mut game.players {
        gadgets::fill(p);
        p.snowball = 0.0;
        p.blood = 0.0;
        p.record = Default::default();
    }
    teams::line_up(game);
    place_players(&mut game.players);
    game.phase = Phase::TeamSheet;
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
    fn archetypes_are_dealt_mostly_their_own_cards_but_not_only() {
        for a in &squad::ARCHETYPES {
            let mut game = Game::new();
            game.players[0].role = a.role;
            let mut own = 0;
            for _ in 0..400 {
                upgrade_target(&mut game, 0);
                own += game.cards.iter().filter(|c| is_favoured(a.role, c)).count();
            }
            let share = own as f32 / 1200.0;
            assert!((0.50..0.85).contains(&share), "{}: {share}", a.name);
        }
    }

    #[test]
    fn the_next_match_starts_clean_against_the_next_team() {
        let mut game = Game::new();
        let strength = |game: &Game| game.skill[1].attack + game.players[9].stats.dive;
        let before = strength(&game);
        game.score = [3, 1];
        game.overtime = true;
        game.players[0].record.goals = 3;
        game.players[0].run.goals = 3;
        next_match(&mut game);
        assert!(game.stage == 2 && game.score == [0, 0] && !game.overtime);
        assert!(game.phase == Phase::TeamSheet && strength(&game) > before);
        assert!(game.players[0].record.goals == 0 && game.players[0].run.goals == 3);
        assert_eq!(game.players.len(), 10);
    }
}
