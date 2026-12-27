//! More to wear, drawn with the same pen as `cosmetics`. One entry for each of the newer
//! cards, in the order of the card table.
use crate::cosmetics::looks::*;
use crate::cosmetics::{Cosmetic, Slot};
use crate::gadget_art::Gear as G;
use crate::pen::{At, Pen, mix, turned};
use macroquad::prelude::Color;
use std::f32::consts::{PI, TAU};

// ---- Parts that several of them use

fn front(pen: &Pen, draw: impl FnOnce(&Pen)) {
    if !pen.behind {
        draw(pen);
    }
}

/// A number or a letter made of strokes, on a grid three wide and five high.
fn strokes(pen: &Pen, x: f32, y: f32, size: f32, points: &[At], color: Color) {
    let at: Vec<At> = points
        .iter()
        .map(|p| (x + (p.0 - 1.0) * size, y + (p.1 - 2.0) * size))
        .collect();
    pen.ribbon(&at, size * 0.62, size * 0.62, color);
}

/// Stripes round the shirt, below the face.
fn hoops(pen: &Pen, colors: &[Color]) {
    let high = 0.72 / colors.len() as f32;
    for (n, color) in colors.iter().enumerate() {
        pen.band(0.18 + high * n as f32, high, *color);
    }
}

/// A ribbon round the neck with something on it.
fn neck(pen: &Pen, color: Color, long: f32) {
    for s in BOTH {
        pen.line(&[(s * 0.66, 0.12), (0.0, long)], 0.09, 0.09, color);
    }
}

fn scarf(pen: &Pen, color: Color, stripe: Color) {
    if pen.behind {
        let blow = (pen.time * 3.6).sin() * 0.14;
        pen.line(
            &[(0.4, 0.2), (1.05, 0.10 + blow), (1.55, 0.26 - blow)],
            0.34,
            0.30,
            color,
        );
        pen.ribbon(&[(1.34, 0.02), (1.38, 0.36)], 0.10, 0.10, stripe);
        return;
    }
    pen.band(0.20, 0.26, color);
    for x in [-0.62, -0.22, 0.20, 0.60] {
        pen.ribbon(&[(x, 0.28), (x + 0.03, 0.50)], 0.11, 0.11, stripe);
    }
}

/// A soft round ear on top of the head.
fn ear(pen: &Pen, s: f32, tall: f32, fur: Color, inside: Color) {
    let twitch = ((pen.time * 1.7 + s).sin().max(0.93) - 0.93) * s;
    let tip = (s * 0.78 + twitch, -0.96 - tall);
    pen.shape(&[(s * 0.26, -0.86), tip, (s * 0.92, -0.42)], fur);
    pen.flat(
        &[
            (s * 0.42, -0.86),
            (tip.0 - s * 0.03, tip.1 + 0.18),
            (s * 0.78, -0.62),
        ],
        inside,
    );
}

/// Little flames that rise from a point.
fn embers(pen: &Pen, x: f32, y: f32, size: f32, colors: &[u32]) {
    for (n, color) in colors.iter().enumerate() {
        let share = 1.0 - n as f32 / colors.len() as f32;
        pen.flame(
            x,
            y,
            0.42 * size * share,
            0.95 * size * share,
            x * 3.0 + n as f32,
            hex(*color),
        );
    }
}

fn glow(pen: &Pen, x: f32, y: f32, r: f32, color: u32) {
    for n in 1..4 {
        pen.disc(x, y, r * n as f32 / 3.0, clear(color, 0.13));
    }
}

/// Something round that is lit from inside, floating up and down beside them.
fn orbit(pen: &Pen, speed: f32, r: f32, count: usize, draw: impl Fn(f32, f32, usize)) {
    for n in 0..count {
        let a = pen.time * speed + TAU * n as f32 / count as f32;
        let (x, y) = (a.cos() * r, a.sin() * r * 0.36 - 0.1);
        // Half the way round it is behind them.
        if (a.sin() < 0.0) == pen.behind {
            draw(x, y, n);
        }
    }
}

// ---- Quality 1

pub(crate) const NUMBER_NINE: Cosmetic = worn("Number nine", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.disc(0.0, 0.52, 0.34, RED);
        let nine = [
            (2.0, 1.0),
            (1.0, 2.0),
            (0.0, 1.0),
            (1.0, 0.0),
            (2.0, 1.0),
            (2.0, 3.0),
            (1.0, 4.0),
        ];
        strokes(pen, 0.0, 0.53, 0.105, &nine, WHITE);
    })
});

pub(crate) const HAMMOCK_SOCKS: Cosmetic = worn("Hammock", Slot::Back, |pen| {
    if pen.behind {
        let swing = (pen.time * 1.6).sin() * 0.10;
        for s in BOTH {
            pen.line(
                &[(s * 1.72, -1.15), (s * 1.72, 1.25)],
                0.13,
                0.15,
                hex(0x7a4a26),
            );
        }
        let net: Vec<At> = (0..=10)
            .map(|i| {
                let x = i as f32 / 5.0 - 1.0;
                (x * 1.70, -0.95 + (1.0 - x * x) * (1.35 + swing))
            })
            .collect();
        pen.line(&net, 0.34, 0.34, hex(0xf2c14e));
        pen.ribbon(&net, 0.08, 0.08, hex(0xd8583a));
    }
});

pub(crate) const SNORKEL: Cosmetic = worn("Snorkel", Slot::Face, |pen| {
    front(pen, |pen| {
        let tube = [(0.10, 0.20), (0.62, 0.22), (0.98, -0.10), (1.02, -1.35)];
        pen.line(&tube, 0.14, 0.14, hex(0x2f9fd8));
        pen.line(&[(1.02, -1.18), (1.02, -1.36)], 0.17, 0.17, hex(0xff7a2e));
        let rise = (pen.time * 0.7).fract();
        pen.disc(
            1.02 + rise * 0.1,
            -1.45 - rise * 0.5,
            0.06 + rise * 0.05,
            clear(0xd8f2ff, 0.8 - 0.7 * rise),
        );
    })
});

pub(crate) const BLACK_BOOK: Cosmetic = worn("Little black book", Slot::Arms, |pen| {
    front(pen, |pen| {
        let y = 0.24 + sway(pen, 1.0);
        glove(pen, 1.0, y, 0.85, hex(0xf2c49b));
        pen.rect(0.94, y - 0.52, 0.54, 0.66, hex(0x23252e));
        pen.rect(1.02, y - 0.46, 0.40, 0.54, hex(0xf6efdd));
        for n in 0..4 {
            let line = y - 0.36 + n as f32 * 0.12;
            pen.ribbon(&[(1.07, line), (1.34, line)], 0.03, 0.03, hex(0x8a8f9c));
        }
        pen.ribbon(&[(1.40, y - 0.50), (1.40, y + 0.22)], 0.05, 0.05, RED);
    })
});

pub(crate) const CHALKY_BOOTS: Cosmetic = legs("Chalky boots", |pen, leg| {
    limb(pen, leg, INK);
    shoe(pen, leg, hex(0x35536e), hex(0x22384c));
    let (x, y) = leg.foot;
    pen.oval_flat(x + leg.side * 0.05, y + 0.10, 0.37, 0.12, 0.0, WHITE);
    let puff = (pen.time * 2.2 + leg.side).fract();
    pen.disc(
        x - leg.side * 0.2 * puff,
        y + 0.16 - puff * 0.24,
        0.07 + puff * 0.14,
        clear(0xffffff, 0.6 * (1.0 - puff)),
    );
});

pub(crate) const PARTY_HAT: Cosmetic = worn("Party hat", Slot::Head, |pen| {
    front(pen, |pen| {
        let tip = (0.10, -1.98);
        pen.shape(&[(-0.56, -0.76), tip, (0.62, -0.76)], hex(0x36b5a2));
        for (n, x) in [-0.32, 0.0, 0.30].into_iter().enumerate() {
            pen.disc(
                x,
                -0.92 - 0.16 * (n % 2) as f32,
                0.10,
                hex([0xffd23c, 0xff6f91, 0xffffff][n]),
            );
        }
        pen.disc(0.08, -1.36, 0.08, hex(0xffd23c));
        for n in 0..6 {
            let a = TAU * n as f32 / 6.0 + (pen.time * 4.0).sin() * 0.2;
            pen.line(
                &[tip, (tip.0 + a.cos() * 0.24, tip.1 + a.sin() * 0.24)],
                0.06,
                0.03,
                hex(0xff6f91),
            );
        }
    })
});

pub(crate) const THIRD_LUNG: Cosmetic = worn("Third lung", Slot::Back, |pen| {
    if pen.behind {
        let breath = 1.0 + 0.10 * (pen.time * 2.6).sin();
        for s in BOTH {
            pen.oval(
                s * 1.12,
                0.12,
                0.42 * breath,
                0.66 * breath,
                s * -0.25,
                hex(0xf08ea0),
            );
            for n in 0..3 {
                let y = -0.10 + n as f32 * 0.24;
                pen.ribbon(
                    &[(s * 0.95, y - 0.08), (s * 1.24, y + 0.06)],
                    0.05,
                    0.03,
                    hex(0xc75a72),
                );
            }
        }
    }
});

pub(crate) const GRAVY_BIB: Cosmetic = worn("Gravy bib", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.shape(
            &[
                (-0.44, 0.16),
                (0.44, 0.16),
                (0.52, 0.62),
                (0.0, 0.92),
                (-0.52, 0.62),
            ],
            WHITE,
        );
        for (x, y, r) in [(-0.16, 0.46, 0.13), (0.16, 0.62, 0.09), (0.22, 0.36, 0.06)] {
            pen.oval_flat(x, y, r * 1.3, r, 0.3, hex(0x7a4420));
        }
    })
});

