//! What players wear. Every upgrade card brings one thing with it, so a player's build
//! shows on their body. Everybody has six places for them. When several cards want the
//! same place the best one shows, unless you pick another on the team sheet.
use crate::pen::{At, Pen};
use crate::upgrades::{Upgrade, card_of};
use crate::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Slot {
    Back,
    Body,
    Face,
    Head,
    Arms,
    Legs,
}

pub(crate) const SLOTS: [(Slot, &str); 6] = [
    (Slot::Head, "Head"),
    (Slot::Face, "Face"),
    (Slot::Body, "Body"),
    (Slot::Back, "Back"),
    (Slot::Arms, "Arms"),
    (Slot::Legs, "Legs"),
];

/// One leg, in body units from the middle of the body.
#[derive(Clone, Copy)]
pub(crate) struct Leg {
    pub(crate) hip: At,
    pub(crate) foot: At,
    /// -1 on the left, 1 on the right.
    pub(crate) side: f32,
}

#[derive(Clone, Copy)]
pub(crate) enum Draw {
    Worn(fn(&Pen)),
    Leg(fn(&Pen, Leg)),
}

#[derive(Clone, Copy)]
pub(crate) struct Cosmetic {
    pub(crate) name: &'static str,
    pub(crate) slot: Slot,
    pub(crate) draw: Draw,
}

/// What shows in one place.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) enum Choice {
    /// The best card, and the newest of equals.
    #[default]
    Best,
    /// This one, counted from their first card.
    Card(usize),
    Nothing,
}

pub(crate) type Outfit = [Choice; 6];

/// The cards behind what a player can wear. Opponents have abilities instead of cards.
fn wardrobe(p: &Player) -> Vec<&Upgrade> {
    if p.side == Side::Home {
        p.cards.iter().collect()
    } else {
        p.abilities.iter().map(|a| card_of(*a)).collect()
    }
}

/// Every card that wants this place, by its position among all cards.
pub(crate) fn options(p: &Player, slot: Slot) -> Vec<usize> {
    let cards = wardrobe(p).into_iter().enumerate();
    cards
        .filter(|(_, c)| c.look.slot == slot)
        .map(|(n, _)| n)
        .collect()
}

pub(crate) fn worn(p: &Player, slot: Slot) -> Option<&Upgrade> {
    let cards = wardrobe(p);
    let best = || {
        let options = options(p, slot);
        options.into_iter().max_by_key(|n| (cards[*n].quality, *n))
    };
    let pick = match p.outfit[slot as usize] {
        Choice::Best => best(),
        Choice::Card(n) if cards.get(n).is_some_and(|c| c.look.slot == slot) => Some(n),
        Choice::Card(_) => best(),
        Choice::Nothing => None,
    };
    pick.map(|n| cards[n])
}

/// Goes to the next thing they own for this place, ending with nothing at all.
pub(crate) fn change(p: &mut Player, slot: Slot) {
    let options = options(p, slot);
    let cards = wardrobe(p);
    let showing = worn(p, slot).and_then(|w| cards.iter().position(|c| std::ptr::eq(*c, w)));
    let at = showing.and_then(|n| options.iter().position(|o| *o == n));
    let next = match at {
        Some(at) => options.get(at + 1),
        None => options.first(),
    };
    let next = next.map_or(Choice::Nothing, |n| Choice::Card(*n));
    p.outfit[slot as usize] = next;
}

fn draw_slots(p: &Player, center: Vec2, radius: f32, behind: bool, slots: &[Slot]) {
    let looks: Vec<fn(&Pen)> = slots
        .iter()
        .filter_map(|slot| match worn(p, *slot)?.look.draw {
            Draw::Worn(draw) => Some(draw),
            Draw::Leg(_) => None,
        })
        .collect();
    if !looks.is_empty() {
        Pen::on(center, radius, behind, |pen| {
            looks.iter().for_each(|draw| draw(pen));
        });
    }
}

/// What hangs behind the body. Call before drawing it.
pub(crate) fn draw_behind(p: &Player, center: Vec2, radius: f32) {
    gadget_art::draw_tentacles(p, center, radius);
    use Slot::*;
    draw_slots(p, center, radius, true, &[Back, Arms, Head, Face, Body]);
}

/// On the shirt, below the face.
pub(crate) fn draw_on_body(p: &Player, center: Vec2, radius: f32) {
    draw_slots(p, center, radius, false, &[Slot::Body]);
}

/// Over the face and round the body. `facing` is false while they show their back.
pub(crate) fn draw_over(p: &Player, center: Vec2, radius: f32, facing: bool) {
    use Slot::*;
    if facing {
        draw_slots(p, center, radius, false, &[Back, Face]);
    }
    draw_slots(p, center, radius, false, &[Head, Arms]);
}

/// A leg with whatever is on it.
pub(crate) fn draw_leg(p: &Player, pen: &Pen, leg: Leg) {
    match worn(p, Slot::Legs).map(|c| c.look.draw) {
        Some(Draw::Leg(draw)) => draw(pen, leg),
        _ => looks::plain_leg(pen, leg),
    }
}

/// Everything there is to wear.
pub(crate) mod looks {
    use super::*;
    use crate::gadget_art::Gear as G;
    use crate::pen::{mix, turned};
    use std::f32::consts::TAU;

    const fn worn(name: &'static str, slot: Slot, draw: fn(&Pen)) -> Cosmetic {
        Cosmetic {
            name,
            slot,
            draw: Draw::Worn(draw),
        }
    }

    const fn legs(name: &'static str, draw: fn(&Pen, Leg)) -> Cosmetic {
        Cosmetic {
            name,
            slot: Slot::Legs,
            draw: Draw::Leg(draw),
        }
    }

    const fn hex(color: u32) -> Color {
        Color::from_hex(color)
    }

    fn clear(color: u32, alpha: f32) -> Color {
        Color {
            a: alpha,
            ..hex(color)
        }
    }

    const INK: Color = hex(0x141d1f);
    const WHITE: Color = hex(0xf4f3ea);
    const GOLD: Color = hex(0xf5c242);
    const STEEL: Color = hex(0xa9b6c0);
    const RED: Color = hex(0xd83a34);

    // Where the eyes are.
    const EYE: At = (0.31, -0.22);
    const BOTH: [f32; 2] = [-1.0, 1.0];

    // ---- Modelled in Sculta

    pub(crate) const RAM_HORNS: Cosmetic = worn("Ram horns", Slot::Head, |pen| pen.wear(G::Ram));
    pub(crate) const WHEELIE_BIN: Cosmetic =
        worn("Wheelie bin", Slot::Head, |pen| pen.wear(G::Bin));
    pub(crate) const BERET: Cosmetic =
        worn("Painter's beret", Slot::Head, |pen| pen.wear(G::Beret));
    pub(crate) const LASER_SIGHT: Cosmetic = worn("Laser sight", Slot::Face, |pen| {
        pen.wear(G::Laser);
        if !pen.behind {
            let glow = 0.25 + 0.15 * (pen.time * 6.0).sin();
            pen.disc(0.72, -0.62, 0.34, clear(0xff2a30, glow));
        }
    });
    pub(crate) const COMET: Cosmetic = worn("Comet", Slot::Head, |pen| pen.wear(G::Comet));
    pub(crate) const METEOR: Cosmetic = worn("Meteor", Slot::Head, |pen| {
        if pen.behind {
            for n in 0..4 {
                let at = n as f32;
                let color = if n % 2 == 0 { 0xff7a1e } else { 0xffc24a };
                pen.flame(-1.0 + at * 0.34, -1.10, 0.36, 0.85, at, hex(color));
            }
        }
        pen.wear(G::Meteor);
    });

    pub(crate) const PERISCOPE: Cosmetic =
        worn("Periscope", Slot::Head, |pen| pen.wear(G::Periscope));
    pub(crate) const TRAFFIC_CONE: Cosmetic =
        worn("Traffic cone", Slot::Head, |pen| pen.wear(G::Cone));
    pub(crate) const CARDBOARD_BOX: Cosmetic =
        worn("Cardboard box", Slot::Head, |pen| pen.wear(G::Box));
    pub(crate) const HONEY_POT: Cosmetic = worn("Honey pot", Slot::Head, |pen| pen.wear(G::Honey));
    pub(crate) const OCTOPUS: Cosmetic = worn("Octopus", Slot::Head, |pen| pen.wear(G::Octopus));
    pub(crate) const KRAKEN: Cosmetic = worn("Kraken", Slot::Head, |pen| pen.wear(G::Kraken));
    pub(crate) const ICE_CROWN: Cosmetic = worn("Ice crown", Slot::Head, |pen| pen.wear(G::Ice));
    pub(crate) const MAMMOTH: Cosmetic =
        worn("Woolly mammoth", Slot::Head, |pen| pen.wear(G::Mammoth));
    pub(crate) const FOGHORN: Cosmetic = worn("Foghorns", Slot::Back, |pen| pen.wear(G::Horn));
    pub(crate) const OVEN_MITTS: Cosmetic =
        worn("Oven mitts", Slot::Arms, |pen| pen.wear(G::Mitts));

    // ---- Legs

    fn limb(pen: &Pen, leg: Leg, color: Color) {
        pen.ribbon(&[leg.hip, leg.foot], 0.33, 0.30, color);
    }

    fn shoe(pen: &Pen, leg: Leg, color: Color, sole: Color) {
        let (x, y) = leg.foot;
        pen.oval(x + leg.side * 0.05, y + 0.07, 0.37, 0.19, 0.0, sole);
        pen.oval(x + leg.side * 0.05, y, 0.35, 0.22, 0.0, color);
    }

