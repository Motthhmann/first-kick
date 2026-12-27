//! What the nine teams with a ground of their own wear. One body radius is 1, the eyes
//! are at 0.31 to each side and 0.22 up.
use crate::pen::{At, Pen, mix};
use crate::ui::fade;
use crate::*;

const fn hex(color: u32) -> Color {
    Color::from_hex(color)
}

pub(crate) fn draw(boss: usize, center: Vec2, radius: f32, behind: bool) {
    const ALL: [fn(&Pen); 9] = [
        bin_man,
        gnome,
        gull,
        engine,
        yeti,
        dodgem,
        stray,
        dragon,
        lamplighter,
    ];
    Pen::on(center, radius, behind, |pen| ALL[boss % ALL.len()](pen));
}

const SIDES: [f32; 2] = [-1.0, 1.0];

fn bin_man(pen: &Pen) {
    if pen.behind {
        // The bag they were carrying when the whistle went.
        pen.oval(0.86, 0.34, 0.52, 0.60, 0.3, hex(0x2a2d31));
        pen.line(&[(0.72, -0.18), (0.62, -0.34)], 0.14, 0.05, hex(0x2a2d31));
        return;
    }
    pen.band(0.30, 0.42, hex(0xff8a2c));
    pen.band(0.44, 0.14, hex(0xeef2dc));
    let steel = hex(0x9aa4a8);
    pen.oval(0.0, -0.72, 0.98, 0.30, 0.0, steel);
    pen.dome(0.0, -0.72, 0.80, 0.46, mix(steel, WHITE, 0.15));
    for x in [-0.42, 0.0, 0.42] {
        pen.ribbon(&[(x, -0.78), (x * 0.7, -1.06)], 0.05, 0.05, hex(0x6d777b));
    }
    pen.line(
        &[(-0.18, -1.14), (-0.14, -1.32), (0.14, -1.32), (0.18, -1.14)],
        0.10,
        0.10,
        hex(0x5b6468),
    );
}

fn gnome(pen: &Pen) {
    if pen.behind {
        return;
    }
    let white = hex(0xf4f1e8);
    // The beard first, the moustache over it.
    pen.shape(
        &[
            (-0.72, 0.10),
            (-0.62, 0.62),
            (-0.30, 0.96),
            (0.0, 1.24),
            (0.30, 0.96),
            (0.62, 0.62),
            (0.72, 0.10),
            (0.0, 0.26),
        ],
        white,
    );
    for x in SIDES {
        pen.oval(x * 0.26, 0.20, 0.30, 0.15, x * 0.35, white);
    }
    pen.ball(0.0, 0.05, 0.17, hex(0xf0a184));
    let sway = (pen.time * 2.0).sin() * 0.06;
    let red = hex(0xd8443a);
    pen.shape(
        &[
            (-0.92, -0.42),
            (-0.60, -0.98),
            (-0.22, -1.56),
            (0.22 + sway, -1.98),
            (0.28, -1.40),
            (0.62, -0.92),
            (0.92, -0.42),
            (0.0, -0.58),
        ],
        red,
    );
    pen.ribbon(
        &[(-0.58, -0.80), (-0.20, -1.34), (0.12, -1.72)],
        0.12,
        0.04,
        mix(red, WHITE, 0.3),
    );
}