pub(crate) const CONCRETE_SOCKS: Cosmetic = legs("Concrete socks", |pen, leg| {
    limb(pen, leg, INK);
    let (x, y) = leg.foot;
    pen.rect(x - 0.32, y - 0.34, 0.64, 0.58, hex(0x9aa0a4));
    for (dx, dy) in [(-0.18, -0.16), (0.12, 0.06), (0.16, -0.20), (-0.08, 0.10)] {
        pen.disc(x + dx, y + dy, 0.045, hex(0x6d7377));
    }
});

pub(crate) const PENCIL: Cosmetic = worn("Pencil behind the ear", Slot::Head, |pen| {
    front(pen, |pen| {
        let at = |x: f32, y: f32| {
            let p = turned((x, y), -0.50);
            (0.72 + p.0, -0.66 + p.1)
        };
        pen.line(&[at(-0.52, 0.0), at(0.52, 0.0)], 0.17, 0.17, hex(0xffc93c));
        pen.shape(
            &[at(0.54, -0.10), at(0.82, 0.0), at(0.54, 0.10)],
            hex(0xf2d3a8),
        );
        pen.disc(at(0.76, 0.0).0, at(0.76, 0.0).1, 0.04, INK);
        pen.line(&[at(-0.60, 0.0), at(-0.52, 0.0)], 0.18, 0.18, hex(0xff8ba0));
    })
});

pub(crate) const SLEEP_MASK: Cosmetic = worn("Sleep mask", Slot::Head, |pen| {
    front(pen, |pen| {
        pen.band(-0.80, 0.12, hex(0x2c2a5c));
        for s in BOTH {
            pen.oval(s * 0.31, -0.72, 0.32, 0.20, 0.0, hex(0x5b58b8));
            pen.ribbon(
                &[
                    (s * 0.31 - 0.14, -0.72),
                    (s * 0.31, -0.66),
                    (s * 0.31 + 0.14, -0.72),
                ],
                0.04,
                0.04,
                WHITE,
            );
        }
        for n in 0..3 {
            let t = (pen.time * 0.5 + n as f32 / 3.0).fract();
            let z = [(0.0, 1.0), (2.0, 1.0), (0.0, 3.0), (2.0, 3.0)];
            strokes(
                pen,
                0.82 + t * 0.5,
                -1.0 - t * 0.9,
                0.05 + 0.05 * t,
                &z,
                clear(0xffffff, 1.0 - t),
            );
        }
    })
});

pub(crate) const FRYING_PAN: Cosmetic = worn("Frying pan", Slot::Arms, |pen| {
    front(pen, |pen| {
        let toss = (pen.time * 2.4).sin().max(0.0);
        let y = 0.12 - toss * 0.10;
        pen.line(&[(1.02, y + 0.16), (1.36, y)], 0.12, 0.12, hex(0x4a3020));
        pen.oval(1.66, y - 0.06, 0.46, 0.17, 0.0, hex(0x3a4048));
        let egg = y - 0.14 - toss * 0.62;
        pen.oval_flat(1.66, egg, 0.30, 0.10, toss * 2.0, WHITE);
        pen.oval_flat(1.66, egg - 0.04, 0.12, 0.07, 0.0, hex(0xffb52e));
        glove(pen, 1.0, 0.24, 0.8, hex(0xf2c49b));
    })
});

pub(crate) const LEOTARD: Cosmetic = worn("Leotard", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.band(0.20, 0.66, hex(0xe0457b));
        for s in BOTH {
            for n in 0..4 {
                let x = s * (0.14 + n as f32 * 0.19);
                pen.disc(x, 0.36 + n as f32 * 0.06, 0.05, GOLD);
            }
        }
        pen.star(0.0, 0.56, 0.17, 5, 0.45, GOLD);
    })
});

pub(crate) const PASSPORT: Cosmetic = worn("Passport and lanyard", Slot::Body, |pen| {
    front(pen, |pen| {
        neck(pen, hex(0x3b82e0), 0.48);
        let swing = (pen.time * 2.4).sin() * 0.05;
        pen.rect(-0.19 + swing, 0.44, 0.38, 0.48, hex(0x8a2138));
        pen.ring(swing, 0.64, 0.09, 0.035, GOLD);
        pen.ribbon(
            &[(swing - 0.09, 0.82), (swing + 0.09, 0.82)],
            0.04,
            0.04,
            GOLD,
        );
    })
});

pub(crate) const DRAGON_SHOES: Cosmetic = legs("Dragon shoes", |pen, leg| {
    limb(pen, leg, INK);
    let (x, y) = leg.foot;
    let s = leg.side;
    let scale = hex(0x3f8f6a);
    shoe(pen, leg, scale, hex(0x23523d));
    for n in 0..3 {
        let toe = x + (n as f32 - 1.0) * 0.22 + s * 0.06;
        pen.shape(
            &[
                (toe - 0.07, y + 0.12),
                (toe, y + 0.32),
                (toe + 0.07, y + 0.12),
            ],
            hex(0xf3ead2),
        );
    }
    for n in 0..3 {
        let up = y - 0.14 - n as f32 * 0.17;
        pen.shape(
            &[(x - 0.12, up), (x, up - 0.18), (x + 0.12, up)],
            hex(0xe0b04a),
        );
    }
});

// ---- Striker, Poacher, Sniper

pub(crate) const BIG_NOSE: Cosmetic = worn("A nose for it", Slot::Face, |pen| {
    front(pen, |pen| {
        let sniff = 1.0 + 0.10 * (pen.time * 7.0).sin().max(0.0);
        pen.oval(0.10, -0.02, 0.30 * sniff, 0.24 * sniff, 0.2, hex(0xf0a07c));
        for s in BOTH {
            pen.oval_flat(0.10 + s * 0.11, 0.08, 0.05, 0.035, 0.0, hex(0x8a4634));
        }
    })
});

pub(crate) const THREE_HATS: Cosmetic = worn("Three hats", Slot::Head, |pen| {
    front(pen, |pen| {
        for (n, color) in [0xd83a34, 0x2f62c9, 0xf5c242].into_iter().enumerate() {
            let n = n as f32;
            let lean = (pen.time * 2.4 + n).sin() * 0.05 * (n + 1.0);
            let y = -0.62 - n * 0.42;
            pen.dome(lean, y, 0.66 - n * 0.06, 0.44, hex(color));
            pen.oval(lean, y, 0.90 - n * 0.10, 0.11, 0.0, hex(color));
        }
    })
});

pub(crate) const GOLDEN_BOOTS: Cosmetic = legs("Golden boots", |pen, leg| {
    limb(pen, leg, INK);
    pen.ribbon(&[along(leg, 0.55), leg.foot], 0.36, 0.34, hex(0xe0a832));
    shoe(pen, leg, hex(0xffd75a), hex(0xa8741a));
    let (x, y) = leg.foot;
    let shine = (pen.time * 1.4 + leg.side).fract();
    if shine < 0.35 {
        pen.star(
            x + leg.side * 0.14,
            y - 0.12,
            0.26 * (1.0 - shine * 2.4),
            4,
            0.25,
            WHITE,
        );
    }
});

pub(crate) const STATUE: Cosmetic = worn("Your own statue", Slot::Back, |pen| {
    let bronze = hex(0xc58a3c);
    if pen.behind {
        glow(pen, 0.0, -0.4, 2.3, 0xffd98a);
        pen.rect(-1.15, 1.00, 2.30, 0.42, hex(0x8d8f95));
        cape(pen, bronze, hex(0x8a5a20), 1.30);
        return;
    }
    for s in BOTH {
        // Laurels, and shoulders of metal.
        pen.oval(s * 0.98, 0.10, 0.30, 0.24, s * 0.5, bronze);
        for n in 0..6 {
            let a = -2.75 + n as f32 * 0.25;
            pen.oval(
                -a.cos() * s * 1.05,
                a.sin() * 1.05,
                0.21,
                0.09,
                s * (1.0 - n as f32 * 0.2),
                hex(0xe9bd55),
            );
        }
    }
    pen.star(0.0, -1.18, 0.24, 5, 0.45, hex(0xffe08a));
    pen.band(0.28, 0.14, bronze);
    let nine = [
        (2.0, 1.0),
        (1.0, 2.0),
        (0.0, 1.0),
        (1.0, 0.0),
        (2.0, 1.0),
        (2.0, 3.0),
        (1.0, 4.0),
    ];
    strokes(pen, 0.0, 0.66, 0.09, &nine, hex(0xffe9b0));
});

pub(crate) const BATTERY: Cosmetic = worn("Battery pack", Slot::Back, |pen| {
    if pen.behind {
        for s in BOTH {
            pen.rect(s * 1.05 - 0.26, -0.72, 0.52, 1.36, hex(0x2c3440));
            pen.rect(s * 1.05 - 0.12, -0.88, 0.24, 0.16, STEEL);
            let level = ((pen.time * 1.3).fract() * 4.0) as usize;
            for n in 0..4 {
                let on = n <= level;
                let color = if on { hex(0x9cf05a) } else { hex(0x46513f) };
                pen.rect(s * 1.05 - 0.17, 0.36 - n as f32 * 0.27, 0.34, 0.16, color);
            }
        }
        return;
    }
    pen.line(
        &[(-0.86, 0.30), (0.0, 0.52), (0.86, 0.30)],
        0.09,
        0.09,
        hex(0xffd23c),
    );
});