    // A point part of the way down the leg.
    fn along(leg: Leg, share: f32) -> At {
        let (a, b) = (leg.hip, leg.foot);
        (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
    }

    pub(crate) fn plain_leg(pen: &Pen, leg: Leg) {
        limb(pen, leg, INK);
        let (x, y) = leg.foot;
        pen.oval_flat(x, y, 0.34, 0.23, 0.0, hex(0xf4efd9));
    }

    pub(crate) const RED_BOOTS: Cosmetic = legs("Red boots", |pen, leg| {
        limb(pen, leg, INK);
        let (x, y) = leg.foot;
        for stud in [-0.18, 0.04, 0.24] {
            pen.disc(x + stud, y + 0.24, 0.06, WHITE);
        }
        shoe(pen, leg, RED, hex(0x8f1f1f));
        pen.ribbon(
            &[(x - 0.12, y - 0.08), (x + 0.14, y + 0.05)],
            0.07,
            0.07,
            WHITE,
        );
    });

    // One very big bare toe.
    pub(crate) const BIG_TOE: Cosmetic = legs("Big toe", |pen, leg| {
        limb(pen, leg, INK);
        let (x, y) = leg.foot;
        let s = leg.side;
        let skin = hex(0xf2b48c);
        pen.oval(x + s * 0.02, y + 0.02, 0.38, 0.24, 0.0, skin);
        for n in 0..3 {
            let n = n as f32;
            pen.oval(x - s * (0.02 + n * 0.13), y + 0.20, 0.08, 0.09, 0.0, skin);
        }
        pen.oval(x + s * 0.32, y + 0.08, 0.25, 0.23, 0.0, skin);
        pen.oval_flat(x + s * 0.38, y + 0.02, 0.13, 0.11, 0.0, hex(0xfff0e4));
        // It has been stubbed before.
        pen.ribbon(
            &[(x + s * 0.12, y - 0.10), (x + s * 0.30, y - 0.04)],
            0.09,
            0.09,
            hex(0xfadfbf),
        );
    });

    pub(crate) const THUNDER_THIGHS: Cosmetic = legs("Thunder thighs", |pen, leg| {
        pen.ribbon(&[leg.hip, along(leg, 0.65)], 0.66, 0.44, hex(0x3b4a8f));
        pen.ribbon(&[along(leg, 0.55), leg.foot], 0.36, 0.30, INK);
        let (x, y) = along(leg, 0.32);
        let flash = 0.5 + 0.5 * (pen.time * 9.0 + leg.side).sin().max(0.0);
        pen.flat(
            &[
                (x + 0.08, y - 0.26),
                (x - 0.13, y + 0.04),
                (x - 0.01, y + 0.04),
                (x - 0.08, y + 0.28),
                (x + 0.15, y - 0.05),
                (x + 0.03, y - 0.05),
            ],
            mix(GOLD, WHITE, flash),
        );
        shoe(pen, leg, hex(0x2b3566), hex(0x171d3a));
    });

    pub(crate) const CURLED_BOOTS: Cosmetic = legs("Curled boots", |pen, leg| {
        limb(pen, leg, INK);
        shoe(pen, leg, hex(0xf08a2c), hex(0x9a4d10));
        let (x, y) = leg.foot;
        let s = leg.side;
        let toe = [
            (x + s * 0.30, y + 0.02),
            (x + s * 0.55, y - 0.04),
            (x + s * 0.60, y - 0.26),
            (x + s * 0.44, y - 0.30),
        ];
        pen.line(&toe, 0.16, 0.07, hex(0xf08a2c));
        pen.disc(x + s * 0.44, y - 0.30, 0.08, GOLD);
    });

    pub(crate) const SLIPPERS: Cosmetic = legs("Velvet slippers", |pen, leg| {
        limb(pen, leg, INK);
        shoe(pen, leg, hex(0x8d3fb0), hex(0x522269));
        let (x, y) = leg.foot;
        pen.star(x + leg.side * 0.10, y - 0.04, 0.12, 5, 0.45, GOLD);
    });

    pub(crate) const MUDDY_KNEES: Cosmetic = legs("Muddy knees", |pen, leg| {
        limb(pen, leg, INK);
        let (x, y) = along(leg, 0.55);
        pen.oval(x, y, 0.23, 0.19, 0.0, hex(0x7a5230));
        pen.disc(x + 0.16 * leg.side, y + 0.18, 0.08, hex(0x7a5230));
        shoe(pen, leg, hex(0x8a6038), hex(0x4b321b));
        pen.disc(leg.foot.0 - 0.10, leg.foot.1 - 0.04, 0.07, hex(0x4f8a3a));
    });

    pub(crate) const RUNNING_SHOES: Cosmetic = legs("Running shoes", |pen, leg| {
        limb(pen, leg, INK);
        shoe(pen, leg, hex(0x36c26a), WHITE);
        let (x, y) = leg.foot;
        let s = leg.side;
        pen.flat(
            &[
                (x + s * 0.02, y - 0.16),
                (x - s * 0.12, y + 0.02),
                (x + s * 0.02, y + 0.00),
                (x - s * 0.02, y + 0.13),
                (x + s * 0.18, y - 0.05),
                (x + s * 0.06, y - 0.04),
            ],
            hex(0xfff06a),
        );
    });

    pub(crate) const SHIN_PADS: Cosmetic = legs("Shin pads", |pen, leg| {
        limb(pen, leg, INK);
        let (x, y) = along(leg, 0.62);
        pen.oval(x, y, 0.22, 0.30, 0.0, hex(0x3f83d6));
        pen.ribbon(&[(x, y - 0.18), (x, y + 0.18)], 0.08, 0.08, WHITE);
        shoe(pen, leg, hex(0xf4efd9), hex(0x6b675a));
    });

    pub(crate) const ODD_SOCKS: Cosmetic = legs("Odd socks", |pen, leg| {
        let (one, two) = if leg.side < 0.0 {
            (hex(0xf0567a), WHITE)
        } else {
            (hex(0x3fb6d9), hex(0xffe066))
        };
        limb(pen, leg, one);
        for share in [0.45, 0.75] {
            let (x, y) = along(leg, share);
            pen.ribbon(&[(x - 0.12, y), (x + 0.12, y)], 0.12, 0.12, two);
        }
        shoe(pen, leg, hex(0xf4efd9), hex(0x6b675a));
    });

    pub(crate) const BALLET_SHOES: Cosmetic = legs("Ballet shoes", |pen, leg| {
        limb(pen, leg, hex(0xf6d6dc));
        let pink = hex(0xf08cae);
        for (from, to) in [(0.40, 0.62), (0.62, 0.84)] {
            let (a, b) = (along(leg, from), along(leg, to));
            pen.ribbon(&[(a.0 - 0.14, a.1), (b.0 + 0.14, b.1)], 0.06, 0.06, pink);
            pen.ribbon(&[(a.0 + 0.14, a.1), (b.0 - 0.14, b.1)], 0.06, 0.06, pink);
        }
        shoe(pen, leg, pink, hex(0xb45478));
    });

    pub(crate) const ROLLER_SKATES: Cosmetic = legs("Roller skates", |pen, leg| {
        limb(pen, leg, INK);
        let (x, y) = leg.foot;
        for wheel in [-0.20, 0.02, 0.24] {
            pen.ball(x + wheel, y + 0.25, 0.10, hex(0xffcf3f));
        }
        shoe(pen, leg, WHITE, hex(0x3fb6d9));
        let (kx, ky) = along(leg, 0.72);
        pen.line(&[(kx, ky - 0.08), (kx, ky + 0.06)], 0.36, 0.38, WHITE);
        pen.ribbon(&[(kx - 0.16, ky), (kx + 0.16, ky)], 0.08, 0.08, RED);
    });

    fn metal_leg(pen: &Pen, leg: Leg, glow: Color) {
        let knee = along(leg, 0.50);
        pen.line(&[leg.hip, knee], 0.24, 0.24, STEEL);
        pen.line(&[knee, leg.foot], 0.34, 0.26, hex(0x7d8b97));
        let off = 0.13 * leg.side;
        let (a, b) = (along(leg, 0.10), along(leg, 0.72));
        pen.line(
            &[(a.0 + off, a.1), (b.0 + off, b.1)],
            0.09,
            0.09,
            hex(0x4b5964),
        );
        pen.ball(knee.0, knee.1, 0.19, hex(0x55636f));
        pen.disc(knee.0, knee.1, 0.10, glow);
        let (x, y) = leg.foot;
        pen.shape(
            &[
                (x - 0.30, y + 0.24),
                (x - 0.24, y - 0.10),
                (x + 0.24, y - 0.10),
                (x + 0.40 * leg.side.max(0.75), y + 0.24),
            ],
            STEEL,
        );
        pen.ribbon(
            &[(x - 0.16, y + 0.10), (x + 0.20, y + 0.10)],
            0.07,
            0.07,
            glow,
        );
    }

    pub(crate) const ROBO_LEG: Cosmetic = legs("Robotic leg", |pen, leg| {
        // Only the one they shoot with.
        if leg.side < 0.0 {
            plain_leg(pen, leg);
        } else {
            metal_leg(pen, leg, hex(0x4de3f0));
        }
    });

    pub(crate) const RAILGUN_LEGS: Cosmetic = legs("Railgun legs", |pen, leg| {
        let beat = 0.5 + 0.5 * (pen.time * 6.0 + leg.side).sin();
        let glow = mix(hex(0xff5ad0), WHITE, beat * 0.6);
        let (a, b) = (along(leg, 0.2), along(leg, 0.9));
        let halo = Color { a: 0.22, ..glow };
        pen.ribbon(&[a, b], 0.62, 0.70, halo);
        metal_leg(pen, leg, glow);
        for share in [0.22, 0.36, 0.64, 0.78] {
            let (x, y) = along(leg, share);
            pen.ribbon(&[(x - 0.18, y), (x + 0.18, y)], 0.06, 0.06, glow);
        }
        // A spark jumps from foot to foot.
        let (x, y) = leg.foot;
        let jump = (pen.time * 23.0).sin() * 0.10;
        let spark = [
            (x, y),
            (x - leg.side * 0.18, y + jump),
            (x - leg.side * 0.36, y - jump),
        ];
        pen.ribbon(&spark, 0.05, 0.02, WHITE);
    });

    // ---- Heads

    pub(crate) const BACKWARDS_CAP: Cosmetic = worn("Backwards cap", Slot::Head, |pen| {
        let blue = hex(0x2f62c9);
        if pen.behind {
            pen.oval(-0.72, -0.62, 0.52, 0.17, -0.35, hex(0x234a99));
            return;
        }
        pen.dome(0.0, -0.46, 0.98, 0.72, blue);
        pen.flat(
            &[(-0.30, -0.47), (-0.22, -0.74), (0.22, -0.74), (0.30, -0.47)],
            hex(0xe8c9a4),
        );
        pen.ribbon(&[(-0.32, -0.50), (0.32, -0.50)], 0.13, 0.13, WHITE);
        pen.disc(0.0, -1.18, 0.09, WHITE);
    });

    pub(crate) const SWEATBAND: Cosmetic = worn("Sweatband", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        pen.band(-0.74, 0.24, WHITE);
        pen.band(-0.66, 0.07, RED);
    });