fn gull(pen: &Pen) {
    if pen.behind {
        let flap = (pen.time * 6.0).sin() * 0.20;
        for x in SIDES {
            let at = |a: f32, b: f32, share: f32| (x * a, b - flap * share);
            pen.shape(
                &[
                    at(0.60, -0.40, 0.0),
                    at(1.30, -0.76, 0.7),
                    at(1.92, -0.54, 1.4),
                    at(1.62, -0.10, 1.0),
                    at(1.20, 0.28, 0.5),
                    at(0.64, 0.44, 0.0),
                ],
                hex(0xe9edef),
            );
            pen.shape(
                &[
                    at(1.46, -0.72, 0.9),
                    at(1.98, -0.56, 1.45),
                    at(1.66, -0.12, 1.05),
                ],
                hex(0x59636b),
            );
        }
        return;
    }
    for (x, tall) in [(-0.16, 0.28), (0.02, 0.38), (0.20, 0.26)] {
        pen.line(&[(x, -0.90), (x * 1.5, -0.95 - tall)], 0.13, 0.05, WHITE);
    }
    let beak = hex(0xf5a83a);
    pen.shape(
        &[
            (-0.26, 0.04),
            (0.26, 0.04),
            (0.10, 0.42),
            (0.0, 0.52),
            (-0.10, 0.42),
        ],
        beak,
    );
    pen.ribbon(&[(-0.20, 0.18), (0.20, 0.18)], 0.05, 0.05, hex(0xa9651c));
    // Not their chip.
    pen.line(&[(-0.10, 0.34), (0.46, 0.50)], 0.13, 0.13, hex(0xf7d774));
    for x in SIDES {
        pen.ribbon(
            &[(x * 0.12, -0.52), (x * 0.52, -0.38)],
            0.09,
            0.05,
            hex(0x4a545b),
        );
    }
}

fn engine(pen: &Pen) {
    if pen.behind {
        for n in 0..4 {
            let t = (pen.time * 0.7 + n as f32 * 0.25).fract();
            let at = (0.42 + 0.5 * t, -1.52 - 0.9 * t);
            pen.disc(
                at.0,
                at.1,
                0.16 + 0.30 * t,
                fade(hex(0xe6e2d8), 0.75 * (1.0 - t)),
            );
        }
        return;
    }
    // Chimney, cap and the buffer beam.
    let iron = hex(0x353b42);
    pen.shape(
        &[(0.28, -0.80), (0.32, -1.34), (0.56, -1.34), (0.60, -0.70)],
        iron,
    );
    pen.rect(0.22, -1.46, 0.44, 0.16, hex(0xc98a3a));
    pen.dome(-0.06, -0.52, 0.88, 0.52, hex(0x4a6c94));
    for x in [-0.52, -0.22, 0.08] {
        pen.ribbon(&[(x, -0.62), (x * 0.8, -0.92)], 0.05, 0.05, hex(0xdfe7ee));
    }
    pen.line(
        &[(-0.86, -0.50), (0.0, -0.40), (0.74, -0.50)],
        0.13,
        0.13,
        hex(0x2f4764),
    );
    pen.band(0.46, 0.24, hex(0xc93a30));
    for x in SIDES {
        pen.ball(x * 0.50, 0.60, 0.17, hex(0xb9bec2));
    }
    pen.ball(0.0, 0.30, 0.15, hex(0xffe08a));
}

fn yeti(pen: &Pen) {
    let fur = hex(0xeef5f8);
    if pen.behind {
        pen.star(0.0, 0.02, 1.34, 17, 0.80, mix(fur, hex(0x7fa3b8), 0.35));
        pen.star(0.0, 0.0, 1.22, 15, 0.82, fur);
        return;
    }
    for x in SIDES {
        pen.line(
            &[(x * 0.62, -0.72), (x * 0.98, -1.00), (x * 0.96, -1.38)],
            0.26,
            0.06,
            hex(0xc9b48f),
        );
    }
    let tufts: [At; 5] = [
        (-0.62, -0.62),
        (-0.30, -0.50),
        (0.02, -0.46),
        (0.34, -0.50),
        (0.64, -0.62),
    ];
    for (n, (x, y)) in tufts.into_iter().enumerate() {
        let sway = (pen.time * 2.4 + n as f32).sin() * 0.03;
        pen.line(
            &[(x * 0.8, -0.98), (x * 0.95, -0.74), (x + sway, y)],
            0.34,
            0.08,
            fur,
        );
    }
    pen.oval(0.0, 0.36, 0.42, 0.18, 0.0, hex(0x35505f));
    for x in SIDES {
        pen.flat(
            &[(x * 0.28, 0.24), (x * 0.12, 0.24), (x * 0.20, 0.46)],
            WHITE,
        );
    }
}