pub(crate) const BEDSHEET: Cosmetic = worn("Bedsheet", Slot::Head, |pen| {
    if pen.behind {
        let wave = |x: f32| (pen.time * 3.0 + x * 3.0).sin() * 0.08;
        let mut hem = vec![(-0.9, -0.7), (0.9, -0.7)];
        for i in 0..=8 {
            let x = 1.24 - i as f32 * 0.31;
            hem.push((x, 1.18 + wave(x) + if i % 2 == 0 { 0.0 } else { -0.16 }));
        }
        pen.shape(&hem, hex(0xe4e8f0));
        return;
    }
    let sheet = clear(0xf6f8fc, 0.93);
    pen.dome(0.0, -0.34, 1.10, 0.92, sheet);
    pen.band(-0.40, 0.90, sheet);
    for s in BOTH {
        pen.oval_flat(s * EYE.0, EYE.1, 0.15, 0.19, 0.0, INK);
    }
    pen.oval_flat(0.0, 0.20, 0.10, 0.13, 0.0, INK);
});

pub(crate) const POLTERGEIST: Cosmetic = worn("Haunted kitchen", Slot::Back, |pen| {
    glow(
        pen,
        0.0,
        -0.2,
        1.7,
        if pen.behind { 0x8fe8c8 } else { 0x000000 },
    );
    orbit(pen, 1.7, 1.75, 4, |x, y, n| match n {
        0 => {
            pen.oval(x, y, 0.24, 0.10, pen.time * 3.0, hex(0xf4f3ea));
            pen.oval_flat(x, y, 0.14, 0.05, pen.time * 3.0, hex(0x9fd8e8));
        }
        1 => pen.line(&[(x, y - 0.30), (x + 0.05, y + 0.28)], 0.13, 0.06, STEEL),
        2 => {
            pen.oval(x, y, 0.16, 0.18, 0.0, hex(0xe8694a));
            pen.ring(x + 0.20, y, 0.09, 0.05, hex(0xe8694a));
        }
        _ => {
            pen.rect(x - 0.13, y - 0.24, 0.26, 0.48, hex(0xd6b27a));
            pen.disc(x, y, 0.06, hex(0x7a5a2c));
        }
    });
});

pub(crate) const INVISIBLE_PAINT: Cosmetic = worn("Tin of invisible paint", Slot::Head, |pen| {
    front(pen, |pen| {
        pen.oval(0.10, -1.00, 0.52, 0.13, 0.2, STEEL);
        pen.shape(
            &[(-0.40, -1.06), (0.60, -0.90), (0.48, -1.56), (-0.36, -1.68)],
            hex(0xb8c4cc),
        );
        for (x, long) in [(-0.60, 0.50), (-0.30, 0.86), (0.05, 0.40), (0.44, 0.70)] {
            let run = long + 0.06 * (pen.time * 2.0 + x * 5.0).sin();
            pen.ribbon(
                &[(x, -0.88), (x, -0.88 + run)],
                0.18,
                0.12,
                clear(0xc8f4ff, 0.55),
            );
        }
        strokes(
            pen,
            0.10,
            -1.30,
            0.08,
            &[(0.0, 0.6), (1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (1.0, 3.0)],
            hex(0x4a5862),
        );
        pen.disc(0.10, -1.08, 0.05, hex(0x4a5862));
    })
});

pub(crate) const EYEPATCH: Cosmetic = worn("Eyepatch", Slot::Face, |pen| {
    front(pen, |pen| {
        pen.ribbon(&[(-0.95, -0.44), (0.90, -0.10)], 0.07, 0.07, INK);
        pen.shape(
            &[
                (-0.56, -0.40),
                (-0.06, -0.34),
                (-0.12, -0.02),
                (-0.34, 0.06),
                (-0.54, -0.08),
            ],
            INK,
        );
        // The other one does all the work.
        let hold = 0.5 + 0.5 * (pen.time * 1.2).sin();
        pen.ring(EYE.0, EYE.1, 0.20 + 0.10 * hold, 0.04, clear(0xff5a4a, 0.9));
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let r = 0.24 + 0.10 * hold;
            pen.ribbon(
                &[
                    (EYE.0 + dx * r, EYE.1 + dy * r),
                    (EYE.0 + dx * (r + 0.12), EYE.1 + dy * (r + 0.12)),
                ],
                0.04,
                0.04,
                hex(0xff5a4a),
            );
        }
    })
});

pub(crate) const DINOSAUR: Cosmetic = worn("The last dinosaur", Slot::Head, |pen| {
    if pen.behind {
        glow(pen, 0.0, -0.3, 2.2, 0xff7a2e);
        let wag = (pen.time * 3.0).sin() * 0.18;
        pen.line(
            &[(0.5, 0.7), (1.3, 0.8), (1.95, 0.35 + wag)],
            0.55,
            0.06,
            hex(0x5fae4e),
        );
        // Meteors on their way down.
        for n in 0..3 {
            let t = (pen.time * 0.6 + n as f32 / 3.0).fract();
            let (x, y) = (1.7 - t * 2.4 - n as f32 * 0.35, -2.5 + t * 2.0);
            pen.line(
                &[(x + 0.5, y - 0.42), (x, y)],
                0.02,
                0.20,
                clear(0xffa63d, 1.0 - t),
            );
            pen.ball(x, y, 0.12, hex(0x6a4030));
        }
        return;
    }
    pen.wear(G::Dino);
});

// ---- Playmaker, Winger, Trickster

pub(crate) const CANDLE: Cosmetic = worn("Burning low", Slot::Head, |pen| {
    front(pen, |pen| {
        pen.oval(0.0, -0.80, 0.64, 0.17, 0.0, hex(0xc59038));
        pen.rect(-0.22, -1.50, 0.44, 0.70, hex(0xf6ecd0));
        for (x, long) in [(-0.20, 0.34), (0.04, 0.20), (0.21, 0.46)] {
            pen.ribbon(&[(x, -1.48), (x, -1.48 + long)], 0.12, 0.09, hex(0xfffaea));
        }
        pen.disc(0.0, -1.74, 0.42, clear(0xffd880, 0.22));
        // It hardly moves, like everything else.
        let lean = (pen.time * 0.9).sin() * 0.05;
        pen.flat(
            &[
                (-0.11, -1.60),
                (-0.02 + lean, -1.98),
                (0.11, -1.60),
                (0.0, -1.50),
            ],
            hex(0xffa63d),
        );
        pen.flat(
            &[(-0.05, -1.60), (lean, -1.80), (0.05, -1.60), (0.0, -1.55)],
            hex(0xfff2b0),
        );
    })
});

pub(crate) const WINDSOCK: Cosmetic = worn("Windsock", Slot::Head, |pen| {
    front(pen, |pen| {
        pen.line(&[(0.0, -0.92), (0.0, -1.86)], 0.08, 0.08, STEEL);
        let puff = |n: f32| (pen.time * 5.0 + n * 0.9).sin() * 0.06 * n;
        for n in 0..5 {
            let k = n as f32;
            let color = if n % 2 == 0 { hex(0xff7a2e) } else { WHITE };
            let (a, b) = (0.02 + k * 0.24, 0.02 + (k + 1.0) * 0.24);
            pen.line(
                &[(a, -1.68 + puff(k)), (b, -1.68 + puff(k + 1.0))],
                0.42 - k * 0.05,
                0.38 - k * 0.05,
                color,
            );
        }
    })
});

pub(crate) const SERAPH: Cosmetic = worn("Six wings of fire", Slot::Back, |pen| {
    let hover = (pen.time * 2.0).sin() * 0.05;
    if pen.behind {
        glow(pen, 0.0, -0.3, 2.6, 0xffc46a);
        let flap = (pen.time * 3.4).sin() * 0.13;
        for s in BOTH {
            wing(pen, s, 0.92 + flap, 2.35, 9, [hex(0xfff0c8), hex(0xff9a4a)]);
            wing(
                pen,
                s,
                0.10 + flap * 0.5,
                2.05,
                8,
                [hex(0xffd98a), hex(0xff7a3a)],
            );
            wing(
                pen,
                s,
                -0.72 - flap,
                1.60,
                6,
                [hex(0xffc46a), hex(0xe0502a)],
            );
        }
        return;
    }
    // A wheel of eyes instead of a halo.
    pen.ring(0.0, -1.62 + hover, 0.44, 0.09, hex(0xffd23c));
    for n in 0..6 {
        let a = TAU * n as f32 / 6.0 + pen.time * 0.8;
        let (x, y) = (a.cos() * 0.44, -1.62 + hover + a.sin() * 0.44);
        pen.disc(x, y, 0.10, WHITE);
        pen.disc(x, y, 0.045, hex(0x3b6fd8));
    }
});

pub(crate) const EXHAUST_PIPES: Cosmetic = worn("Exhaust pipes", Slot::Back, |pen| {
    if pen.behind {
        for s in BOTH {
            let shake = (pen.time * 40.0 + s).sin() * 0.012;
            for n in 0..2 {
                let up = n as f32 * 0.32;
                let (x, y) = (s * (1.24 + up * 0.4) + shake, 0.34 - up);
                pen.flame(
                    x + s * 0.44,
                    y + 0.08,
                    0.26,
                    0.60,
                    n as f32 + s,
                    hex(0x5ab8ff),
                );
                pen.line(
                    &[(s * 0.62, y + 0.12), (x + s * 0.36, y)],
                    0.17,
                    0.22,
                    STEEL,
                );
                pen.disc(x + s * 0.40, y, 0.08, INK);
            }
        }
    }
});