    pub(crate) const TOP_HAT: Cosmetic = worn("Top hat", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        let felt = hex(0x2a2b36);
        pen.shape(
            &[(-0.60, -0.72), (-0.68, -1.86), (0.68, -1.86), (0.60, -0.72)],
            felt,
        );
        pen.flat(
            &[
                (-0.48, -0.95),
                (-0.55, -1.78),
                (-0.30, -1.80),
                (-0.26, -0.95),
            ],
            hex(0x454757),
        );
        pen.rect(-0.62, -0.98, 1.24, 0.20, RED);
        pen.oval(0.0, -0.70, 1.05, 0.16, 0.0, felt);
    });

    pub(crate) const LIGHTNING_ROD: Cosmetic = worn("Lightning bolt", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        let shine = 0.5 + 0.5 * (pen.time * 8.0).sin();
        pen.shape(
            &[
                (0.14, -1.95),
                (-0.36, -1.32),
                (-0.05, -1.36),
                (-0.16, -0.86),
                (0.34, -1.52),
                (0.04, -1.48),
            ],
            mix(hex(0xffd23c), WHITE, shine * 0.5),
        );
        pen.band(-0.80, 0.14, hex(0x37506e));
    });

    pub(crate) const DEVIL_HORNS: Cosmetic = worn("Devil horns", Slot::Head, |pen| {
        let red = hex(0xe0332c);
        if pen.behind {
            let wag = (pen.time * 5.0).sin() * 0.12;
            let tail = [
                (0.55, 0.60),
                (1.10, 0.86),
                (1.36, 0.46 + wag),
                (1.24, 0.10 + wag),
            ];
            pen.line(&tail, 0.15, 0.09, red);
            pen.star(1.24, 0.00 + wag, 0.24, 3, 0.4, red);
            return;
        }
        for s in BOTH {
            let horn = [
                (s * 0.46, -0.80),
                (s * 0.80, -1.04),
                (s * 0.92, -1.36),
                (s * 0.76, -1.62),
            ];
            pen.line(&horn, 0.34, 0.03, red);
        }
    });

    pub(crate) const BOWLER: Cosmetic = worn("Banker's bowler", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        pen.dome(0.0, -0.68, 0.76, 0.74, hex(0x3a3f4a));
        pen.rect(-0.74, -0.86, 1.48, 0.15, hex(0x1b1e26));
        pen.oval(0.0, -0.66, 1.08, 0.14, 0.0, hex(0x3a3f4a));
        // A coin tossed over and over.
        let toss = (pen.time * 1.6).fract();
        let height = (toss * std::f32::consts::PI).sin() * 0.62;
        let spin = (pen.time * 14.0).cos().abs().max(0.15);
        pen.oval(0.70, -0.96 - height, 0.17 * spin, 0.17, 0.0, GOLD);
    });

    pub(crate) const ACORN_CAP: Cosmetic = worn("Acorn cap", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        let bark = hex(0x8a5a2e);
        pen.line(&[(0.0, -1.15), (0.10, -1.46)], 0.15, 0.11, hex(0x5f3b1b));
        pen.dome(0.0, -0.44, 1.10, 0.80, bark);
        for (x, y) in [
            (-0.70, -0.62),
            (-0.35, -0.62),
            (0.0, -0.62),
            (0.35, -0.62),
            (0.70, -0.62),
            (-0.50, -0.86),
            (-0.17, -0.88),
            (0.17, -0.88),
            (0.50, -0.86),
            (0.0, -1.10),
        ] {
            pen.oval_flat(x, y, 0.13, 0.09, 0.0, hex(0xb07c45));
        }
    });

    pub(crate) const CRASH_HELMET: Cosmetic = worn("Crash helmet", Slot::Head, |pen| {
        if pen.behind {
            pen.oval(0.0, -0.16, 1.16, 1.12, 0.0, hex(0xb8480f));
            return;
        }
        let shell = hex(0xf2661c);
        pen.dome(0.0, -0.44, 1.12, 0.86, shell);
        pen.flat(
            &[(-0.16, -0.46), (-0.13, -1.28), (0.13, -1.28), (0.16, -0.46)],
            WHITE,
        );
        // The visor is up.
        pen.shape(
            &[(-0.90, -0.62), (-0.74, -0.94), (0.74, -0.94), (0.90, -0.62)],
            clear(0x2b3b4c, 0.95),
        );
        pen.flat(
            &[
                (-0.62, -0.70),
                (-0.54, -0.86),
                (-0.10, -0.88),
                (-0.14, -0.70),
            ],
            hex(0x7d9db8),
        );
        pen.line(&[(-0.86, 0.20), (-0.50, 0.44)], 0.09, 0.09, INK);
        pen.line(&[(0.86, 0.20), (0.50, 0.44)], 0.09, 0.09, INK);
    });

    pub(crate) const PROPELLER_CAP: Cosmetic = worn("Propeller cap", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        pen.dome(0.0, -0.52, 0.92, 0.66, RED);
        pen.flat(
            &[(-0.30, -0.53), (-0.20, -1.12), (0.0, -1.17), (0.0, -0.53)],
            hex(0xffd23c),
        );
        pen.flat(
            &[(0.30, -0.53), (0.20, -1.12), (0.0, -1.17), (0.0, -0.53)],
            hex(0x3b82e0),
        );
        pen.line(&[(0.0, -1.16), (0.0, -1.40)], 0.09, 0.09, INK);
        let spin = (pen.time * 16.0).cos();
        for s in BOTH {
            pen.oval(
                s * 0.40 * spin,
                -1.42,
                0.40 * spin.abs().max(0.1),
                0.10,
                0.0,
                GOLD,
            );
        }
        pen.disc(0.0, -1.42, 0.09, RED);
    });

    pub(crate) const SATELLITE_DISH: Cosmetic = worn("Satellite dish", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        pen.line(&[(0.0, -0.92), (0.0, -1.24)], 0.16, 0.12, hex(0x55636f));
        let turn = (pen.time * 1.1).sin() * 0.35 - 0.5;
        let at = |x: f32, y: f32| {
            let p = turned((x, y), turn);
            (p.0, p.1 - 1.42)
        };
        let dish = at(0.0, 0.0);
        pen.oval(dish.0, dish.1, 0.62, 0.30, turn, hex(0xdfe6ea));
        pen.oval_flat(dish.0, dish.1, 0.44, 0.18, turn, hex(0x9fb0bb));
        pen.line(&[dish, at(0.0, -0.44)], 0.07, 0.05, hex(0x55636f));
        let tip = at(0.0, -0.46);
        let on = (pen.time * 3.0).sin() > 0.0;
        pen.ball(tip.0, tip.1, 0.11, if on { RED } else { hex(0x7a2623) });
        pen.band(-0.88, 0.13, hex(0x55636f));
    });

    pub(crate) const GRIDIRON_HELMET: Cosmetic = worn("Gridiron helmet", Slot::Head, |pen| {
        if pen.behind {
            pen.oval(0.0, -0.10, 1.17, 1.14, 0.0, hex(0x1b3a7a));
            return;
        }
        pen.dome(0.0, -0.46, 1.14, 0.84, hex(0x2756b3));
        pen.flat(
            &[(-0.13, -0.48), (-0.10, -1.27), (0.10, -1.27), (0.13, -0.48)],
            WHITE,
        );
        for y in [0.10, 0.34] {
            let bar = [
                (-1.02, y - 0.10),
                (-0.55, y),
                (0.0, y + 0.03),
                (0.55, y),
                (1.02, y - 0.10),
            ];
            pen.line(&bar, 0.09, 0.09, hex(0xc9d2d8));
        }
        pen.line(&[(0.0, 0.10), (0.0, 0.40)], 0.09, 0.09, hex(0xc9d2d8));
    });

    pub(crate) const COFFEE_CUP: Cosmetic = worn("Coffee cup", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        for (x, phase) in [(-0.18, 0.0), (0.14, 1.7)] {
            let rise = (pen.time * 0.8 + phase).fract();
            let steam: Vec<At> = (0..5)
                .map(|i| {
                    let up = i as f32 * 0.13;
                    let sway = (pen.time * 3.0 + up * 8.0 + phase).sin() * 0.07;
                    (x + sway, -1.75 - rise * 0.2 - up)
                })
                .collect();
            pen.ribbon(
                &steam,
                0.10,
                0.03,
                clear(0xffffff, 0.45 * (1.0 - rise * 0.6)),
            );
        }
        pen.ring(0.62, -1.28, 0.20, 0.09, WHITE);
        pen.shape(
            &[(-0.40, -0.84), (-0.54, -1.66), (0.54, -1.66), (0.40, -0.84)],
            WHITE,
        );
        pen.oval(0.0, -1.66, 0.54, 0.13, 0.0, hex(0x5b371c));
        pen.star(0.0, -1.24, 0.19, 5, 0.45, hex(0x9a5b2b));
        pen.oval(0.0, -0.82, 0.66, 0.11, 0.0, WHITE);
    });

    pub(crate) const BIG_BRAIN: Cosmetic = worn("Enormous brain", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        let pink = hex(0xf09ab0);
        let beat = 1.0 + 0.03 * (pen.time * 4.0).sin();
        for (x, y, r) in [
            (-0.72, -0.86, 0.36),
            (0.72, -0.86, 0.36),
            (-0.46, -1.24, 0.40),
            (0.46, -1.24, 0.40),
            (0.0, -1.42, 0.38),
            (-0.26, -0.90, 0.40),
            (0.26, -0.90, 0.40),
        ] {
            pen.oval(x * beat, y * beat, r, r * 0.86, 0.0, pink);
        }
        let groove = hex(0xc0607c);
        for s in BOTH {
            let fold = [
                (s * 0.12, -1.52),
                (s * 0.34, -1.36),
                (s * 0.16, -1.18),
                (s * 0.44, -1.02),
                (s * 0.70, -1.10),
            ];
            pen.ribbon(&fold, 0.06, 0.05, groove);
        }
        pen.ribbon(&[(0.0, -1.78), (0.0, -0.72)], 0.07, 0.07, groove);
        pen.band(-0.68, 0.10, hex(0xd9dee2));
    });

    pub(crate) const AERO_HELMET: Cosmetic = worn("Speed helmet", Slot::Head, |pen| {
        if pen.behind {
            pen.shape(
                &[(-0.40, -1.12), (-1.90, -0.62), (-0.90, -0.16)],
                hex(0x1fa7a0),
            );
            return;
        }
        pen.dome(0.0, -0.42, 1.06, 0.76, hex(0x2fd3c8));
        for x in [-0.42, 0.0, 0.42] {
            pen.flat(
                &[
                    (x - 0.07, -0.62),
                    (x - 0.05, -1.00),
                    (x + 0.05, -1.00),
                    (x + 0.07, -0.62),
                ],
                hex(0x0f5f5c),
            );
        }
        pen.ribbon(&[(-1.0, -0.46), (1.0, -0.46)], 0.10, 0.10, hex(0xf6ff7a));
    });

    pub(crate) const FOX_EARS: Cosmetic = worn("Fox ears and tail", Slot::Head, |pen| {
        let fur = hex(0xe8772c);
        if pen.behind {
            let wag = (pen.time * 3.5).sin() * 0.18;
            let tail = [
                (-0.60, 0.62),
                (-1.16, 0.80),
                (-1.60, 0.46 + wag),
                (-1.62, 0.00 + wag),
            ];
            pen.line(&tail, 0.30, 0.56, fur);
            pen.oval(-1.64, -0.16 + wag, 0.27, 0.32, 0.1, WHITE);
            return;
        }
        for s in BOTH {
            pen.shape(
                &[(s * 0.24, -0.88), (s * 0.80, -1.66), (s * 0.96, -0.46)],
                fur,
            );
            pen.flat(
                &[(s * 0.46, -0.92), (s * 0.75, -1.38), (s * 0.82, -0.68)],
                hex(0x3a2119),
            );
        }
    });

    pub(crate) const CAPTAINS_HAT: Cosmetic = worn("Captain's hat", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        pen.oval(0.0, -1.12, 1.10, 0.38, 0.0, WHITE);
        pen.rect(-0.80, -1.00, 1.60, 0.30, hex(0x18264a));
        pen.ribbon(&[(-0.78, -0.76), (0.78, -0.76)], 0.07, 0.07, GOLD);
        pen.oval(0.0, -0.64, 0.80, 0.15, 0.0, hex(0x0d1220));
        // An anchor on the front.
        pen.line(&[(0.0, -1.22), (0.0, -0.88)], 0.07, 0.07, GOLD);
        pen.line(
            &[(-0.16, -0.98), (-0.08, -0.88), (0.08, -0.88), (0.16, -0.98)],
            0.06,
            0.06,
            GOLD,
        );
        pen.ring(0.0, -1.27, 0.06, 0.04, GOLD);
    });

    fn wild_hair(pen: &Pen, color: Color) {
        for s in BOTH {
            for (x, y, r) in [
                (0.92, -0.62, 0.34),
                (1.14, -0.24, 0.34),
                (1.02, 0.14, 0.28),
                (0.66, -0.92, 0.28),
            ] {
                let sway = (pen.time * 2.0 + y * 4.0).sin() * 0.03;
                pen.oval(s * (x + sway), y, r, r * 0.9, 0.0, color);
            }
        }
    }

    // A conductor's stick, beating time beside them.
    fn baton(pen: &Pen, color: Color) {
        let beat = (pen.time * 5.0).sin() * 0.5;
        let tip = turned((0.10, -0.95), beat);
        pen.line(
            &[(1.42, 0.40), (1.42 + tip.0, 0.40 + tip.1)],
            0.09,
            0.04,
            color,
        );
        pen.ball(1.42, 0.44, 0.19, WHITE);
    }

    pub(crate) const CONDUCTOR: Cosmetic = worn("Conductor's hair", Slot::Head, |pen| {
        if pen.behind {
            wild_hair(pen, hex(0xe4e6ea));
            return;
        }
        let strand = [(-0.70, -0.80), (-0.10, -1.24), (0.62, -0.92)];
        pen.line(&strand, 0.16, 0.05, hex(0xe4e6ea));
        baton(pen, WHITE);
    });

    pub(crate) const PUPPETEER: Cosmetic = worn("Puppet master", Slot::Head, |pen| {
        let swing = (pen.time * 1.7).sin() * 0.14;
        let wood = hex(0xb57a3c);
        if pen.behind {
            wild_hair(pen, hex(0xf2cf63));
            for x in [-1.25, -0.45, 0.45, 1.25] {
                pen.ribbon(
                    &[(x * 0.62 + swing, -2.02), (x, 0.55)],
                    0.035,
                    0.035,
                    clear(0xfff3c4, 0.85),
                );
            }
            return;
        }
        let strand = [(-0.70, -0.80), (-0.10, -1.24), (0.62, -0.92)];
        pen.line(&strand, 0.16, 0.05, hex(0xf2cf63));
        pen.line(
            &[(-0.86 + swing, -2.10), (0.86 + swing, -1.96)],
            0.15,
            0.15,
            wood,
        );
        pen.line(
            &[(-0.10 + swing, -2.32), (0.10 + swing, -1.74)],
            0.15,
            0.15,
            wood,
        );
        for (n, x) in [-1.25_f32, 1.25].into_iter().enumerate() {
            // Two small dancing dolls.
            let hop = (pen.time * 6.0 + n as f32 * 2.0).sin().abs() * 0.10;
            let y = 0.66 - hop;
            pen.line(
                &[(x - 0.12, y + 0.42), (x, y + 0.18), (x + 0.12, y + 0.42)],
                0.07,
                0.07,
                INK,
            );
            pen.oval(x, y + 0.14, 0.13, 0.17, 0.0, RED);
            pen.ball(x, y - 0.10, 0.14, hex(0xf1c9a0));
        }
    });

    pub(crate) const SNOW_HAT: Cosmetic = worn("Bobble hat", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        pen.dome(0.0, -0.58, 0.92, 0.74, hex(0x3b9ad9));
        for x in [-0.50, 0.0, 0.50] {
            pen.star(x, -0.90, 0.13, 6, 0.4, WHITE);
        }
        pen.band(-0.76, 0.26, WHITE);
        pen.ball(0.0, -1.42, 0.26, WHITE);
        falling_snow(pen, 5);
    });

    fn falling_snow(pen: &Pen, flakes: usize) {
        for n in 0..flakes {
            let n = n as f32;
            let fall = (pen.time * 0.45 + n * 0.37).fract();
            let x = -1.2 + (n * 0.618).fract() * 2.4 + (pen.time * 2.0 + n).sin() * 0.10;
            let fade = (fall * 6.0).min((1.0 - fall) * 4.0).min(1.0);
            pen.disc(x, -1.7 + fall * 2.0, 0.06, clear(0xffffff, fade));
        }
    }

    pub(crate) const MOUNTAIN: Cosmetic = worn("Avalanche peak", Slot::Head, |pen| {
        let rock = hex(0x6d8096);
        if pen.behind {
            for (x, h, lean) in [(-0.95, 1.55, -0.45), (0.95, 1.70, 0.45), (0.45, 2.0, 0.10)] {
                pen.shape(
                    &[(x - 0.36, -0.40), (x + lean, -h), (x + 0.36, -0.40)],
                    hex(0x9fd8f0),
                );
            }
            return;
        }
        pen.shape(
            &[
                (-0.94, -0.56),
                (-0.44, -1.36),
                (-0.24, -1.20),
                (0.10, -2.05),
                (0.50, -1.30),
                (0.94, -0.56),
            ],
            rock,
        );
        pen.shape(
            &[
                (-0.18, -1.36),
                (0.10, -2.05),
                (0.42, -1.44),
                (0.24, -1.30),
                (0.10, -1.48),
                (-0.02, -1.26),
            ],
            WHITE,
        );
        pen.flat(
            &[
                (-0.60, -1.10),
                (-0.44, -1.36),
                (-0.24, -1.20),
                (-0.40, -1.02),
            ],
            WHITE,
        );
        for (x, r) in [
            (-0.72, 0.24),
            (-0.32, 0.27),
            (0.12, 0.27),
            (0.54, 0.25),
            (0.84, 0.18),
        ] {
            pen.oval(x, -0.58, r, r * 0.8, 0.0, WHITE);
        }
        falling_snow(pen, 11);
    });

    pub(crate) const MAGNET: Cosmetic = worn("Horseshoe magnet", Slot::Head, |pen| {
        if pen.behind {
            return;
        }
        let bend: Vec<At> = (0..=12)
            .map(|i| {
                let a = TAU * 0.5 * i as f32 / 12.0;
                (a.cos() * 0.46, -1.30 + a.sin() * 0.44)
            })
            .collect();
        pen.line(&bend, 0.30, 0.30, RED);
        for s in BOTH {
            pen.line(&[(s * 0.46, -1.32), (s * 0.46, -1.50)], 0.30, 0.30, RED);
            pen.rect(s * 0.46 - 0.15, -1.86, 0.30, 0.26, hex(0xdfe5e8));
            let pull = (pen.time * 2.0).fract();
            let y = -1.95 - pull * 0.35;
            pen.ribbon(
                &[(s * 0.60, y), (s * 0.46, y - 0.10), (s * 0.32, y)],
                0.05,
                0.05,
                clear(0x8fd0ff, 1.0 - pull),
            );
        }
        pen.band(-0.84, 0.12, INK);
    });

    pub(crate) const BLACK_HOLE: Cosmetic = worn("Pet black hole", Slot::Head, |pen| {
        let (x, y) = (0.0, -1.50);
        let ring = |from: f32, to: f32, r: f32, width: f32, color: Color| {
            let points: Vec<At> = (0..=20)
                .map(|i| {
                    let a = from + (to - from) * i as f32 / 20.0;
                    let p = turned((a.cos() * r, a.sin() * r * 0.32), -0.25);
                    (x + p.0, y + p.1)
                })
                .collect();
            pen.ribbon(&points, width, width, color);
        };
        let (half, whole) = (TAU * 0.5, TAU);
        if pen.behind {
            pen.disc(x, y, 0.92, clear(0x5a2fb0, 0.25));
            ring(half, whole, 1.02, 0.17, hex(0xff8a3c));
            ring(half, whole, 0.80, 0.12, hex(0xffe08a));
            return;
        }
        pen.oval(x, y, 0.56, 0.56, 0.0, hex(0x07060d));
        pen.ring(x, y, 0.56, 0.05, hex(0xffe9b0));
        ring(0.0, half, 1.02, 0.17, hex(0xffa04a));
        ring(0.0, half, 0.80, 0.12, hex(0xfff0b8));
        // Things on their way in.
        for n in 0..7 {
            let n = n as f32;
            let life = (pen.time * 0.5 + n / 7.0).fract();
            let a = n * 2.4 + life * 7.0;
            let r = 1.75 * (1.0 - life);
            let p = turned((a.cos() * r, a.sin() * r * 0.45), -0.25);
            let fade = (life * 5.0).min(1.0);
            pen.disc(x + p.0, y + p.1, 0.07, clear(0xc9b4ff, fade));
        }
    });

    pub(crate) const FLAME_HAIR: Cosmetic = worn("Hair on fire", Slot::Head, |pen| {
        let rows: &[(f32, f32, f32)] = &[
            (-0.62, 0.50, 0.70),
            (-0.22, 0.56, 0.95),
            (0.22, 0.56, 1.02),
            (0.62, 0.50, 0.74),
        ];
        for (n, (x, w, h)) in rows.iter().enumerate() {
            let base = -0.62 - (1.0 - x * x) * 0.16;
            if pen.behind {
                pen.flame(*x, base, w + 0.18, h + 0.20, n as f32, hex(0xd8341c));
            } else {
                pen.flame(*x, base, *w, *h * 0.86, n as f32, hex(0xff8a24));
                pen.flame(*x, base, w * 0.6, h * 0.5, n as f32 + 0.5, hex(0xffdd55));
            }
        }
    });

    pub(crate) const INFERNO: Cosmetic = worn("Walking inferno", Slot::Head, |pen| {
        if pen.behind {
            for n in 0..11 {
                let a = TAU * (0.5 + n as f32 / 20.0);
                let (x, y) = (a.cos() * 1.02, a.sin() * 0.86);
                let tall = 0.75 + 0.35 * (1.0 - x.abs());
                pen.flame(x, y + 0.22, 0.62, tall + 0.30, n as f32, hex(0xb81a1a));
                pen.flame(x, y + 0.22, 0.46, tall, n as f32 + 0.3, hex(0xff6a1a));
            }
            return;
        }
        for (n, x) in [-0.60_f32, -0.20, 0.20, 0.60].into_iter().enumerate() {
            let base = -0.60 - (1.0 - x * x) * 0.16;
            pen.flame(x, base, 0.52, 1.15, n as f32, hex(0xff8a24));
            pen.flame(x, base, 0.34, 0.76, n as f32 + 0.5, hex(0xffe066));
            pen.flame(x, base, 0.18, 0.40, n as f32 + 0.9, WHITE);
        }
        // Lava shows through cracks in the skin.
        let heat = mix(
            hex(0xff5a1a),
            hex(0xffe066),
            0.5 + 0.5 * (pen.time * 4.0).sin(),
        );
        for s in BOTH {
            let crack = [
                (s * 0.94, 0.02),
                (s * 0.72, 0.18),
                (s * 0.80, 0.38),
                (s * 0.58, 0.62),
            ];
            pen.line(&crack, 0.09, 0.03, heat);
        }
        for n in 0..6 {
            let life = (pen.time * 0.9 + n as f32 * 0.29).fract();
            let x = (n as f32 * 1.7).sin() * 0.9;
            pen.disc(x, -1.2 - life * 1.1, 0.05, clear(0xffc04a, 1.0 - life));
        }
    });

    fn cat(pen: &Pen, fur: Color, inside: Color) {
        if pen.behind {
            let wag = (pen.time * 2.6).sin() * 0.22;
            let tail = [
                (0.58, 0.66),
                (1.14, 0.84),
                (1.42, 0.42),
                (1.30 + wag, -0.10),
                (1.50 + wag, -0.42),
            ];
            pen.line(&tail, 0.22, 0.18, fur);
            return;
        }
        for s in BOTH {
            pen.shape(
                &[(s * 0.16, -0.96), (s * 0.66, -1.52), (s * 0.94, -0.50)],
                fur,
            );
            pen.flat(
                &[(s * 0.38, -0.98), (s * 0.63, -1.30), (s * 0.80, -0.70)],
                inside,
            );
            for (y, tilt) in [(0.02, -0.08), (0.14, 0.02), (0.26, 0.12)] {
                pen.ribbon(
                    &[(s * 0.48, y), (s * 1.10, y + tilt)],
                    0.04,
                    0.02,
                    clear(0xffffff, 0.9),
                );
            }
        }
        pen.flat(&[(-0.09, 0.02), (0.09, 0.02), (0.0, 0.13)], hex(0xf07a92));
    }

    pub(crate) const CAT_EARS: Cosmetic = worn("Cat ears and tail", Slot::Head, |pen| {
        cat(pen, hex(0x4a4d5c), hex(0xf0a0b4));
    });

    pub(crate) const CAT_CROWN: Cosmetic = worn("Cat king's crown", Slot::Head, |pen| {
        cat(pen, hex(0xe7a93a), hex(0xfff0c0));
        // Nine small spirits, one for each life.
        for n in 0..9 {
            let a = pen.time * 0.9 + TAU * n as f32 / 9.0;
            if (a.sin() < 0.0) != pen.behind {
                continue;
            }
            let (x, y) = (a.cos() * 1.75, 0.10 + a.sin() * 0.55);
            let ghost = clear(0xaef2ff, 0.85);
            pen.disc(x, y, 0.13, ghost);
            for s in BOTH {
                pen.flat(
                    &[
                        (x + s * 0.03, y - 0.10),
                        (x + s * 0.12, y - 0.24),
                        (x + s * 0.13, y - 0.04),
                    ],
                    ghost,
                );
            }
        }
        if pen.behind {
            return;
        }
        pen.shape(
            &[
                (-0.42, -0.94),
                (-0.50, -1.50),
                (-0.22, -1.24),
                (0.0, -1.66),
                (0.22, -1.24),
                (0.50, -1.50),
                (0.42, -0.94),
            ],
            GOLD,
        );
        pen.ball(0.0, -1.10, 0.11, RED);
        for s in BOTH {
            pen.ball(s * 0.28, -1.08, 0.07, hex(0x3fb6d9));
        }
    });

    // ---- Faces

    fn round_glasses(pen: &Pen, r: f32, rim: Color, glass: Color) {
        for s in BOTH {
            pen.disc(s * EYE.0, EYE.1, r, glass);
            pen.ring(s * EYE.0, EYE.1, r, 0.07, rim);
        }
        pen.ribbon(
            &[(-0.10, EYE.1 - 0.02), (0.10, EYE.1 - 0.02)],
            0.07,
            0.07,
            rim,
        );
    }

    pub(crate) const GLASSES: Cosmetic = worn("Reading glasses", Slot::Face, |pen| {
        if !pen.behind {
            round_glasses(pen, 0.27, hex(0x26384a), clear(0xcfeaff, 0.25));
        }
    });

    pub(crate) const SHADES: Cosmetic = worn("Sunglasses", Slot::Face, |pen| {
        if pen.behind {
            return;
        }
        pen.line(&[(-0.94, -0.36), (0.94, -0.36)], 0.08, 0.08, INK);
        for s in BOTH {
            pen.shape(
                &[
                    (s * 0.06, -0.40),
                    (s * 0.66, -0.40),
                    (s * 0.60, -0.06),
                    (s * 0.34, 0.02),
                    (s * 0.12, -0.06),
                ],
                hex(0x12161c),
            );
            pen.flat(
                &[
                    (s * 0.33 - 0.17, -0.34),
                    (s * 0.33 + 0.02, -0.34),
                    (s * 0.33 - 0.12, -0.10),
                ],
                clear(0x9fd0f0, 0.7),
            );
        }
    });

    pub(crate) const MONOCLE: Cosmetic = worn("Monocle", Slot::Face, |pen| {
        if pen.behind {
            return;
        }
        pen.disc(EYE.0, EYE.1, 0.29, clear(0xdff2ff, 0.28));
        pen.ring(EYE.0, EYE.1, 0.29, 0.08, GOLD);
        let chain = [(0.56, -0.06), (0.74, 0.22), (0.72, 0.52), (0.52, 0.72)];
        pen.ribbon(&chain, 0.04, 0.04, GOLD);
        // One raised eyebrow.
        pen.line(
            &[(0.10, -0.60), (0.34, -0.72), (0.56, -0.60)],
            0.09,
            0.05,
            hex(0x3a2a1c),
        );
    });

    pub(crate) const GOGGLES: Cosmetic = worn("Swimming goggles", Slot::Face, |pen| {
        if pen.behind {
            return;
        }
        pen.line(&[(-0.97, -0.22), (0.97, -0.22)], 0.13, 0.13, hex(0x1f3d8f));
        for s in BOTH {
            pen.oval(s * 0.32, -0.22, 0.31, 0.25, 0.0, hex(0x2f62c9));
            pen.oval_flat(s * 0.32, -0.22, 0.24, 0.18, 0.0, clear(0xaee9ff, 0.85));
            pen.disc(s * 0.32, -0.20, 0.09, INK);
        }
    });

    pub(crate) const PLASTER: Cosmetic = worn("Sticking plaster", Slot::Face, |pen| {
        if pen.behind {
            return;
        }
        let skin = hex(0xf0c49a);
        for tilt in [0.35, -0.95] {
            let end = turned((0.27, 0.0), tilt);
            pen.line(
                &[(0.60 - end.0, 0.10 - end.1), (0.60 + end.0, 0.10 + end.1)],
                0.17,
                0.17,
                skin,
            );
        }
        for (x, y) in [(-0.04, -0.04), (0.04, -0.04), (-0.04, 0.05), (0.04, 0.05)] {
            pen.disc(0.60 + x, 0.10 + y, 0.02, hex(0xb0784a));
        }
    });

    pub(crate) const BUBBLE_GUM: Cosmetic = worn("Bubble gum", Slot::Face, |pen| {
        if pen.behind {
            return;
        }
        let blow = (pen.time * 0.45).fract();
        let r = if blow < 0.85 {
            0.10 + 0.34 * blow
        } else {
            0.08
        };
        let x = 0.24 + r * 0.8;
        pen.oval(x, 0.12, r, r, 0.0, clear(0xff86b8, 0.95));
        pen.disc(x - r * 0.34, 0.12 - r * 0.34, r * 0.20, WHITE);
    });

    pub(crate) const SCOPE_EYE: Cosmetic = worn("Scope eye", Slot::Face, |pen| {
        if pen.behind {
            return;
        }
        pen.shape(
            &[
                (0.02, -0.66),
                (0.72, -0.64),
                (0.96, -0.16),
                (0.70, 0.16),
                (0.10, 0.08),
            ],
            hex(0x5c6b78),
        );
        pen.ball(EYE.0 + 0.04, EYE.1, 0.27, hex(0x26303a));
        let beat = 0.6 + 0.4 * (pen.time * 4.0).sin();
        pen.disc(
            EYE.0 + 0.04,
            EYE.1,
            0.17,
            mix(hex(0x7a1212), hex(0xff3b30), beat),
        );
        pen.ribbon(&[(0.35, -0.38), (0.35, -0.06)], 0.03, 0.03, WHITE);
        pen.ribbon(&[(0.19, -0.22), (0.51, -0.22)], 0.03, 0.03, WHITE);
        for (x, y) in [(0.66, -0.50), (0.80, -0.14), (0.62, 0.04)] {
            pen.disc(x, y, 0.05, hex(0xc9d4dc));
        }
    });

    // Wisps that trail away from a ghost.
    fn wisps(pen: &Pen, color: Color) {
        for n in 0..5 {
            let x = -0.84 + n as f32 * 0.42;
            let sway = |d: f32| (pen.time * 3.0 + n as f32 * 1.3 + d * 3.0).sin() * 0.16 * d;
            let trail: Vec<At> = (0..6)
                .map(|i| {
                    let d = i as f32 / 5.0;
                    (x + sway(d), 0.42 + d * (1.05 - x.abs() * 0.35))
                })
                .collect();
            pen.ribbon(&trail, 0.44, 0.02, color);
        }
    }

    fn half_mask(pen: &Pen, color: Color) {
        pen.shape(
            &[
                (-0.02, -0.72),
                (-0.60, -0.66),
                (-0.92, -0.26),
                (-0.80, 0.16),
                (-0.44, 0.34),
                (-0.24, 0.08),
                (-0.04, -0.02),
            ],
            color,
        );
        pen.oval_flat(-EYE.0, EYE.1, 0.20, 0.14, 0.25, hex(0x1a1428));
        pen.disc(-EYE.0 + 0.02, EYE.1, 0.07, hex(0x9ff6ff));
    }

    pub(crate) const PHANTOM_MASK: Cosmetic = worn("Phantom mask", Slot::Face, |pen| {
        if pen.behind {
            wisps(pen, clear(0xbfe4ff, 0.55));
        } else {
            half_mask(pen, WHITE);
        }
    });

    pub(crate) const MIRROR_MASK: Cosmetic = worn("Shattered mirror", Slot::Face, |pen| {
        for n in 0..8 {
            let a = pen.time * 0.7 + TAU * n as f32 / 8.0;
            if (a.sin() < 0.0) != pen.behind {
                continue;
            }
            let (x, y) = (a.cos() * 1.72, -0.10 + a.sin() * 0.50);
            let turn = a * 2.0 + n as f32;
            let size = 0.24 + 0.08 * (n as f32 * 2.1).sin();
            let corner = |px: f32, py: f32| {
                let p = turned((px * size, py * size), turn);
                (x + p.0, y + p.1)
            };
            let glint = 0.5 + 0.5 * (pen.time * 5.0 + n as f32 * 1.9).sin();
            pen.shape(
                &[
                    corner(-0.8, -0.7),
                    corner(0.6, -1.0),
                    corner(0.9, 0.5),
                    corner(-0.3, 1.0),
                ],
                mix(hex(0x86c5e6), WHITE, glint),
            );
        }
        if pen.behind {
            wisps(pen, clear(0xd6c4ff, 0.6));
            return;
        }
        half_mask(pen, hex(0xc4e4f4));
        pen.ribbon(
            &[(-0.62, -0.60), (-0.40, -0.40), (-0.52, 0.04), (-0.34, 0.24)],
            0.035,
            0.035,
            hex(0x54788c),
        );
    });

    // ---- Backs

    pub(crate) const WATER_TANK: Cosmetic = worn("Water tank", Slot::Back, |pen| {
        if !pen.behind {
            pen.line(
                &[(0.86, -0.50), (0.76, 0.02), (0.40, 0.18)],
                0.09,
                0.07,
                hex(0x2f86c9),
            );
            return;
        }
        for s in BOTH {
            pen.oval(s * 0.86, -0.36, 0.30, 0.66, 0.0, hex(0x3fa9e0));
            pen.oval_flat(s * 0.86 - 0.10, -0.46, 0.07, 0.34, 0.0, hex(0xbfe9ff));
            pen.rect(s * 0.86 - 0.12, -1.16, 0.24, 0.16, STEEL);
        }
    });

    pub(crate) const GLASS_CANNONS: Cosmetic = worn("Glass cannons", Slot::Back, |pen| {
        for s in BOTH {
            if pen.behind {
                pen.line(
                    &[(s * 0.62, -0.30), (s * 1.10, -0.96)],
                    0.30,
                    0.30,
                    hex(0x4c6472),
                );
                continue;
            }
            let (a, b) = ((s * 0.88, -0.78), (s * 1.56, -1.34));
            pen.line(&[a, b], 0.46, 0.54, clear(0x9fe6f2, 1.0));
            pen.ribbon(&[(a.0, a.1 - 0.08), (b.0, b.1 - 0.10)], 0.08, 0.08, WHITE);
            pen.oval(
                b.0 + s * 0.10,
                b.1 - 0.08,
                0.14,
                0.27,
                s * 0.85,
                hex(0x24505e),
            );
            // Already cracked.
            pen.ribbon(
                &[(s * 1.10, -1.20), (s * 1.20, -1.04), (s * 1.14, -0.92)],
                0.03,
                0.03,
                hex(0x3b7f90),
            );
        }
    });

    pub(crate) const JETPACK: Cosmetic = worn("Jetpack", Slot::Back, |pen| {
        if !pen.behind {
            for s in BOTH {
                pen.ribbon(
                    &[(s * 0.60, -0.62), (s * 0.80, 0.42)],
                    0.11,
                    0.11,
                    hex(0x5a3a22),
                );
            }
            return;
        }
        for (n, s) in BOTH.into_iter().enumerate() {
            let x = s * 1.02;
            let thrust = 0.60 + 0.16 * (pen.time * 21.0 + n as f32).sin();
            pen.flat(
                &[(x - 0.20, 0.62), (x + 0.20, 0.62), (x, 0.62 + thrust)],
                hex(0xff7a1c),
            );
            pen.flat(
                &[
                    (x - 0.11, 0.62),
                    (x + 0.11, 0.62),
                    (x, 0.62 + thrust * 0.62),
                ],
                hex(0xffe27a),
            );
            pen.shape(
                &[
                    (x - 0.16, 0.40),
                    (x + 0.16, 0.40),
                    (x + 0.24, 0.64),
                    (x - 0.24, 0.64),
                ],
                hex(0x3c464f),
            );
            pen.oval(x, -0.10, 0.30, 0.62, 0.0, hex(0xd8443a));
            pen.oval_flat(x - 0.10, -0.24, 0.07, 0.30, 0.0, hex(0xffb0a4));
            pen.shape(&[(x - 0.20, -0.62), (x, -1.02), (x + 0.20, -0.62)], WHITE);
        }
    });

    fn clock(pen: &Pen, r: f32, face: Color, frame: Color) {
        let y = -0.42;
        pen.ball(0.0, y, r, frame);
        pen.disc(0.0, y, r * 0.88, face);
        for n in 0..12 {
            let (dx, dy) = turned((0.0, -1.0), TAU * n as f32 / 12.0);
            let near = if n % 3 == 0 { 0.70 } else { 0.77 };
            pen.ribbon(
                &[
                    (dx * r * near, y + dy * r * near),
                    (dx * r * 0.84, y + dy * r * 0.84),
                ],
                0.06,
                0.06,
                INK,
            );
        }
    }

    // The hands reach past the body, so the time can be read.
    fn clock_hand(pen: &Pen, speed: f32, length: f32, color: Color) {
        let (dx, dy) = turned((0.0, -1.0), pen.time * speed);
        pen.ribbon(
            &[(0.0, -0.42), (dx * length, -0.42 + dy * length)],
            0.09,
            0.04,
            color,
        );
    }

    pub(crate) const CLOCK: Cosmetic = worn("Pocket watch", Slot::Back, |pen| {
        if pen.behind {
            pen.ring(0.0, -2.12, 0.16, 0.09, GOLD);
            clock(pen, 1.52, hex(0xf6f0dc), GOLD);
            clock_hand(pen, 0.9, 1.30, INK);
            clock_hand(pen, 0.15, 1.10, RED);
        }
    });

    pub(crate) const FROZEN_CLOCK: Cosmetic = worn("Frozen time", Slot::Back, |pen| {
        let ice = hex(0x9fe4ff);
        if pen.behind {
            for n in 0..13 {
                let a = TAU * (0.44 + 0.62 * n as f32 / 12.0);
                let long = if n % 2 == 0 { 2.25 } else { 1.85 };
                let (x, y) = (a.cos(), a.sin());
                let side = (-y * 0.17, x * 0.17);
                pen.shape(
                    &[
                        (x * 1.2 + side.0, -0.42 + y * 1.2 + side.1),
                        (x * long, -0.42 + y * long),
                        (x * 1.2 - side.0, -0.42 + y * 1.2 - side.1),
                    ],
                    if n % 2 == 0 { ice } else { hex(0x5cb8e8) },
                );
            }
            clock(pen, 1.52, hex(0xd9f4ff), hex(0x3f8fc4));
            // Stuck, and trembling.
            let shake = (pen.time * 30.0).sin() * 0.03;
            for (angle, length, color) in [(0.7, 1.30, INK), (-0.6, 1.10, hex(0x1f5f94))] {
                let (dx, dy) = turned((0.0, -1.0), angle + shake);
                pen.ribbon(
                    &[(0.0, -0.42), (dx * length, -0.42 + dy * length)],
                    0.09,
                    0.04,
                    color,
                );
            }
            return;
        }
        // Icicles on the brow.
        for (x, long) in [
            (-0.62, 0.20),
            (-0.36, 0.30),
            (-0.10, 0.18),
            (0.18, 0.32),
            (0.46, 0.22),
        ] {
            pen.shape(
                &[(x - 0.12, -0.80), (x + 0.14, -0.80), (x, -0.76 + long)],
                ice,
            );
        }
        pen.band(-0.92, 0.17, WHITE);
    });

    fn cape(pen: &Pen, color: Color, lining: Color, bottom: f32) {
        let sway = |x: f32| (pen.time * 3.2 + x * 2.0).sin() * 0.09;
        let mut points = vec![(-0.62, -0.55), (0.62, -0.55)];
        for i in 0..=6 {
            let x = 1.36 - i as f32 * 2.72 / 6.0;
            let scallop = if i % 2 == 0 { 0.0 } else { -0.14 };
            points.push((x + sway(x), bottom + scallop + sway(x + 1.0)));
        }
        pen.shape(&points, color);
        for x in [-0.70, 0.0, 0.70] {
            pen.ribbon(
                &[(x * 0.6, 0.0), (x * 1.25 + sway(x), bottom - 0.20)],
                0.05,
                0.10,
                lining,
            );
        }
    }

    pub(crate) const HERO_CAPE: Cosmetic = worn("Hero's cape", Slot::Back, |pen| {
        if pen.behind {
            cape(pen, hex(0xd8322e), hex(0x971d1d), 1.45);
            return;
        }
        for s in BOTH {
            pen.line(
                &[(s * 0.88, -0.36), (s * 0.40, 0.16)],
                0.13,
                0.10,
                hex(0xd8322e),
            );
        }
        pen.ball(0.0, 0.20, 0.13, GOLD);
    });

    pub(crate) const GOLDEN_CAPE: Cosmetic = worn("Golden cape and laurels", Slot::Back, |pen| {
        if pen.behind {
            let turn = pen.time * 0.4;
            for n in 0..10 {
                let a = turn + TAU * n as f32 / 10.0;
                let ray = |r: f32, off: f32| ((a + off).cos() * r, -0.3 + (a + off).sin() * r);
                pen.flat(
                    &[ray(0.8, 0.0), ray(2.05, -0.10), ray(2.05, 0.10)],
                    clear(0xffe08a, 0.35),
                );
            }
            cape(pen, hex(0xf2b92e), hex(0xb87b12), 1.60);
            return;
        }
        for s in BOTH {
            pen.line(
                &[(s * 0.88, -0.36), (s * 0.40, 0.16)],
                0.15,
                0.11,
                hex(0xf2b92e),
            );
            for n in 0..5 {
                let a = -2.55 + n as f32 * 0.27;
                let (x, y) = (-a.cos() * s * 1.02, a.sin() * 1.02);
                pen.oval(
                    x,
                    y,
                    0.20,
                    0.09,
                    s * (0.95 - n as f32 * 0.22),
                    hex(0x58b04a),
                );
            }
        }
        pen.star(0.0, 0.20, 0.21, 5, 0.45, WHITE);
    });

    // One feathered wing, its feathers spread from the shoulder.
    fn wing(pen: &Pen, s: f32, lift: f32, size: f32, feathers: usize, colors: [Color; 2]) {
        for n in 0..feathers {
            let share = n as f32 / (feathers - 1) as f32;
            let angle = 0.55 - share * 1.75 - lift;
            let long = size * (0.78 + 0.42 * (share * 2.6).sin());
            let (x, y) = (angle.cos(), angle.sin());
            let start = (s * 0.52, -0.10);
            let middle = (
                start.0 + s * x * long * 0.55,
                start.1 + y * long * 0.55 - 0.06,
            );
            let end = (start.0 + s * x * long, start.1 + y * long);
            let color = if n % 2 == 0 { colors[0] } else { colors[1] };
            pen.line(&[start, middle, end], 0.26, 0.10, color);
        }
    }

    pub(crate) const WINGS: Cosmetic = worn("Wings", Slot::Back, |pen| {
        if pen.behind {
            let flap = (pen.time * 5.0).sin() * 0.20;
            for s in BOTH {
                wing(pen, s, flap, 1.45, 7, [WHITE, hex(0xcfdbe6)]);
            }
        }
    });

    pub(crate) const ARCHANGEL_WINGS: Cosmetic = worn("Archangel wings", Slot::Back, |pen| {
        let hover = (pen.time * 2.0).sin() * 0.06;
        if !pen.behind {
            let halo: Vec<At> = (0..=24)
                .map(|i| {
                    let a = TAU * i as f32 / 24.0;
                    (a.cos() * 0.62, -1.50 + hover + a.sin() * 0.17)
                })
                .collect();
            pen.line(&halo, 0.11, 0.11, hex(0xffe27a));
            return;
        }
        for (n, r) in [2.2, 1.8].into_iter().enumerate() {
            pen.disc(0.0, -0.3, r, clear(0xffe9a8, 0.10 + 0.05 * n as f32));
        }
        let flap = (pen.time * 4.0).sin() * 0.17;
        for s in BOTH {
            wing(pen, s, 0.62 + flap, 2.05, 9, [hex(0xfff6d8), hex(0xf2c14e)]);
            wing(
                pen,
                s,
                -0.42 - flap * 0.6,
                1.40,
                6,
                [hex(0xfff6d8), hex(0xe0a832)],
            );
        }
    });

    fn fangs(pen: &Pen) {
        pen.ribbon(
            &[(-0.26, 0.02), (0.0, 0.08), (0.26, 0.02)],
            0.05,
            0.05,
            hex(0x5a1018),
        );
        for s in BOTH {
            pen.shape(
                &[(s * 0.08, 0.06), (s * 0.20, 0.04), (s * 0.15, 0.25)],
                WHITE,
            );
        }
    }

    fn high_collar(pen: &Pen, outside: Color, lining: Color) {
        for s in BOTH {
            pen.shape(
                &[
                    (s * 0.20, 0.10),
                    (s * 0.66, -0.92),
                    (s * 1.42, -1.34),
                    (s * 1.16, 0.34),
                ],
                outside,
            );
            pen.flat(
                &[
                    (s * 0.50, 0.0),
                    (s * 0.78, -0.76),
                    (s * 1.26, -1.08),
                    (s * 1.02, 0.20),
                ],
                lining,
            );
        }
    }

    pub(crate) const VAMPIRE_CAPE: Cosmetic = worn("Vampire cape and fangs", Slot::Back, |pen| {
        if pen.behind {
            cape(pen, hex(0x231a2c), hex(0x8f1220), 1.40);
            high_collar(pen, hex(0x231a2c), hex(0xb5162a));
        } else {
            fangs(pen);
        }
    });

    pub(crate) const BAT_WINGS: Cosmetic = worn("The Count's wings", Slot::Back, |pen| {
        if !pen.behind {
            fangs(pen);
            for s in BOTH {
                let glow = 0.7 + 0.3 * (pen.time * 5.0).sin();
                pen.disc(s * EYE.0, EYE.1, 0.12, clear(0xff2436, glow));
            }
            // Bats circle overhead.
            for n in 0..3 {
                let a = pen.time * 1.8 + TAU * n as f32 / 3.0;
                let (x, y) = (a.cos() * 1.35, -1.50 + a.sin() * 0.30);
                let flap = (pen.time * 16.0 + n as f32).sin() * 0.12;
                pen.flat(
                    &[
                        (x - 0.32, y - 0.10 - flap),
                        (x - 0.10, y - 0.05),
                        (x, y - 0.12),
                        (x + 0.10, y - 0.05),
                        (x + 0.32, y - 0.10 - flap),
                        (x, y + 0.12),
                    ],
                    hex(0x2b1a33),
                );
            }
            return;
        }
        let flap = (pen.time * 4.5).sin() * 0.22;
        for s in BOTH {
            let tip = (s * 2.25, -1.30 - flap);
            let bone = hex(0x3a2140);
            let skin = hex(0x9c1730);
            let (a, b, c) = (
                (s * 2.10, 0.10 - flap * 0.5),
                (s * 1.55, 0.52 - flap * 0.3),
                (s * 0.95, 0.72),
            );
            let shoulder = (s * 0.50, -0.40);
            let elbow = (s * 1.20, -1.30 - flap * 0.6);
            for (from, to) in [(tip, a), (a, b), (b, c)] {
                let dip = ((from.0 + to.0) * 0.46, (from.1 + to.1) * 0.5 - 0.16);
                pen.shape(&[shoulder, elbow, from, dip, to], skin);
            }
            pen.line(&[shoulder, elbow, tip], 0.17, 0.06, bone);
            for end in [a, b, c] {
                pen.line(&[elbow, end], 0.08, 0.04, bone);
            }
        }
        high_collar(pen, hex(0x231a2c), GOLD);
    });

    pub(crate) const GRASSHOPPER: Cosmetic =
        worn("Grasshopper legs", Slot::Back, |pen| pen.wear(G::Hopper));
    pub(crate) const PORTAL_FRAME: Cosmetic =
        worn("Portal frame", Slot::Back, |pen| pen.wear(G::Portal));
    pub(crate) const WORMHOLE: Cosmetic = worn("Wormhole", Slot::Back, |pen| pen.wear(G::Wormhole));

    // ---- Bodies. The shirt number goes on top of these.

    pub(crate) const SHIRT_AND_TIE: Cosmetic = worn("Shirt and tie", Slot::Body, |pen| {
        if pen.behind {
            return;
        }
        for s in BOTH {
            pen.shape(
                &[
                    (0.0, 0.16),
                    (s * 0.52, 0.02),
                    (s * 0.66, 0.24),
                    (s * 0.24, 0.42),
                ],
                WHITE,
            );
        }
        pen.shape(
            &[
                (-0.10, 0.20),
                (0.10, 0.20),
                (0.17, 0.78),
                (0.0, 0.97),
                (-0.17, 0.78),
            ],
            hex(0x7fb0ff),
        );
    });

    pub(crate) const LIFTING_BELT: Cosmetic = worn("Lifting belt", Slot::Body, |pen| {
        if pen.behind {
            return;
        }
        pen.band(0.58, 0.28, hex(0x8a4b22));
        pen.rect(-0.20, 0.64, 0.40, 0.27, GOLD);
        pen.flat(
            &[(-0.10, 0.71), (0.10, 0.71), (0.10, 0.84), (-0.10, 0.84)],
            hex(0x8a4b22),
        );
    });

    pub(crate) const BRICKS: Cosmetic = worn("Brick wall", Slot::Body, |pen| {
        if pen.behind {
            return;
        }
        let (red, mortar) = (hex(0xb5523a), hex(0xd9cdbb));
        for row in 0..4 {
            let y = 0.10 + row as f32 * 0.21;
            let half = (1.0_f32 - (y + 0.10) * (y + 0.10)).max(0.02).sqrt() + 0.10;
            pen.rect(-half, y, half * 2.0, 0.21, mortar);
            let shift = if row % 2 == 0 { 0.0 } else { 0.21 };
            let mut x = -half - shift;
            while x < half {
                let (a, b) = (x.max(-half) + 0.02, (x + 0.42).min(half) - 0.02);
                if b > a {
                    pen.flat(
                        &[(a, y + 0.02), (b, y + 0.02), (b, y + 0.19), (a, y + 0.19)],
                        red,
                    );
                }
                x += 0.42;
            }
        }
    });

    pub(crate) const STOPWATCH: Cosmetic = worn("Stopwatch", Slot::Body, |pen| {
        if pen.behind {
            return;
        }
        for s in BOTH {
            pen.ribbon(&[(s * 0.62, -0.02), (0.60, 0.36)], 0.07, 0.07, RED);
        }
        pen.rect(0.53, 0.28, 0.14, 0.12, STEEL);
        pen.ball(0.60, 0.62, 0.30, STEEL);
        pen.disc(0.60, 0.62, 0.23, hex(0x2c3a45));
        let (dx, dy) = turned((0.0, -0.19), pen.time * 6.0);
        pen.ribbon(&[(0.60, 0.62), (0.60 + dx, 0.62 + dy)], 0.06, 0.04, GOLD);
    });

    pub(crate) const YARN_SCARF: Cosmetic = worn("Endless scarf", Slot::Body, |pen| {
        let wool = hex(0xd9437a);
        if pen.behind {
            let end: Vec<At> = (0..7)
                .map(|i| {
                    let d = i as f32 / 6.0;
                    let wave = (pen.time * 3.0 - d * 4.0).sin() * 0.16 * d;
                    (-0.72 - d * 1.05, 0.12 + d * 0.22 + wave)
                })
                .collect();
            pen.line(&end, 0.26, 0.30, wool);
            for (x, y) in end.iter().skip(1).step_by(2) {
                pen.ribbon(&[(*x, y - 0.12), (*x, y + 0.12)], 0.08, 0.08, hex(0xffd0e0));
            }
            pen.ball(1.18, 0.72, 0.30, wool);
            return;
        }
        pen.band(0.02, 0.24, wool);
        for x in [-0.62, -0.20, 0.22, 0.64] {
            pen.ribbon(&[(x, 0.10), (x + 0.05, 0.27)], 0.08, 0.08, hex(0xffd0e0));
        }
    });

    pub(crate) const CACTUS: Cosmetic = worn("Cactus skin", Slot::Body, |pen| {
        if pen.behind {
            for n in 0..22 {
                let a = TAU * n as f32 / 22.0;
                let (x, y) = (a.cos(), a.sin());
                pen.line(
                    &[(x * 0.90, y * 0.90), (x * 1.30, y * 1.30)],
                    0.08,
                    0.02,
                    hex(0xe9f2c4),
                );
            }
            pen.oval(0.0, 0.0, 1.07, 1.07, 0.0, hex(0x3f9a4b));
            return;
        }
        for x in [-0.72, -0.40, 0.40, 0.72] {
            let half = (0.98_f32 - x * x).sqrt();
            pen.ribbon(
                &[(x, 0.06), (x * 1.04, half * 0.5), (x * 0.95, half * 0.9)],
                0.10,
                0.06,
                hex(0x3f9a4b),
            );
        }
        // It is in flower.
        for n in 0..6 {
            let p = turned((0.0, -0.17), TAU * n as f32 / 6.0);
            pen.oval(0.42 + p.0, -1.00 + p.1, 0.12, 0.12, 0.0, hex(0xff6fa8));
        }
        pen.disc(0.42, -1.00, 0.10, hex(0xffe066));
    });

    pub(crate) const BULLSEYE: Cosmetic = worn("Bullseye", Slot::Body, |pen| {
        if pen.behind {
            pen.oval(0.0, 0.0, 1.20, 1.20, 0.0, WHITE);
            pen.oval_flat(0.0, 0.0, 1.10, 1.10, 0.0, RED);
            return;
        }
        pen.oval(0.0, 0.48, 0.50, 0.46, 0.0, WHITE);
        pen.oval_flat(0.0, 0.48, 0.40, 0.37, 0.0, RED);
        // Somebody already hit it.
        pen.line(&[(0.92, -0.62), (0.62, -0.36)], 0.07, 0.05, hex(0x8a5a2e));
        for (dx, dy) in [(0.0, 0.0), (0.09, -0.08)] {
            pen.line(
                &[
                    (0.86 + dx, -0.74 + dy),
                    (0.92 + dx, -0.62 + dy),
                    (1.06 + dx, -0.60 + dy),
                ],
                0.05,
                0.05,
                WHITE,
            );
        }
    });

    // ---- Arms

    fn glove(pen: &Pen, s: f32, y: f32, size: f32, color: Color) {
        let x = s * 1.22;
        for (dx, dy) in [(0.02, -0.26), (0.16, -0.18), (0.24, -0.04)] {
            pen.oval(
                x + s * dx * size,
                y + dy * size,
                0.12 * size,
                0.16 * size,
                s * 0.4,
                color,
            );
        }
        pen.oval(
            x - s * 0.16 * size,
            y - 0.10 * size,
            0.10 * size,
            0.15 * size,
            -s * 0.7,
            color,
        );
        pen.oval(x, y + 0.04 * size, 0.24 * size, 0.23 * size, 0.0, color);
    }

    // Hands sway a little, out of step with each other.
    fn sway(pen: &Pen, s: f32) -> f32 {
        (pen.time * 3.0 + s).sin() * 0.05
    }

    pub(crate) const GLOVES: Cosmetic = worn("Keeper gloves", Slot::Arms, |pen| {
        if pen.behind {
            return;
        }
        for s in BOTH {
            let y = 0.20 + sway(pen, s);
            glove(pen, s, y, 1.15, hex(0xff9d2e));
            pen.disc(s * 1.22, y + 0.05, 0.13, WHITE);
        }
    });

    pub(crate) const FOAM_FINGER: Cosmetic = worn("Foam finger", Slot::Arms, |pen| {
        if pen.behind {
            return;
        }
        let wave = (pen.time * 4.0).sin() * 0.22;
        let at = |x: f32, y: f32| {
            let p = turned((x, y), 0.25 + wave);
            (1.20 + p.0, 0.44 + p.1)
        };
        let foam = hex(0x3b82e0);
        pen.line(&[at(0.0, -0.30), at(0.0, -1.10)], 0.30, 0.26, foam);
        pen.shape(
            &[
                at(-0.32, 0.16),
                at(-0.36, -0.42),
                at(0.36, -0.42),
                at(0.32, 0.16),
            ],
            foam,
        );
        pen.ribbon(&[at(0.0, -0.32), at(0.0, -0.02)], 0.10, 0.10, WHITE);
        pen.ribbon(&[at(-0.10, -0.24), at(0.0, -0.33)], 0.08, 0.08, WHITE);
    });

    pub(crate) const BASEBALL_GLOVE: Cosmetic = worn("Baseball glove", Slot::Arms, |pen| {
        if pen.behind {
            return;
        }
        let y = 0.16 + sway(pen, 1.0);
        glove(pen, -1.0, y, 1.75, hex(0xa3622d));
        pen.oval_flat(-1.18, y + 0.06, 0.24, 0.24, 0.0, hex(0x7a4419));
        pen.ball(1.24, y - 0.14, 0.21, WHITE);
        pen.ribbon(
            &[(1.14, y - 0.26), (1.20, y - 0.14), (1.14, y - 0.02)],
            0.03,
            0.03,
            RED,
        );
        pen.ribbon(
            &[(1.34, y - 0.26), (1.28, y - 0.14), (1.34, y - 0.02)],
            0.03,
            0.03,
            RED,
        );
    });

    fn boxing_glove(pen: &Pen, x: f32, y: f32, s: f32, color: Color) {
        pen.rect(x - 0.17, y + 0.20, 0.34, 0.20, WHITE);
        pen.oval(x - s * 0.24, y + 0.02, 0.15, 0.20, s * 0.5, color);
        pen.ball(x, y, 0.33, color);
    }

    pub(crate) const BOXING_GLOVES: Cosmetic = worn("Boxing gloves", Slot::Arms, |pen| {
        if pen.behind {
            return;
        }
        for s in BOTH {
            let jab = (pen.time * 3.4 + s).sin().max(0.0) * 0.16;
            boxing_glove(pen, s * (1.18 + jab), 0.10 - jab, s, RED);
        }
    });

    pub(crate) const SPRING_GLOVES: Cosmetic = worn("Spring gloves", Slot::Arms, |pen| {
        for s in BOTH {
            let out = 0.30 + 0.24 * (pen.time * 3.0 + s).sin().max(0.0);
            if pen.behind {
                let coil: Vec<At> = (0..9)
                    .map(|i| {
                        let d = i as f32 / 8.0;
                        let zig = if i % 2 == 0 { 0.14 } else { -0.14 };
                        (s * (0.80 + d * (0.36 + out)), 0.20 - d * 0.10 + zig)
                    })
                    .collect();
                pen.line(&coil, 0.07, 0.07, STEEL);
            } else {
                boxing_glove(pen, s * (1.26 + out), 0.06, s, hex(0x37b36a));
            }
        }
    });

    fn stone_fist(pen: &Pen, x: f32, y: f32, s: f32, rock: Color, cracks: Color) {
        for (n, dy) in [-0.24, -0.02, 0.20].into_iter().enumerate() {
            let out = 0.26 - (n as f32 - 1.0).abs() * 0.04;
            pen.oval(x + s * out, y + dy, 0.17, 0.14, 0.0, rock);
        }
        pen.shape(
            &[
                (x - 0.34, y - 0.20),
                (x - 0.12, y - 0.40),
                (x + 0.24, y - 0.34),
                (x + 0.34, y + 0.06),
                (x + 0.16, y + 0.36),
                (x - 0.24, y + 0.32),
            ],
            rock,
        );
        pen.ribbon(
            &[
                (x - 0.16, y - 0.26),
                (x - 0.02, y - 0.06),
                (x - 0.14, y + 0.10),
                (x + 0.04, y + 0.26),
            ],
            0.05,
            0.03,
            cracks,
        );
    }

    pub(crate) const STONE_FISTS: Cosmetic = worn("Stone fists", Slot::Arms, |pen| {
        if pen.behind {
            return;
        }
        for s in BOTH {
            let bob = (pen.time * 2.2 + s * 1.2).sin() * 0.10;
            stone_fist(pen, s * 1.42, 0.02 + bob, s, hex(0x8c8f97), hex(0x4c4f58));
        }
    });

    pub(crate) const CHAOS_FISTS: Cosmetic = worn("Fists of chaos", Slot::Arms, |pen| {
        let glow = mix(
            hex(0xff3bd4),
            hex(0x59f0ff),
            0.5 + 0.5 * (pen.time * 5.0).sin(),
        );
        // Two balls that cannot decide where to be.
        for n in 0..2 {
            let a = pen.time * 3.6 + n as f32 * TAU * 0.5;
            if (a.sin() < 0.0) != pen.behind {
                continue;
            }
            for echo in (0..4).rev() {
                let a = a - echo as f32 * 0.17;
                let (x, y) = (a.cos() * 1.80, a.sin() * 0.62 - 0.40);
                if echo > 0 {
                    pen.disc(x, y, 0.22, Color { a: 0.16, ..glow });
                } else {
                    pen.ball(x, y, 0.23, WHITE);
                    pen.star(x, y, 0.11, 5, 0.6, INK);
                }
            }
        }
        if pen.behind {
            return;
        }
        for s in BOTH {
            let bob = (pen.time * 2.2 + s * 1.2).sin() * 0.12;
            pen.disc(s * 1.46, 0.02 + bob, 0.58, Color { a: 0.20, ..glow });
            stone_fist(pen, s * 1.46, 0.02 + bob, s, hex(0x3c3650), glow);
        }
    });

    fn blade(pen: &Pen) {
        for s in BOTH {
            pen.line(
                &[(s * 0.88, 0.16), (s * 0.80, 0.74)],
                0.15,
                0.15,
                hex(0x4b4f55),
            );
        }
        pen.shape(
            &[
                (-1.32, 0.72),
                (1.32, 0.72),
                (1.44, 1.16),
                (1.30, 1.26),
                (-1.30, 1.26),
                (-1.44, 1.16),
            ],
            hex(0xf5b91f),
        );
        for n in 0..5 {
            let x = -1.10 + n as f32 * 0.50;
            pen.flat(
                &[
                    (x, 0.76),
                    (x + 0.20, 0.76),
                    (x + 0.04, 1.08),
                    (x - 0.16, 1.08),
                ],
                hex(0x24262a),
            );
        }
        pen.ribbon(&[(-1.34, 1.19), (1.34, 1.19)], 0.10, 0.10, STEEL);
    }

    pub(crate) const DOZER_BLADE: Cosmetic = worn("Bulldozer blade", Slot::Arms, |pen| {
        if !pen.behind {
            blade(pen);
        }
    });

    pub(crate) const WRECKING_BALL: Cosmetic = worn("Wrecking ball", Slot::Arms, |pen| {
        let a = pen.time * 2.6;
        let (x, y) = (a.cos() * 1.95, a.sin() * 0.62 - 0.52);
        if (a.sin() < 0.0) == pen.behind {
            for n in 1..7 {
                let d = n as f32 / 7.0;
                pen.ring(x * d, -0.90 + (y + 0.90) * d, 0.07, 0.05, STEEL);
            }
            pen.ball(x, y, 0.46, hex(0x3d434b));
            for n in 0..6 {
                let p = turned((0.50, 0.0), TAU * n as f32 / 6.0 + a);
                pen.star(x + p.0, y + p.1, 0.13, 3, 0.4, STEEL);
            }
        }
        if !pen.behind {
            pen.dome(0.0, -0.56, 0.94, 0.62, hex(0xf5b91f));
            pen.rect(-0.12, -1.26, 0.24, 0.64, hex(0xffd45c));
            pen.ribbon(&[(-1.05, -0.56), (1.05, -0.56)], 0.14, 0.14, hex(0xd99a10));
            blade(pen);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrades::CARDS;

    #[test]
    fn every_card_has_its_own_look_and_all_places_are_used() {
        for (n, card) in CARDS.iter().enumerate() {
            let others = &CARDS[..n];
            assert!(
                others.iter().all(|o| o.look.name != card.look.name),
                "{} is worn twice",
                card.look.name
            );
            assert_eq!(
                card.look.slot == Slot::Legs,
                matches!(card.look.draw, Draw::Leg(_))
            );
        }
        for (slot, name) in SLOTS {
            assert!(
                CARDS.iter().any(|c| c.look.slot == slot),
                "nothing on {name}"
            );
        }
        // What an ability grows into takes the place of the old look.
        for card in CARDS.iter().filter(|c| c.quality == 3) {
            let next = abilities::evolution(card.ability.unwrap()).unwrap().into;
            assert_eq!(card_of(next).look.slot, card.look.slot, "{}", card.title);
        }
    }

    #[test]
    fn the_best_look_shows_until_another_is_chosen() {
        let mut game = Game::new();
        let card = |title: &str| *CARDS.iter().find(|c| c.title == title).unwrap();
        let p = &mut game.players[0];
        for title in ["Second Wind", "Nutmeg", "Street Smarts"] {
            upgrades::upgrade_apply(p, card(title));
        }
        let head = |p: &Player| worn(p, Slot::Head).map(|c| c.title);
        assert_eq!(head(p), Some("Nutmeg"));
        change(p, Slot::Head);
        assert_eq!(head(p), Some("Street Smarts"));
        change(p, Slot::Head);
        assert_eq!(head(p), None);
        change(p, Slot::Head);
        assert_eq!(head(p), Some("Second Wind"));
        assert!(worn(p, Slot::Back).is_none());
    }
}
