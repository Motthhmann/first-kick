use super::*;
use macroquad::rand::gen_range;

pub(super) fn upgrade_apply(p: &mut Player, u: Upgrade) {
    let s = &mut p.stats;
    match u.stat {
        UpgradeStat::Shot => s.shot = (s.shot + 1.).min(10.),
        UpgradeStat::Dribble => s.dribble = (s.dribble + 1.).min(10.),
        UpgradeStat::Pass => s.pass = (s.pass + 1.).min(10.),
        UpgradeStat::Tackle => s.tackle = (s.tackle + 1.).min(10.),
        UpgradeStat::Physique => s.physique = (s.physique + 1.).min(10.),
        UpgradeStat::Speed => s.speed = (s.speed + 1.).min(10.),
        UpgradeStat::Stamina => {
            s.stamina = (s.stamina + 1.).min(10.);
            p.stamina_now = 100.;
        }
        UpgradeStat::Vision => s.vision = (s.vision + 1.).min(10.),
        UpgradeStat::Iq => s.iq = (s.iq + 1.).min(10.),
        UpgradeStat::Composure => s.composure = (s.composure + 1.).min(10.),
        UpgradeStat::Dive => s.dive = (s.dive + 1.).min(10.),
        UpgradeStat::Hands => s.hands = (s.hands + 1.).min(10.),
        UpgradeStat::Height => s.height = (s.height + 1.).min(10.),
        UpgradeStat::Agility => s.agility = (s.agility + 1.).min(10.),
        UpgradeStat::Reaction => s.reaction = (s.reaction + 1.).min(10.),
    }
    match u.effect {
        UpgradeEffect::ShotPower => p.shot_power += 0.13,
        UpgradeEffect::ShotCurve => p.shot_curve += 0.035,
        UpgradeEffect::PassSpeed => p.pass_speed += 0.12,
        UpgradeEffect::PassCurve => p.pass_curve += 0.04,
        UpgradeEffect::CloseControl => p.control += 8.,
        UpgradeEffect::Retention => p.retention += 0.16,
        UpgradeEffect::TackleReach => p.tackle_reach += 9.,
        UpgradeEffect::TackleBonus => p.tackle_bonus += 0.18,
        UpgradeEffect::Sprint => p.stats.speed = (p.stats.speed + 0.4).min(10.),
        UpgradeEffect::Recovery => p.recovery += 0.25,
        UpgradeEffect::Awareness => p.stats.vision = (p.stats.vision + 0.4).min(10.),
        UpgradeEffect::Composure => p.stats.composure = (p.stats.composure + 0.4).min(10.),
        UpgradeEffect::KeeperDive => p.stats.dive = (p.stats.dive + 0.4).min(10.),
        UpgradeEffect::KeeperHands => p.stats.hands = (p.stats.hands + 0.4).min(10.),
        UpgradeEffect::KeeperOutlet => p.pass_speed += 0.12,
        UpgradeEffect::KeeperSweep => p.control += 8.,
        UpgradeEffect::KeeperReach => p.stats.height = (p.stats.height + 0.4).min(10.),
        UpgradeEffect::KeeperAgility => p.stats.agility = (p.stats.agility + 0.4).min(10.),
        UpgradeEffect::KeeperRead => p.stats.vision = (p.stats.vision + 0.4).min(10.),
        UpgradeEffect::KeeperReaction => p.stats.reaction = (p.stats.reaction + 0.4).min(10.),
    }
    p.upgrade_marks.push(u.stat);
}

fn field_cards() -> Vec<Upgrade> {
    use UpgradeEffect::*;
    use UpgradeStat::*;
    vec![
        Upgrade {
            title: "Driven Finish",
            detail: "+1 Shot · more shot power.",
            stat: Shot,
            effect: ShotPower,
        },
        Upgrade {
            title: "Bending Finish",
            detail: "+1 Shot · wide shots curl toward goal.",
            stat: Shot,
            effect: ShotCurve,
        },
        Upgrade {
            title: "Velvet Touch",
            detail: "+1 Dribble · pressure builds slower.",
            stat: Dribble,
            effect: CloseControl,
        },
        Upgrade {
            title: "Body Feint",
            detail: "+1 Dribble · bigger pressure bar.",
            stat: Dribble,
            effect: Retention,
        },
        Upgrade {
            title: "One-touch Pass",
            detail: "+1 Pass · faster passes.",
            stat: Pass,
            effect: PassSpeed,
        },
        Upgrade {
            title: "Threaded Ball",
            detail: "+1 Pass · passes bend toward the receiver.",
            stat: Pass,
            effect: PassCurve,
        },
        Upgrade {
            title: "Slide Tackle",
            detail: "+1 Tackle · press from further away.",
            stat: Tackle,
            effect: TackleReach,
        },
        Upgrade {
            title: "Clean Challenge",
            detail: "+1 Tackle · bigger tackle zone.",
            stat: Tackle,
            effect: TackleBonus,
        },
        Upgrade {
            title: "Power Base",
            detail: "+1 Physique · bigger pressure bar.",
            stat: Physique,
            effect: Retention,
        },
        Upgrade {
            title: "Shoulder Charge",
            detail: "+1 Physique · fill pressure faster.",
            stat: Physique,
            effect: TackleBonus,
        },
        Upgrade {
            title: "Quickstep",
            detail: "+1 Speed · extra burst speed.",
            stat: Speed,
            effect: Sprint,
        },
        Upgrade {
            title: "Long Stride",
            detail: "+1 Speed · restore stamina faster.",
            stat: Speed,
            effect: Recovery,
        },
        Upgrade {
            title: "Deep Tank",
            detail: "+1 Stamina · sprint bar refills faster.",
            stat: Stamina,
            effect: Recovery,
        },
        Upgrade {
            title: "Easy Breathing",
            detail: "+1 Stamina · a little extra speed.",
            stat: Stamina,
            effect: Sprint,
        },
        Upgrade {
            title: "Head Up",
            detail: "+1 Vision · more reliable aimed passes.",
            stat: Vision,
            effect: Awareness,
        },
        Upgrade {
            title: "Wide Scan",
            detail: "+1 Vision · curve passes toward allies.",
            stat: Vision,
            effect: PassCurve,
        },
        Upgrade {
            title: "Field General",
            detail: "+1 IQ · improve your field awareness.",
            stat: Iq,
            effect: Awareness,
        },
        Upgrade {
            title: "Quick Decision",
            detail: "+1 IQ · cleaner first touch.",
            stat: Iq,
            effect: CloseControl,
        },
        Upgrade {
            title: "Ice in Veins",
            detail: "+1 Composure · cleaner, harder shots.",
            stat: UpgradeStat::Composure,
            effect: UpgradeEffect::Composure,
        },
        Upgrade {
            title: "Big Moment",
            detail: "+1 Composure · bigger pressure bar.",
            stat: UpgradeStat::Composure,
            effect: Retention,
        },
    ]
}