pub(crate) const MAGIC_WAND: Cosmetic = worn("Magic wand", Slot::Arms, |pen| {
    front(pen, |pen| {
        let wave = (pen.time * 3.0).sin() * 0.25;
        glove(pen, 1.0, 0.22, 0.9, WHITE);
        let tip = turned((0.0, -0.95), 0.45 + wave);
        let tip = (1.24 + tip.0, 0.16 + tip.1);
        pen.line(&[(1.24, 0.16), tip], 0.10, 0.08, INK);
        let near = ((1.24 + tip.0 * 3.0) / 4.0, (0.16 + tip.1 * 3.0) / 4.0);
        pen.line(&[near, tip], 0.10, 0.09, WHITE);
        for n in 0..4 {
            let t = (pen.time * 1.2 + n as f32 / 4.0).fract();
            let a = TAU * n as f32 / 4.0 + pen.time;
            pen.star(
                tip.0 + a.cos() * t * 0.42,
                tip.1 + a.sin() * t * 0.42,
                0.12 * (1.0 - t),
                4,
                0.3,
                hex(0xffe27a),
            );
        }
    })
});

// ---- Engine, Enforcer, Anchor, Sweeper

pub(crate) const TWO_TONE_SOCKS: Cosmetic = legs("Half and half socks", |pen, leg| {
    let color = if leg.side < 0.0 { hex(0x2f62c9) } else { RED };
    limb(pen, leg, INK);
    pen.ribbon(&[along(leg, 0.25), leg.foot], 0.38, 0.33, color);
    let (x, y) = along(leg, 0.42);
    pen.ribbon(&[(x - 0.18, y), (x + 0.18, y)], 0.09, 0.09, WHITE);
    shoe(pen, leg, INK, hex(0x3a464a));
});

pub(crate) const HAMSTER_WHEEL: Cosmetic = worn("Hamster wheel", Slot::Back, |pen| {
    if pen.behind {
        pen.disc(0.0, 0.0, 1.66, clear(0x9fc4d8, 0.20));
        for n in 0..12 {
            let a = pen.time * 5.0 + TAU * n as f32 / 12.0;
            let at = |r: f32| (a.cos() * r, a.sin() * r);
            pen.ribbon(&[at(1.44), at(1.70)], 0.07, 0.07, hex(0xd0dae0));
        }
        pen.ring(0.0, 0.0, 1.70, 0.09, STEEL);
        pen.ring(0.0, 0.0, 1.44, 0.06, STEEL);
        return;
    }
    for s in BOTH {
        pen.oval(s * 0.68, -0.86, 0.20, 0.20, 0.0, hex(0xd79a5a));
        pen.disc(s * 0.68, -0.84, 0.10, hex(0xf4b8a8));
    }
});

pub(crate) const ALARM_CLOCK: Cosmetic = worn("Alarm clock", Slot::Head, |pen| {
    pen.wear(G::Alarm);
    front(pen, |pen| {
        let ring = ((pen.time * 0.8).fract() < 0.4) as u8 as f32;
        let shake = (pen.time * 60.0).sin() * 0.12 * ring;
        pen.line(&[(0.0, -1.72), (shake, -1.92)], 0.05, 0.10, INK);
        let y = -1.24;
        pen.ribbon(&[(0.0, y), (0.0, y - 0.32)], 0.07, 0.05, INK);
        let a = pen.time * 2.0;
        let tip = (a.cos() * 0.26, y + a.sin() * 0.26);
        pen.ribbon(&[(0.0, y), tip], 0.06, 0.04, RED);
        pen.disc(0.0, y, 0.06, INK);
    })
});

pub(crate) const HEART_MONITOR: Cosmetic = worn("Heart monitor", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.rect(-0.46, 0.26, 0.92, 0.50, hex(0x14332a));
        let sweep = (pen.time * 0.9).fract();
        let beat = |t: f32| match t {
            t if (0.40..0.46).contains(&t) => 0.10,
            t if (0.46..0.54).contains(&t) => -0.20,
            t if (0.54..0.60).contains(&t) => 0.12,
            _ => 0.0,
        };
        let line: Vec<At> = (0..=20)
            .map(|n| n as f32 / 20.0)
            .map(|t| (-0.40 + t * 0.80, 0.52 + beat((t + sweep).fract())))
            .collect();
        pen.ribbon(&line, 0.045, 0.045, hex(0x6dff9e));
    })
});

pub(crate) const MOON_BOOTS: Cosmetic = legs("Moon boots", |pen, leg| {
    limb(pen, leg, INK);
    let (x, y) = leg.foot;
    let shell = hex(0xd9dee6);
    pen.rect(x - 0.27, y - 0.50, 0.54, 0.50, shell);
    pen.ribbon(
        &[(x - 0.27, y - 0.26), (x + 0.27, y - 0.26)],
        0.10,
        0.10,
        hex(0xf2661c),
    );
    pen.oval(x + leg.side * 0.06, y + 0.04, 0.46, 0.25, 0.0, shell);
    pen.ribbon(
        &[(x - 0.36, y + 0.24), (x + 0.46, y + 0.24)],
        0.13,
        0.13,
        hex(0x59636e),
    );
});

pub(crate) const IRON_CURTAIN: Cosmetic = worn("Iron curtain", Slot::Back, |pen| {
    if pen.behind {
        pen.line(&[(-1.72, -1.16), (1.72, -1.16)], 0.12, 0.12, GOLD);
        for n in 0..9 {
            let x = -1.52 + n as f32 * 0.38;
            let sway = (pen.time * 1.8 + n as f32).sin() * 0.04;
            let tone = if n % 2 == 0 {
                hex(0x77828c)
            } else {
                hex(0x59636e)
            };
            pen.shape(
                &[
                    (x - 0.20, -1.12),
                    (x + 0.20, -1.12),
                    (x + 0.22 + sway, 1.16),
                    (x - 0.18 + sway, 1.16),
                ],
                tone,
            );
            pen.disc(x, -0.96, 0.05, hex(0xaeb8c0));
        }
    }
});

pub(crate) const CASTLE: Cosmetic = worn("Castle walls", Slot::Head, |pen| {
    if pen.behind {
        for s in BOTH {
            let x = s * 1.36;
            let blow = (pen.time * 4.0 + s).sin() * 0.06;
            pen.line(&[(x, -1.0), (x, -1.96)], 0.05, 0.05, INK);
            pen.shape(&[(x, -1.96), (x + 0.50, -1.80 + blow), (x, -1.62)], RED);
        }
        return;
    }
    pen.wear(G::Castle);
});

pub(crate) const SANDBAG: Cosmetic = worn("Sandbag", Slot::Arms, |pen| {
    front(pen, |pen| {
        for (x, y) in [(-1.22, 0.42), (1.22, 0.42), (1.18, 0.10)] {
            pen.oval(x, y, 0.40, 0.19, 0.0, hex(0xc9a56a));
            pen.ribbon(
                &[(x - 0.05, y - 0.15), (x - 0.02, y + 0.15)],
                0.05,
                0.05,
                hex(0x8a6a38),
            );
        }
    })
});

pub(crate) const THIRD_EYE: Cosmetic = worn("Third eye", Slot::Face, |pen| {
    front(pen, |pen| {
        let (x, y) = (0.0, -0.62);
        let blink = if (pen.time * 0.33).fract() < 0.04 {
            0.1
        } else {
            1.0
        };
        glow(pen, x, y, 0.46, 0xb48cff);
        pen.oval(x, y, 0.27, 0.18 * blink, 0.0, WHITE);
        let look = (pen.time * 0.9).sin() * 0.10;
        pen.oval_flat(x + look, y, 0.11, 0.13 * blink, 0.0, hex(0x8a4de0));
        pen.oval_flat(x + look, y, 0.05, 0.07 * blink, 0.0, INK);
    })
});

pub(crate) const CHESS_CROWN: Cosmetic =
    worn("Queen takes pawn", Slot::Head, |pen| pen.wear(G::Queen));

pub(crate) const LASSO: Cosmetic = worn("Lasso", Slot::Arms, |pen| {
    front(pen, |pen| {
        let rope = hex(0xd8b070);
        let spin = pen.time * 5.0;
        let loop_at: Vec<At> = (0..=20)
            .map(|n| TAU * n as f32 / 20.0)
            .map(|a| {
                (
                    1.0 + (a + spin).cos() * 0.62,
                    -1.42 + (a + spin).sin() * 0.20,
                )
            })
            .collect();
        pen.line(&loop_at, 0.07, 0.07, rope);
        pen.line(&[loop_at[0], (1.22, -0.60), (1.24, 0.12)], 0.07, 0.07, rope);
        glove(pen, 1.0, 0.18, 0.9, hex(0x8a5a2e));
    })
});

// ---- For anybody

pub(crate) const OVERLAP_BIB: Cosmetic = worn("Training bib", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.band(0.18, 0.70, hex(0xd6f04a));
        for n in 0..2 {
            let x = -0.26 + n as f32 * 0.30;
            pen.ribbon(
                &[(x, 0.38), (x + 0.20, 0.54), (x, 0.70)],
                0.09,
                0.09,
                hex(0x3b5a1c),
            );
        }
    })
});