fn dodgem(pen: &Pen) {
    if pen.behind {
        pen.line(&[(0.46, 0.0), (0.62, -1.76)], 0.09, 0.05, hex(0x9aa4a8));
        let spark = (pen.time * 17.0).sin() > 0.2;
        if spark {
            pen.star(0.63, -1.80, 0.26, 7, 0.4, hex(0xffe27a));
        }
        pen.oval(0.0, 0.52, 1.36, 0.72, 0.0, hex(0x24262c));
        return;
    }
    // A thick rubber ring, a bonnet and two lamps.
    pen.line(
        &[
            (-1.22, 0.34),
            (-1.02, 0.80),
            (-0.52, 1.06),
            (0.0, 1.14),
            (0.52, 1.06),
            (1.02, 0.80),
            (1.22, 0.34),
        ],
        0.30,
        0.30,
        hex(0x2b2d34),
    );
    pen.band(0.34, 0.40, hex(0xf2c14e));
    pen.star(0.0, 0.56, 0.24, 5, 0.45, hex(0xf7efdc));
    for x in SIDES {
        pen.ball(x * 0.62, 0.60, 0.15, hex(0xfff3c4));
    }
    pen.dome(0.0, -0.46, 0.94, 0.66, hex(0x4fb3bf));
    pen.ribbon(&[(0.0, -1.10), (0.0, -0.56)], 0.20, 0.24, hex(0xf7efdc));
}

fn stray(pen: &Pen) {
    let coat = hex(0x2c2b3a);
    if pen.behind {
        let sway = (pen.time * 2.6).sin() * 0.24;
        pen.line(
            &[
                (0.66, 0.62),
                (1.12, 0.40),
                (1.30 + sway * 0.4, -0.10),
                (1.18 + sway, -0.58),
                (1.36 + sway * 1.3, -0.90),
            ],
            0.24,
            0.14,
            coat,
        );
        return;
    }
    for x in SIDES {
        pen.shape(
            &[(x * 0.24, -0.88), (x * 0.86, -0.50), (x * 0.86, -1.34)],
            coat,
        );
        pen.flat(
            &[(x * 0.42, -0.86), (x * 0.76, -0.66), (x * 0.76, -1.10)],
            hex(0xe58fa0),
        );
    }
    pen.oval(0.0, 0.22, 0.34, 0.22, 0.0, hex(0xe9e4ee));
    pen.flat(&[(-0.11, 0.06), (0.11, 0.06), (0.0, 0.19)], hex(0xe58fa0));
    for x in SIDES {
        for (n, y) in [0.10, 0.24, 0.38].into_iter().enumerate() {
            let tip = (x * 1.14, y + (n as f32 - 1.0) * 0.14);
            pen.ribbon(&[(x * 0.34, 0.20), tip], 0.05, 0.02, hex(0xe9e4ee));
        }
    }
    // A torn ear and a collar with somebody else's name on it.
    pen.flat(
        &[(0.90, -1.16), (0.66, -1.02), (0.90, -0.92)],
        hex(0x565470),
    );
    pen.band(0.56, 0.16, hex(0xd8443a));
    pen.ball(0.0, 0.78, 0.14, hex(0xf2c14e));
}