fn keeper_cards() -> Vec<Upgrade> {
    use UpgradeEffect::*;
    use UpgradeStat::*;
    vec![
        Upgrade {
            title: "Full-stretch Dive",
            detail: "+1 Dive · reach across more of goal.",
            stat: Dive,
            effect: KeeperDive,
        },
        Upgrade {
            title: "Quick Set",
            detail: "+1 Dive · recover faster between saves.",
            stat: Dive,
            effect: KeeperAgility,
        },
        Upgrade {
            title: "Safe Hands",
            detail: "+1 Hands · hold onto more shots.",
            stat: Hands,
            effect: KeeperHands,
        },
        Upgrade {
            title: "Strong Wrists",
            detail: "+1 Hands · push shots farther away.",
            stat: Hands,
            effect: KeeperDive,
        },
        Upgrade {
            title: "Fast Outlet",
            detail: "+1 Pass · distribute the ball faster.",
            stat: Pass,
            effect: KeeperOutlet,
        },
        Upgrade {
            title: "Long Distribution",
            detail: "+1 Pass · start counters with a driven pass.",
            stat: Pass,
            effect: KeeperOutlet,
        },
        Upgrade {
            title: "Keeper Sweep",
            detail: "+1 Tackle · claim loose balls sooner.",
            stat: Tackle,
            effect: KeeperSweep,
        },
        Upgrade {
            title: "Brave Claim",
            detail: "+1 Tackle · stronger in crowded saves.",
            stat: Tackle,
            effect: KeeperHands,
        },
        Upgrade {
            title: "Tall Frame",
            detail: "+1 Height · cover more of goal.",
            stat: Height,
            effect: KeeperReach,
        },
        Upgrade {
            title: "Wide Wingspan",
            detail: "+1 Height · increase save reach.",
            stat: Height,
            effect: KeeperDive,
        },
        Upgrade {
            title: "Agile Feet",
            detail: "+1 Agility · move across goal faster.",
            stat: Agility,
            effect: KeeperAgility,
        },
        Upgrade {
            title: "Spring Loaded",
            detail: "+1 Agility · sharpen your first step.",
            stat: Agility,
            effect: KeeperDive,
        },
        Upgrade {
            title: "Keeper's Tank",
            detail: "+1 Stamina · restore after a dive.",
            stat: Stamina,
            effect: Recovery,
        },
        Upgrade {
            title: "Steady Rhythm",
            detail: "+1 Stamina · quicker recovery.",
            stat: Stamina,
            effect: KeeperAgility,
        },
        Upgrade {
            title: "Read the Runner",
            detail: "+1 Vision · track attackers off the ball.",
            stat: Vision,
            effect: KeeperRead,
        },
        Upgrade {
            title: "Early Warning",
            detail: "+1 Vision · read crosses sooner.",
            stat: Vision,
            effect: KeeperReaction,
        },
        Upgrade {
            title: "Sweeper Keeper",
            detail: "+1 IQ · claim through balls early.",
            stat: Iq,
            effect: KeeperSweep,
        },
        Upgrade {
            title: "Better Angles",
            detail: "+1 IQ · take smarter goal positions.",
            stat: Iq,
            effect: KeeperRead,
        },
        Upgrade {
            title: "Lightning Reflexes",
            detail: "+1 Reaction · react faster to shots.",
            stat: Reaction,
            effect: KeeperReaction,
        },
        Upgrade {
            title: "Second Save",
            detail: "+1 Reaction · recover after a deflection.",
            stat: Reaction,
            effect: KeeperAgility,
        },
    ]
}

fn roll_cards(keeper: bool) -> Vec<Upgrade> {
    let mut pool = if keeper {
        keeper_cards()
    } else {
        field_cards()
    };
    let mut cards = Vec::new();
    for _ in 0..3 {
        let i = gen_range(0, pool.len());
        cards.push(pool.swap_remove(i));
    }
    cards
}

pub(super) fn upgrade_target(game: &mut Game, hotkey: usize) {
    if !(1..=5).contains(&hotkey) {
        return;
    }
    let target = hotkey - 1;
    game.pending_target = Some(target);
    game.cards = roll_cards(game.players[target].keeper);
    game.phase = Phase::ChooseUpgrade;
}