pub(crate) const LIBERO_SCARF: Cosmetic = worn("Silk scarf", Slot::Body, |pen| {
    scarf(pen, hex(0x2a7f8f), hex(0xf2c14e));
});

pub(crate) const SWISS_KNIFE: Cosmetic = worn("Pocket knife", Slot::Back, |pen| {
    if pen.behind {
        for (n, angle) in [-2.75_f32, -2.35, -0.80, -0.40, 0.05, 3.05]
            .into_iter()
            .enumerate()
        {
            let open = angle + (pen.time * 1.5 + n as f32).sin() * 0.05;
            let at = |r: f32| (open.cos() * r, -0.10 + open.sin() * r);
            pen.line(
                &[at(0.8), at(1.75)],
                0.22,
                if n % 2 == 0 { 0.05 } else { 0.18 },
                STEEL,
            );
            if n % 2 == 1 {
                let tip = at(1.75);
                pen.disc(tip.0, tip.1, 0.09, hex(0x59636e));
            }
        }
        return;
    }
    pen.rect(-0.40, 0.34, 0.80, 0.40, RED);
    pen.ribbon(&[(0.0, 0.42), (0.0, 0.66)], 0.08, 0.08, WHITE);
    pen.ribbon(&[(-0.12, 0.54), (0.12, 0.54)], 0.08, 0.08, WHITE);
});

pub(crate) const ONE_MAN_BAND: Cosmetic = worn("One-man band", Slot::Back, |pen| {
    let beat = (pen.time * 6.0).sin();
    if pen.behind {
        glow(pen, 0.0, -0.2, 2.3, 0xffd23c);
        // A drum, cymbals and an accordion of a wing on either side.
        pen.oval(0.0, 0.10, 1.42, 1.36, 0.0, hex(0xd8322e));
        pen.oval_flat(0.0, 0.10, 1.20, 1.14, 0.0, hex(0xf3ead2));
        for s in BOTH {
            pen.line(&[(s * 0.9, -0.4), (s * 1.45, -1.40)], 0.07, 0.07, STEEL);
            pen.oval(s * 1.45, -1.44 + beat * 0.05 * s, 0.46, 0.10, s * 0.2, GOLD);
            for n in 0..4 {
                let x = s * (1.30 + n as f32 * (0.16 + 0.04 * beat));
                pen.line(
                    &[(x, 0.10), (x, 0.90)],
                    0.10,
                    0.10,
                    if n % 2 == 0 { hex(0x2f62c9) } else { WHITE },
                );
            }
        }
        return;
    }
    pen.line(&[(-0.40, 0.18), (0.40, 0.18)], 0.16, 0.16, STEEL);
    for n in 0..5 {
        pen.disc(-0.30 + n as f32 * 0.15, 0.18, 0.035, INK);
    }
    pen.dome(0.0, -0.74, 0.60, 0.50, hex(0xd8322e));
    pen.line(&[(0.30, -1.10), (0.62, -1.76)], 0.05, 0.20, WHITE);
});

pub(crate) const STRIPED_JUMPER: Cosmetic = worn("Striped jumper", Slot::Body, |pen| {
    front(pen, |pen| hoops(pen, &[INK, WHITE, INK, WHITE, INK]));
});

pub(crate) const BURGLAR_MASK: Cosmetic = worn("Burglar's mask", Slot::Face, |pen| {
    front(pen, |pen| {
        pen.band(-0.46, 0.44, INK);
        for s in BOTH {
            pen.oval_flat(s * EYE.0, EYE.1 - 0.02, 0.17, 0.13, 0.0, WHITE);
            let look = (pen.time * 1.4).sin() * 0.08;
            pen.disc(s * EYE.0 + look, EYE.1 - 0.02, 0.07, INK);
        }
    })
});

pub(crate) const LOOT_BAG: Cosmetic = worn("Bag of loot", Slot::Back, |pen| {
    if pen.behind {
        pen.wear(G::Loot);
        for n in 0..3 {
            let t = (pen.time * 0.9 + n as f32 / 3.0).fract();
            pen.oval(
                1.7 + t * 0.35,
                -0.3 + t * 1.3,
                0.12 * (t * 14.0).cos().abs().max(0.2),
                0.12,
                0.0,
                GOLD,
            );
        }
    }
});

pub(crate) const THEATRE_MASKS: Cosmetic = worn("Comedy and tragedy", Slot::Head, |pen| {
    front(pen, |pen| {
        for (s, color, smile) in [(-1.0, 0xffe08a, 0.12), (1.0, 0x9fc4ff, -0.12)] {
            let (x, y) = (s * 0.52, -1.02 + (pen.time * 2.0 + s).sin() * 0.04);
            pen.oval(x, y, 0.36, 0.42, s * 0.25, hex(color));
            for e in BOTH {
                pen.oval_flat(x + e * 0.13, y - 0.08, 0.06, 0.08, 0.0, INK);
            }
            pen.ribbon(
                &[
                    (x - 0.16, y + 0.16 - smile * 0.5),
                    (x, y + 0.16 + smile * 0.5),
                    (x + 0.16, y + 0.16 - smile * 0.5),
                ],
                0.06,
                0.06,
                INK,
            );
        }
    })
});

pub(crate) const WOLF_EARS: Cosmetic = worn("Wolf ears", Slot::Head, |pen| {
    let fur = hex(0x7c8794);
    if pen.behind {
        let wag = (pen.time * 5.0).sin() * 0.20;
        pen.line(
            &[(0.6, 0.5), (1.20, 0.42 + wag), (1.56, 0.05 + wag)],
            0.34,
            0.46,
            fur,
        );
        pen.ball(1.60, 0.0 + wag, 0.18, WHITE);
        return;
    }
    for s in BOTH {
        ear(pen, s, 0.52, fur, hex(0xe8a8a8));
    }
});

pub(crate) const ALPHA_MANE: Cosmetic = worn("Leader of the pack", Slot::Head, |pen| {
    let fur = hex(0x3a4250);
    if pen.behind {
        for n in 0..14 {
            let a = PI + PI * n as f32 / 13.0;
            let long = 1.45 + 0.14 * (pen.time * 2.4 + n as f32).sin();
            let at = |r: f32, off: f32| ((a + off).cos() * r, -0.05 + (a + off).sin() * r);
            pen.shape(
                &[at(0.9, -0.16), at(long, 0.0), at(0.9, 0.16)],
                if n % 2 == 0 { fur } else { hex(0x59667a) },
            );
        }
        return;
    }
    for s in BOTH {
        ear(pen, s, 0.62, fur, hex(0xd8b0b0));
        pen.shape(
            &[(s * 0.16, 0.10), (s * 0.24, 0.32), (s * 0.32, 0.10)],
            WHITE,
        );
    }
    pen.ribbon(&[(0.12, -0.52), (0.50, 0.02)], 0.05, 0.03, hex(0xd88a8a));
});

pub(crate) const METRONOME: Cosmetic = worn("Metronome", Slot::Head, |pen| {
    front(pen, |pen| {
        pen.shape(
            &[(-0.44, -0.76), (-0.20, -1.70), (0.20, -1.70), (0.44, -0.76)],
            hex(0x8a4f2a),
        );
        pen.flat(
            &[(-0.24, -0.92), (-0.12, -1.56), (0.12, -1.56), (0.24, -0.92)],
            hex(0xf0dcb4),
        );
        let a = (pen.time * TAU).sin() * 0.55;
        let tip = turned((0.0, -0.98), a);
        pen.line(&[(0.0, -0.94), (tip.0, -0.94 + tip.1)], 0.05, 0.04, STEEL);
        pen.rect(
            tip.0 * 0.7 - 0.08,
            -0.94 + tip.1 * 0.7 - 0.07,
            0.16,
            0.14,
            GOLD,
        );
    })
});

pub(crate) const HEADPHONES: Cosmetic = worn("Headphones", Slot::Head, |pen| {
    front(pen, |pen| {
        let arc: Vec<At> = (0..=12)
            .map(|n| PI + PI * n as f32 / 12.0)
            .map(|a| (a.cos() * 1.06, -0.20 + a.sin() * 1.02))
            .collect();
        pen.line(&arc, 0.15, 0.15, hex(0x2a2b36));
        for s in BOTH {
            pen.oval(s * 1.04, -0.16, 0.20, 0.34, 0.0, hex(0xff5a7a));
        }
        for n in 0..2 {
            let t = (pen.time * 0.8 + n as f32 * 0.5).fract();
            let (x, y) = (1.30 + t * 0.4, -0.7 - t * 0.9);
            let ink = clear(0xffe08a, 1.0 - t);
            pen.oval_flat(x, y, 0.10, 0.07, -0.3, ink);
            pen.ribbon(
                &[(x + 0.08, y), (x + 0.08, y - 0.32), (x + 0.22, y - 0.24)],
                0.04,
                0.04,
                ink,
            );
        }
    })
});

pub(crate) const LOLLIPOP: Cosmetic = worn("Lollipop", Slot::Face, |pen| {
    front(pen, |pen| {
        pen.line(&[(0.12, 0.16), (0.78, 0.36)], 0.06, 0.06, WHITE);
        let (x, y) = (1.02, 0.44);
        pen.ball(x, y, 0.29, hex(0xff5a7a));
        let swirl: Vec<At> = (0..18)
            .map(|n| n as f32 / 17.0)
            .map(|t| {
                (
                    x + (t * 9.0 + pen.time * 3.0).cos() * t * 0.24,
                    y + (t * 9.0 + pen.time * 3.0).sin() * t * 0.24,
                )
            })
            .collect();
        pen.ribbon(&swirl, 0.03, 0.06, WHITE);
    })
});