fn dragon(pen: &Pen) {
    let scale = hex(0x9c2f22);
    if pen.behind {
        let flap = (pen.time * 3.2).sin() * 0.14;
        for x in SIDES {
            let at = |a: f32, b: f32| (x * a, b - flap * (a - 0.5));
            pen.shape(
                &[
                    at(0.50, -0.30),
                    at(1.10, -1.24),
                    at(2.02, -1.06),
                    at(1.72, -0.52),
                    at(1.80, 0.02),
                    at(1.30, -0.10),
                    at(1.06, 0.40),
                    at(0.60, 0.30),
                ],
                hex(0x5e1b18),
            );
            for tip in [at(2.02, -1.06), at(1.80, 0.02), at(1.06, 0.40)] {
                pen.ribbon(&[at(1.10, -1.20), tip], 0.09, 0.04, scale);
            }
        }
        pen.line(
            &[(-0.5, 0.8), (-1.10, 1.06), (-1.44, 0.70)],
            0.34,
            0.08,
            scale,
        );
        return;
    }
    for x in SIDES {
        pen.line(
            &[(x * 0.44, -0.76), (x * 0.74, -1.18), (x * 0.60, -1.62)],
            0.28,
            0.05,
            hex(0xe8d6b0),
        );
        pen.ribbon(
            &[(x * 0.10, -0.42), (x * 0.56, -0.56)],
            0.14,
            0.09,
            hex(0x3a0f0e),
        );
    }
    for n in 0..3 {
        let y = -1.06 + n as f32 * 0.16;
        let w = 0.13 + n as f32 * 0.03;
        pen.shape(
            &[(-w, y + 0.18), (0.0, y - 0.20), (w, y + 0.18)],
            hex(0xf2a33c),
        );
    }
    // A snout, and what comes out of it.
    pen.oval(0.0, 0.30, 0.46, 0.27, 0.0, mix(scale, WHITE, 0.14));
    for x in SIDES {
        pen.disc(x * 0.17, 0.22, 0.07, hex(0x2a0a0a));
        let t = (pen.time * 0.9 + x * 0.25).fract();
        let at = (x * (0.20 + 0.36 * t), 0.16 - 0.60 * t);
        pen.disc(
            at.0,
            at.1,
            0.07 + 0.13 * t,
            fade(hex(0xd9d2cc), 0.6 * (1.0 - t)),
        );
    }
    pen.band(0.62, 0.14, hex(0xe9c07a));
}

fn lamplighter(pen: &Pen) {
    let wing = hex(0xd9c49a);
    if pen.behind {
        let flap = 1.0 - 0.16 * (0.5 + 0.5 * (pen.time * 7.0).sin());
        for x in SIDES {
            let at = |a: f32, b: f32| (x * a * flap, b);
            pen.shape(
                &[
                    at(0.3, 0.2),
                    at(1.36, 0.10),
                    at(1.50, 0.78),
                    at(0.92, 1.16),
                    at(0.3, 0.7),
                ],
                mix(wing, hex(0x6d4d2e), 0.35),
            );
            pen.shape(
                &[
                    at(0.3, -0.52),
                    at(1.20, -1.26),
                    at(1.98, -1.02),
                    at(1.76, -0.10),
                    at(1.02, 0.34),
                    at(0.3, 0.3),
                ],
                wing,
            );
            let (ex, ey) = at(1.34, -0.56);
            pen.disc(ex, ey, 0.28, hex(0x6d4d2e));
            pen.disc(ex, ey, 0.19, hex(0xf2c14e));
            pen.disc(ex, ey, 0.09, hex(0x2a1c12));
        }
        return;
    }
    for x in SIDES {
        let stem = [(x * 0.26, -0.88), (x * 0.52, -1.32), (x * 0.98, -1.58)];
        pen.ribbon(&stem, 0.09, 0.05, hex(0x4a3422));
        for n in 0..4 {
            let share = 0.35 + n as f32 * 0.2;
            let from = (x * (0.34 + 0.62 * share), -0.98 - 0.58 * share);
            pen.ribbon(
                &[from, (from.0 + x * 0.05, from.1 + 0.24)],
                0.06,
                0.03,
                hex(0x6d4d2e),
            );
        }
    }
    // A ruff, and the lamp they came for.
    for n in 0..7 {
        let x = (n as f32 - 3.0) * 0.24;
        pen.oval(
            x,
            0.60 + 0.06 * (3.0 - (n as f32 - 3.0).abs()),
            0.19,
            0.17,
            0.0,
            hex(0xf2e6cc),
        );
    }
    let glow = 0.75 + 0.25 * (pen.time * 5.0).sin();
    pen.disc(0.0, 1.02, 0.46, fade(hex(0xffd873), 0.28 * glow));
    pen.rect(-0.17, 0.82, 0.34, 0.40, hex(0x3a2f28));
    pen.oval_flat(
        0.0,
        1.02,
        0.12,
        0.16,
        0.0,
        mix(hex(0xffc64a), WHITE, 0.4 * glow),
    );
}