pub(crate) const BOW_TIE: Cosmetic = worn("Bow tie", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.flat(
            &[(-0.40, 0.24), (0.40, 0.24), (0.52, 0.90), (-0.52, 0.90)],
            WHITE,
        );
        for s in BOTH {
            pen.shape(
                &[(0.0, 0.36), (s * 0.44, 0.18), (s * 0.44, 0.56)],
                hex(0x23252e),
            );
        }
        pen.ball(0.0, 0.37, 0.10, hex(0x3a3d4a));
        for y in [0.62, 0.80] {
            pen.disc(0.0, y, 0.04, INK);
        }
    })
});

pub(crate) const HOURGLASS: Cosmetic = worn("Hourglass", Slot::Head, |pen| {
    front(pen, |pen| {
        let y = -1.40;
        let run = (pen.time * 0.25).fract();
        for s in BOTH {
            pen.shape(
                &[
                    (-0.34, y + s * 0.50),
                    (0.34, y + s * 0.50),
                    (0.04, y),
                    (-0.04, y),
                ],
                clear(0xd8f0ff, 0.75),
            );
        }
        let top = 0.44 * (1.0 - run);
        pen.flat(
            &[(-0.66 * top, y - top), (0.66 * top, y - top), (0.0, y)],
            hex(0xf2b84a),
        );
        let low = 0.08 + 0.36 * run;
        pen.flat(
            &[(-0.30, y + 0.46), (0.30, y + 0.46), (0.0, y + 0.46 - low)],
            hex(0xf2b84a),
        );
        pen.ribbon(&[(0.0, y), (0.0, y + 0.44)], 0.03, 0.03, hex(0xf2b84a));
        for s in BOTH {
            pen.rect(-0.44, y + s * 0.55 - 0.06, 0.88, 0.12, hex(0x7a4a26));
        }
    })
});

pub(crate) const GIRAFFE_NECK: Cosmetic = worn("Giraffe hat", Slot::Head, |pen| {
    front(pen, |pen| {
        let hide = hex(0xf0b84e);
        let spot = hex(0x9a5a22);
        let nod = (pen.time * 1.8).sin() * 0.10;
        let head = (0.10 + nod, -2.32);
        pen.line(
            &[(0.0, -0.84), (0.02 + nod * 0.4, -1.60), head],
            0.52,
            0.34,
            hide,
        );
        for (x, y, r) in [
            (-0.10, -1.10, 0.10),
            (0.12, -1.36, 0.09),
            (-0.06, -1.66, 0.08),
            (0.12, -1.92, 0.07),
        ] {
            pen.disc(x + nod * 0.5, y, r, spot);
        }
        for s in BOTH {
            pen.line(
                &[
                    (head.0 + s * 0.10, head.1 - 0.16),
                    (head.0 + s * 0.14, head.1 - 0.42),
                ],
                0.06,
                0.11,
                spot,
            );
            pen.oval(head.0 + s * 0.30, head.1 - 0.10, 0.15, 0.07, s * -0.4, hide);
        }
        pen.oval(head.0 + 0.08, head.1 + 0.04, 0.34, 0.24, 0.15, hide);
        pen.disc(head.0 - 0.02, head.1 - 0.04, 0.05, INK);
        pen.disc(head.0 + 0.32, head.1 + 0.06, 0.03, spot);
    })
});

pub(crate) const SKYSCRAPER: Cosmetic = worn("Skyscraper", Slot::Head, |pen| {
    pen.wear(G::Skyline);
    front(pen, |pen| {
        pen.line(&[(0.0, -1.94), (0.0, -2.42)], 0.07, 0.03, STEEL);
        let on = (pen.time * 2.0).sin() > 0.0;
        pen.disc(0.0, -2.44, 0.07, if on { RED } else { hex(0x6a2a2a) });
    })
});

pub(crate) const KALEIDOSCOPE: Cosmetic = worn("Kaleidoscope", Slot::Face, |pen| {
    front(pen, |pen| {
        let (x, y) = EYE;
        pen.disc(x, y, 0.33, INK);
        for n in 0..8 {
            let a = TAU * n as f32 / 8.0 + pen.time * 0.9;
            let at = |r: f32, off: f32| (x + (a + off).cos() * r, y + (a + off).sin() * r);
            let color = [0xff5a7a, 0xffd23c, 0x5ad6ff, 0x9cf05a][n % 4];
            pen.flat(
                &[(x, y), at(0.28, -0.36), at(0.30, 0.0), at(0.28, 0.36)],
                hex(color),
            );
            pen.flat(&[(x, y), at(0.15, -0.3), at(0.17, 0.3)], hex(0xf4f3ea));
        }
        pen.ring(x, y, 0.33, 0.07, GOLD);
    })
});

pub(crate) const PRISM: Cosmetic = worn("Prism", Slot::Head, |pen| {
    let y = -1.42 + (pen.time * 1.8).sin() * 0.06;
    front(pen, |pen| {
        for (n, color) in [0xff5a5a, 0xffa84a, 0xfff07a, 0x7dffa0, 0x6ad5ff, 0xb48cff]
            .into_iter()
            .enumerate()
        {
            let fan = -0.05 + n as f32 * 0.10;
            pen.ribbon(
                &[(0.10, y), (1.45, y + fan * 2.2)],
                0.05,
                0.16,
                clear(color, 0.75),
            );
        }
        pen.ribbon(&[(-1.45, y + 0.30), (-0.10, y)], 0.07, 0.07, WHITE);
        pen.shape(
            &[(0.0, y - 0.52), (0.52, y + 0.38), (-0.52, y + 0.38)],
            clear(0xdff4ff, 0.92),
        );
        pen.flat(
            &[(0.0, y - 0.38), (0.10, y + 0.28), (-0.36, y + 0.28)],
            clear(0xffffff, 0.9),
        );
    })
});

pub(crate) const PINBALL_BUMPERS: Cosmetic = legs("Pinball bumpers", |pen, leg| {
    limb(pen, leg, INK);
    let (x, y) = leg.foot;
    let hit = (pen.time * 4.0 + leg.side * 1.5).sin().max(0.0);
    pen.oval(x, y + 0.04, 0.44 + 0.05 * hit, 0.27, 0.0, RED);
    pen.oval_flat(x, y - 0.02, 0.31, 0.18, 0.0, WHITE);
    pen.star(x, y - 0.02, 0.15, 5, 0.45, mix(hex(0xffd23c), WHITE, hit));
});

pub(crate) const JACKPOT: Cosmetic = worn("Jackpot", Slot::Head, |pen| {
    pen.wear(G::Slots);
    front(pen, |pen| {
        for n in 0..7 {
            if ((pen.time * 6.0) as usize + n).is_multiple_of(2) {
                pen.disc(-0.60 + n as f32 * 0.20, -0.86, 0.05, hex(0x8a3020));
            }
        }
    })
});

pub(crate) const MEGAPHONE: Cosmetic = worn("Megaphone", Slot::Arms, |pen| {
    front(pen, |pen| {
        glove(pen, 1.0, 0.24, 0.85, hex(0xf2c49b));
        let push = (pen.time * 6.0).sin() * 0.03;
        pen.shape(
            &[
                (0.72, 0.02),
                (0.72, 0.26),
                (1.62 + push, 0.56),
                (1.62 + push, -0.30),
            ],
            hex(0xff7a2e),
        );
        pen.oval(1.62 + push, 0.13, 0.12, 0.44, 0.0, WHITE);
        for n in 1..3 {
            let r = 0.20 + n as f32 * 0.18 + push * 3.0;
            let arc: Vec<At> = (-3..=3)
                .map(|k| k as f32 * 0.22)
                .map(|a| (1.66 + a.cos() * r, 0.13 + a.sin() * r * 1.4))
                .collect();
            pen.ribbon(&arc, 0.05, 0.05, clear(0xffe08a, 0.8));
        }
    })
});

pub(crate) const MEDALS: Cosmetic = worn("A chest full of medals", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.band(0.18, 0.70, hex(0x24407a));
        for (n, color) in [0xf5c242, 0xc8d0d8, 0xd08a4a, 0xf5c242]
            .into_iter()
            .enumerate()
        {
            let x = -0.48 + n as f32 * 0.32;
            let swing = (pen.time * 3.0 + n as f32).sin() * 0.03;
            pen.ribbon(
                &[(x, 0.32), (x + swing, 0.52)],
                0.14,
                0.10,
                if n % 2 == 0 { RED } else { WHITE },
            );
            pen.ball(x + swing, 0.60, 0.12, hex(color));
        }
    })
});

pub(crate) const STUNT_HELMET: Cosmetic =
    worn("Stunt helmet", Slot::Head, |pen| pen.wear(G::Stunt));

pub(crate) const REFEREE_KIT: Cosmetic = worn("Referee's kit", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.band(0.18, 0.70, WHITE);
        for n in 0..5 {
            let x = -0.64 + n as f32 * 0.32;
            pen.ribbon(&[(x, 0.28), (x * 0.92, 0.86)], 0.13, 0.13, INK);
        }
        neck(pen, RED, 0.50);
        pen.ball(0.02, 0.58, 0.13, STEEL);
        pen.rect(0.05, 0.47, 0.20, 0.10, STEEL);
    })
});

pub(crate) const PUPPY_EARS: Cosmetic = worn("Puppy ears", Slot::Head, |pen| {
    let fur = hex(0xc98f5a);
    if pen.behind {
        let wag = (pen.time * 12.0).sin() * 0.22;
        pen.line(&[(0.7, 0.4), (1.24, 0.10 + wag)], 0.24, 0.14, fur);
        return;
    }
    for s in BOTH {
        let flop = (pen.time * 3.0 + s).sin() * 0.05;
        pen.line(
            &[
                (s * 0.52, -0.86),
                (s * 0.94, -0.66),
                (s * 1.10, -0.10 + flop),
            ],
            0.30,
            0.44,
            fur,
        );
    }
    pen.oval(0.0, 0.0, 0.13, 0.10, 0.0, INK);
});

pub(crate) const SLINGSHOT: Cosmetic = worn("Slingshot", Slot::Arms, |pen| {
    front(pen, |pen| {
        let pull = (pen.time * 1.6).fract();
        let back = if pull < 0.7 { pull * 0.5 } else { 0.0 };
        glove(pen, 1.0, 0.26, 0.85, hex(0xf2c49b));
        let wood = hex(0x8a5a2e);
        pen.line(&[(1.26, 0.40), (1.26, -0.16)], 0.13, 0.12, wood);
        for s in BOTH {
            pen.line(&[(1.26, -0.14), (1.26 + s * 0.24, -0.56)], 0.12, 0.10, wood);
            pen.line(
                &[(1.26 + s * 0.24, -0.52), (1.26, -0.46 + back)],
                0.05,
                0.05,
                hex(0xd8583a),
            );
        }
        pen.ball(1.26, -0.48 + back, 0.10, hex(0x8d8f95));
    })
});

pub(crate) const YELLOW_JERSEY: Cosmetic = worn("Yellow jersey", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.band(0.18, 0.70, hex(0xffd23c));
        let one = [(0.4, 0.8), (1.0, 0.0), (1.0, 4.0)];
        strokes(pen, 0.0, 0.54, 0.11, &one, INK);
        for s in BOTH {
            pen.ribbon(&[(s * 0.50, 0.40), (s * 0.44, 0.78)], 0.07, 0.07, WHITE);
        }
    })
});

pub(crate) const RED_CLOTH: Cosmetic = worn("Red cloth", Slot::Arms, |pen| {
    front(pen, |pen| {
        let wave = |n: f32| (pen.time * 4.0 + n).sin() * 0.07;
        pen.line(&[(0.98, -0.14), (1.86, -0.22)], 0.07, 0.07, hex(0x7a4a26));
        pen.shape(
            &[
                (1.02, -0.12),
                (1.84, -0.20),
                (1.94 + wave(0.0), 0.80),
                (1.62, 0.70 + wave(1.0)),
                (1.34, 0.86 + wave(2.0)),
                (1.02 + wave(3.0), 0.74),
            ],
            RED,
        );
        pen.ribbon(
            &[(1.32, -0.08), (1.30 + wave(1.5), 0.70)],
            0.04,
            0.05,
            hex(0x971d1d),
        );
        glove(pen, 1.0, -0.06, 0.75, hex(0xf2c49b));
    })
});

pub(crate) const MATADOR_HAT: Cosmetic =
    worn("Matador's hat", Slot::Head, |pen| pen.wear(G::Matador));

pub(crate) const BULL_HORNS: Cosmetic = worn("Grabbed by the horns", Slot::Head, |pen| {
    if pen.behind {
        glow(pen, 0.0, -0.4, 1.8, 0xff5a4a);
        return;
    }
    pen.wear(G::Bull);
    pen.ring(0.0, 0.14, 0.14, 0.05, GOLD);
    let puff = (pen.time * 1.1).fract();
    for s in BOTH {
        pen.disc(
            s * (0.20 + puff * 0.5),
            0.10 + puff * 0.1,
            0.05 + puff * 0.10,
            clear(0xffffff, 0.7 * (1.0 - puff)),
        );
    }
});

// ---- Keepers

pub(crate) const BEDDING: Cosmetic = worn("Clean sheets", Slot::Back, |pen| {
    if pen.behind {
        cape(pen, hex(0xf2f5fa), hex(0xc4d2e6), 1.36);
        return;
    }
    for s in BOTH {
        pen.line(
            &[(s * 0.88, -0.36), (s * 0.30, 0.22)],
            0.12,
            0.10,
            hex(0xf2f5fa),
        );
        // Held with clothes pegs.
        pen.rect(s * 0.60 - 0.05, -0.30, 0.10, 0.28, hex(0xd6a45c));
    }
});

pub(crate) const SPHINX: Cosmetic = worn("Riddle of the sphinx", Slot::Head, |pen| {
    if pen.behind {
        glow(pen, 0.0, -0.3, 2.3, 0xffd98a);
        pen.wear(G::Sphinx);
        let beat = 0.40 + (pen.time * 2.2).sin() * 0.08;
        for s in BOTH {
            wing(pen, s, beat, 1.55, 7, [hex(0xf2b93a), hex(0x2458b8)]);
        }
        return;
    }
    pen.wear(G::Sphinx);
});

pub(crate) const CRYSTAL_BALL: Cosmetic = worn("Crystal ball", Slot::Head, |pen| {
    pen.wear(G::Crystal);
    front(pen, |pen| {
        for n in 0..3 {
            let a = pen.time * 1.1 + n as f32 * 2.1;
            pen.oval_flat(
                a.cos() * 0.18,
                -1.44 + (a * 1.3).sin() * 0.16,
                0.20,
                0.10,
                a,
                clear(0xf1e6ff, 0.55),
            );
        }
        // There is a football in there.
        pen.disc(0.0, -1.44, 0.13, WHITE);
        pen.disc(0.0, -1.44, 0.055, INK);
        pen.oval_flat(-0.20, -1.66, 0.13, 0.06, -0.7, clear(0xffffff, 0.8));
    })
});

pub(crate) const SHUTTER: Cosmetic = worn("Roller shutter", Slot::Body, |pen| {
    front(pen, |pen| {
        for n in 0..5 {
            let tone = if n % 2 == 0 {
                hex(0xa9b6c0)
            } else {
                hex(0x8797a3)
            };
            pen.band(0.20 + n as f32 * 0.14, 0.13, tone);
        }
        pen.rect(-0.16, 0.76, 0.32, 0.10, hex(0x3a4048));
    })
});

pub(crate) const TRAMPOLINE: Cosmetic = legs("Trampoline shoes", |pen, leg| {
    limb(pen, leg, INK);
    let (x, y) = leg.foot;
    let squash = (pen.time * 6.0 + leg.side).sin() * 0.05;
    for k in [-0.22, 0.0, 0.22] {
        pen.line(
            &[
                (x + k, y + 0.06),
                (x + k + 0.06, y + 0.17),
                (x + k, y + 0.30 + squash),
            ],
            0.05,
            0.05,
            STEEL,
        );
    }
    pen.oval(x, y + 0.02, 0.42, 0.12, 0.0, hex(0x2f62c9));
    pen.oval_flat(x, y, 0.30, 0.07, 0.0, INK);
});

pub(crate) const RUBBER_ARMS: Cosmetic = worn("Rubber arms", Slot::Arms, |pen| {
    for s in BOTH {
        let wave = (pen.time * 4.0 + s).sin() * 0.16;
        let arm = [
            (s * 0.70, 0.22),
            (s * 1.24, 0.30 + wave),
            (s * 1.62, -0.24 - wave),
            (s * 1.92, -0.66 + wave),
        ];
        if pen.behind {
            pen.line(&arm, 0.24, 0.18, hex(0xff8a5a));
        } else {
            let (x, y) = arm[3];
            for k in [-0.5, 0.0, 0.5] {
                pen.oval(
                    x + s * 0.10 + k * 0.24,
                    y - 0.20,
                    0.08,
                    0.14,
                    k * 0.6,
                    hex(0xff8a5a),
                );
            }
            pen.ball(x, y, 0.20, hex(0xff8a5a));
        }
    }
});

pub(crate) const CATAPULT: Cosmetic = worn("Catapult", Slot::Back, |pen| {
    if pen.behind {
        let wood = hex(0x8a5a2e);
        let swing = ((pen.time * 0.7).fract() * 3.0).min(1.0);
        let tip = turned((0.0, -1.85), 1.05 - swing * 1.35);
        pen.line(&[(0.0, 0.10), tip], 0.18, 0.13, wood);
        pen.oval(tip.0, tip.1, 0.36, 0.20, 1.05 - swing * 1.35, hex(0x5f3b1b));
        pen.ball(tip.0, tip.1 - 0.10, 0.20, WHITE);
        for s in BOTH {
            pen.line(&[(s * 1.10, 1.05), (0.0, -0.40)], 0.15, 0.13, wood);
        }
    }
});

pub(crate) const WHITE_TOWEL: Cosmetic = worn("White towel", Slot::Body, |pen| {
    front(pen, |pen| {
        pen.band(0.14, 0.22, WHITE);
        for s in BOTH {
            pen.shape(
                &[
                    (s * 0.32, 0.20),
                    (s * 0.66, 0.16),
                    (s * 0.66, 0.92),
                    (s * 0.36, 0.98),
                ],
                WHITE,
            );
            pen.ribbon(
                &[(s * 0.38, 0.78), (s * 0.64, 0.74)],
                0.06,
                0.06,
                hex(0x5ab8d8),
            );
        }
    })
});

pub(crate) const POKER_FACE: Cosmetic = worn("Ace up the sleeve", Slot::Arms, |pen| {
    front(pen, |pen| {
        for (n, tilt) in [-0.45_f32, -0.10, 0.25].into_iter().enumerate() {
            let at = |x: f32, y: f32| {
                let p = turned((x, y), tilt);
                (1.22 + p.0, 0.24 + p.1)
            };
            pen.shape(
                &[
                    at(-0.17, -0.76),
                    at(0.17, -0.76),
                    at(0.17, -0.22),
                    at(-0.17, -0.22),
                ],
                WHITE,
            );
            let mark = at(0.0, -0.50);
            pen.star(mark.0, mark.1, 0.10, 4, 0.5, if n == 1 { INK } else { RED });
        }
        glove(pen, 1.0, 0.26, 0.85, hex(0x3fa860));
    })
});

pub(crate) const SPIRAL_EYES: Cosmetic = worn("Look into my eyes", Slot::Face, |pen| {
    front(pen, |pen| {
        for s in BOTH {
            pen.disc(s * 0.36, EYE.1, 0.33, WHITE);
            let spiral: Vec<At> = (0..26)
                .map(|n| n as f32 / 25.0)
                .map(|t| {
                    let a = t * 13.0 - pen.time * 4.0;
                    (s * 0.36 + a.cos() * t * 0.29, EYE.1 + a.sin() * t * 0.29)
                })
                .collect();
            pen.ribbon(&spiral, 0.03, 0.07, hex(0x8a2be2));
            pen.ring(s * 0.36, EYE.1, 0.33, 0.06, INK);
        }
    })
});

pub(crate) const SERGEANT_CAP: Cosmetic = worn("Sergeant's hat", Slot::Head, |pen| {
    front(pen, |pen| {
        let khaki = hex(0x8a7a4a);
        pen.oval(0.0, -0.72, 1.30, 0.20, 0.0, khaki);
        pen.shape(
            &[
                (-0.62, -0.76),
                (-0.52, -1.40),
                (0.0, -1.24),
                (0.52, -1.40),
                (0.62, -0.76),
            ],
            khaki,
        );
        pen.rect(-0.62, -0.92, 1.24, 0.14, hex(0x4a3f22));
        pen.disc(0.0, -1.04, 0.10, GOLD);
    })
});

pub(crate) const GENERAL_HAT: Cosmetic =
    worn("General's hat", Slot::Head, |pen| pen.wear(G::General));

// ---- The dragon. Until the last step it takes no side.

const SCALE: u32 = 0x3f8f6a;
const BELLY: u32 = 0xe0b04a;
const HORN: u32 = 0xf3ead2;

pub(crate) const EMBER: Cosmetic = legs("Smouldering shoes", |pen, leg| {
    let (x, y) = leg.foot;
    embers(pen, x, y + 0.10, 1.05, &[0xff7a2e, 0xffc24a, 0xfff2b0]);
    limb(pen, leg, INK);
    pen.ribbon(&[along(leg, 0.45), leg.foot], 0.38, 0.34, hex(SCALE));
    shoe(pen, leg, hex(SCALE), hex(0xff8a3a));
    for n in 0..3 {
        let toe = x + (n as f32 - 1.0) * 0.22 + leg.side * 0.06;
        pen.shape(
            &[
                (toe - 0.07, y + 0.12),
                (toe, y + 0.34),
                (toe + 0.07, y + 0.12),
            ],
            hex(HORN),
        );
    }
});

fn dragon_tail(pen: &Pen, scale: Color, tip: Color) {
    let wag = (pen.time * 2.6).sin() * 0.20;
    let tail = [
        (0.45, 0.66),
        (1.20, 0.98),
        (1.72, 0.58 + wag * 0.5),
        (1.86, 0.02 + wag),
    ];
    pen.line(&tail, 0.52, 0.10, scale);
    pen.star(1.88, -0.10 + wag, 0.26, 3, 0.35, tip);
}

pub(crate) const DRAGON_HEART: Cosmetic = worn("Dragon heart", Slot::Body, |pen| {
    if pen.behind {
        dragon_tail(pen, hex(SCALE), hex(BELLY));
        return;
    }
    let beat = 0.5 + 0.5 * (pen.time * 5.0).sin().max(0.0);
    for n in 0..4 {
        pen.band(
            0.20 + n as f32 * 0.17,
            0.16,
            if n % 2 == 0 {
                hex(SCALE)
            } else {
                hex(0x34785a)
            },
        );
    }
    glow(pen, 0.0, 0.54, 0.30 + 0.20 * beat, 0xff8a3a);
    pen.shape(
        &[
            (0.0, 0.80),
            (-0.24, 0.54),
            (-0.22, 0.38),
            (-0.08, 0.36),
            (0.0, 0.46),
            (0.08, 0.36),
            (0.22, 0.38),
            (0.24, 0.54),
        ],
        mix(hex(0xff6a2e), hex(0xffe08a), beat),
    );
});

fn leather_wing(pen: &Pen, s: f32, flap: f32, size: f32, skin: Color, bone: Color) {
    let root = (s * 0.50, -0.30);
    let elbow = (s * 1.05 * size, -1.05 * size - flap * 0.4);
    let tips = [
        (s * 2.05 * size, -1.35 * size - flap),
        (s * 2.10 * size, -0.35 * size - flap * 0.6),
        (s * 1.60 * size, 0.42 * size),
    ];
    pen.shape(
        &[
            root,
            elbow,
            tips[0],
            (s * 1.72 * size, -0.74 * size - flap * 0.6),
            tips[1],
            (s * 1.50 * size, -0.06 * size),
            tips[2],
            (s * 0.90 * size, 0.18),
        ],
        skin,
    );
    pen.line(&[root, elbow], 0.17, 0.12, bone);
    for tip in tips {
        pen.line(&[elbow, tip], 0.09, 0.03, bone);
    }
    pen.shape(
        &[
            (elbow.0 - s * 0.05, elbow.1),
            (elbow.0, elbow.1 - 0.26),
            (elbow.0 + s * 0.08, elbow.1),
        ],
        hex(HORN),
    );
}

pub(crate) const DRAGON_SOUL: Cosmetic = worn("Dragon soul", Slot::Head, |pen| {
    let flap = (pen.time * 3.0).sin() * 0.20;
    if pen.behind {
        glow(pen, 0.0, -0.2, 1.9, 0xff9a4a);
        for s in BOTH {
            leather_wing(pen, s, flap, 0.86, hex(0x2f7458), hex(SCALE));
        }
        dragon_tail(pen, hex(SCALE), hex(BELLY));
        return;
    }
    pen.wear(G::Soul);
});

pub(crate) const DRAGON_OF_LIGHT: Cosmetic = worn("Dragon of Light", Slot::Back, |pen| {
    let flap = (pen.time * 2.4).sin() * 0.16;
    let (white, gold, sky) = (hex(0xfffbef), hex(0xffd75a), hex(0x9fe6ff));
    if pen.behind {
        for n in 0..12 {
            let a = pen.time * 0.35 + TAU * n as f32 / 12.0;
            let ray = |r: f32, off: f32| ((a + off).cos() * r, -0.25 + (a + off).sin() * r);
            pen.flat(
                &[ray(0.7, 0.0), ray(2.5, -0.07), ray(2.5, 0.07)],
                clear(0xfff2b0, 0.30),
            );
        }
        glow(pen, 0.0, -0.2, 2.2, 0xfff2b0);
        for s in BOTH {
            wing(pen, s, 0.55 + flap, 2.25, 9, [white, sky]);
            wing(pen, s, -0.35 - flap * 0.6, 1.55, 6, [white, gold]);
        }
        dragon_tail(pen, white, gold);
        return;
    }
    pen.wear(G::Light);
    // The stone on the forehead, and sparks that rise.
    let shine = 0.35 + 0.35 * (pen.time * 3.0).sin();
    pen.star(0.0, -0.84, 0.30 * shine, 4, 0.22, WHITE);
    for n in 0..5 {
        let t = (pen.time * 0.6 + n as f32 / 5.0).fract();
        let x = (n as f32 * 2.4).sin() * 1.3;
        pen.star(x, 1.0 - t * 2.6, 0.12 * (1.0 - t), 4, 0.25, hex(0xfff2b0));
    }
});

pub(crate) const DRAGON_OF_DARKNESS: Cosmetic = worn("Dragon of Darkness", Slot::Back, |pen| {
    let flap = (pen.time * 1.7).sin() * 0.16;
    let (black, violet) = (hex(0x23202e), hex(0x9a4dff));
    if pen.behind {
        glow(pen, 0.0, 0.0, 2.3, 0x7a2be2);
        for n in 0..7 {
            let x = -1.35 + n as f32 * 0.45;
            pen.flame(x, 1.15, 0.52, 1.5, n as f32, hex(0x4a1f8f));
            pen.flame(x, 1.15, 0.28, 0.85, n as f32 + 0.5, violet);
        }
        for s in BOTH {
            leather_wing(pen, s, flap, 1.12, hex(0x4a2470), black);
        }
        dragon_tail(pen, black, violet);
        return;
    }
    pen.wear(G::Dark);
    let heat = 0.55 + 0.45 * (pen.time * 2.6).sin();
    let fire = mix(violet, hex(0xff7adf), heat);
    for s in BOTH {
        // Eyes that glow under the helmet.
        pen.shape(
            &[(s * 0.12, -0.18), (s * 0.54, -0.34), (s * 0.48, -0.10)],
            fire,
        );
    }
});
