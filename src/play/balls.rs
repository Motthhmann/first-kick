//! The match ball. It is a real ball, painted point by point and lit from the top left, so
//! it rolls the way it moves. Everything that flies with it is here too: its shadow, its
//! trail and where a high one comes down. A new skin is one more entry in `SKINS`.
use crate::pen::mix;
use crate::ui::{ACCENT, draw_label, fade};
use crate::*;
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) struct Skin {
    pub(crate) name: &'static str,
    pub(crate) detail: &'static str,
    // The color at a point one away from the middle.
    paint: fn(Vec3) -> Vec3,
    // How much light it throws back, from 0 to 1.
    gloss: f32,
}

const fn skin(
    name: &'static str,
    detail: &'static str,
    paint: fn(Vec3) -> Vec3,
    gloss: f32,
) -> Skin {
    Skin {
        name,
        detail,
        paint,
        gloss,
    }
}

pub(crate) const SKINS: [Skin; 15] = [
    skin(
        "Classic",
        "Twelve black patches, twenty white ones.",
        classic,
        0.5,
    ),
    skin(
        "Old leather",
        "Heavy when wet. Your grandad headed it anyway.",
        leather,
        0.2,
    ),
    skin(
        "Midnight",
        "For kick-offs nobody should be awake for.",
        midnight,
        0.6,
    ),
    skin("Beach ball", "Goes wherever the wind says.", beach, 0.7),
    skin("Tennis ball", "Somebody's dog wants it back.", tennis, 0.05),
    skin("Basketball", "Wrong sport, right shape.", basketball, 0.25),
    skin("Eight ball", "Do not put this one away first.", eight, 1.0),
    skin("Candy", "Already been licked.", candy, 0.9),
    skin("Cheese", "Full of holes, like some defences.", cheese, 0.3),
    skin("Moon", "One small kick.", moon, 0.05),
    skin(
        "Little planet",
        "Somebody lives there. Shoot anyway.",
        planet,
        0.4,
    ),
    skin("Eyeball", "Sees the goal before you do.", eyeball, 0.9),
    skin("Disco", "Nobody dances like a beaten keeper.", disco, 0.8),
    skin("Ladybird", "Brings luck, so they say.", ladybird, 0.8),
    skin("Moth", "Always flies toward the floodlights.", moth, 0.3),
];

static CHOSEN: AtomicUsize = AtomicUsize::new(0);

/// From now on everybody plays with this one.
pub(crate) fn choose(skin: usize) {
    CHOSEN.store(skin.min(SKINS.len() - 1), Ordering::Relaxed);
}

fn chosen() -> usize {
    CHOSEN.load(Ordering::Relaxed)
}

// ---- Paint

fn rgb(hex: u32) -> Vec3 {
    let part = |shift: u32| ((hex >> shift) & 255) as f32 / 255.0;
    vec3(part(16), part(8), part(0))
}

// Something between 0 and 1 that is always the same for the same number.
fn luck(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43_758.547).rem_euclid(1.0)
}

// The nth of `count` points spread evenly over a ball.
fn spread(n: usize, count: usize) -> Vec3 {
    let z = 1.0 - (2.0 * n as f32 + 1.0) / count as f32;
    let a = n as f32 * 2.399_963;
    let r = (1.0 - z * z).sqrt();
    vec3(r * a.cos(), r * a.sin(), z)
}

/// Which patch of a football a point is on: 0 is black, 1 white and 2 the seam between.
fn patch(v: Vec3) -> usize {
    const G: f32 = std::f32::consts::GOLDEN_RATIO;
    // Pentagons sit on the corners of an icosahedron and hexagons on its faces.
    let a = v.abs();
    let five = [(1.0, G, 0.0), (0.0, 1.0, G), (G, 0.0, 1.0)]
        .map(|(x, y, z)| (a.x * x + a.y * y + a.z * z) / 1.902_113 / 0.939_4);
    let six = [
        (1.0, 1.0, 1.0),
        (0.0, G, 1.0 / G),
        (1.0 / G, 0.0, G),
        (G, 1.0 / G, 0.0),
    ];
    // Next to a mirror line the neighbour across it matters as well.
    let mut best = five.into_iter().fold(0.0, f32::max);
    let black = best;
    let mut second = 0.0;
    for (x, y, z) in six {
        for flip in 0..4 {
            let sign = |bit: usize| if flip & bit == 0 { 1.0 } else { -1.0 };
            let (x, y, z) = match (x == 0.0, y == 0.0, z == 0.0) {
                (true, ..) => (0.0, y * sign(1), z * sign(2)),
                (_, true, _) => (x * sign(1), 0.0, z * sign(2)),
                (.., true) => (x * sign(1), y * sign(2), 0.0),
                _ => (
                    x * sign(1),
                    y * sign(2),
                    z * if flip == 3 { -1.0 } else { 1.0 },
                ),
            };
            let near = (a.x * x + a.y * y + a.z * z) / 1.732_051 / 0.915;
            if near > best {
                (second, best) = (best, near);
            } else if near > second && near < best {
                second = near;
            }
        }
    }
    if best == black {
        0
    } else if best - second < 0.020 {
        2
    } else {
        1
    }
}

fn classic(v: Vec3) -> Vec3 {
    [rgb(0x1a2422), rgb(0xf6f8ee), rgb(0x96a09a)][patch(v)]
}

fn midnight(v: Vec3) -> Vec3 {
    [rgb(0xf3d95a), rgb(0x232c4d), rgb(0x6f7fd8)][patch(v)]
}

fn leather(v: Vec3) -> Vec3 {
    let a = v.abs();
    // Three strips on each of six sides, the way they used to be sewn.
    let (side, across) = if a.z >= a.x && a.z >= a.y {
        (a.z, v.x / a.z)
    } else if a.x >= a.y {
        (a.x, v.y / a.x)
    } else {
        (a.y, v.z / a.y)
    };
    let mut rest = [a.x, a.y, a.z];
    rest.sort_by(f32::total_cmp);
    let seam = side - rest[1] < 0.035 || (across.abs() - 0.34).abs() < 0.03;
    if seam {
        return rgb(0x54331a);
    }
    let worn = (v.x * 9.0).sin() * (v.y * 7.0 + 1.0).sin() * (v.z * 8.0).cos();
    rgb(0xa9672f) * (1.0 + 0.10 * worn)
}

fn beach(v: Vec3) -> Vec3 {
    if v.y.abs() > 0.95 {
        return rgb(0xf7f5ea);
    }
    let slice = ((v.z.atan2(v.x) / TAU + 1.0) * 6.0) as usize % 6;
    [0xe8443a, 0xf7f5ea, 0x2f7fd8, 0xf7f5ea, 0xf5c242, 0xf7f5ea].map(rgb)[slice]
}

fn tennis(v: Vec3) -> Vec3 {
    let line = (v.z - 1.55 * v.x * v.y).abs();
    if line < 0.10 {
        return rgb(0xf4f6ea);
    }
    let fluff = luck((v.x * 40.0).floor() + (v.y * 40.0).floor() * 57.0 + (v.z * 40.0).floor());
    rgb(0xcfe23c) * (0.93 + 0.10 * fluff)
}

fn basketball(v: Vec3) -> Vec3 {
    let ribs = (v.x.abs() - 0.62 - 0.22 * v.y * v.y).abs();
    let line = v.x.abs().min(v.y.abs()).min(ribs);
    if line < 0.045 {
        rgb(0x2a1a14)
    } else {
        rgb(0xe07a2a)
    }
}

fn eight(v: Vec3) -> Vec3 {
    let (white, black) = (rgb(0xf6f5ec), rgb(0x17181c));
    if v.z < 0.80 {
        return black;
    }
    let ring = |y: f32, r: f32| ((v.x.powi(2) + (v.y - y).powi(2)).sqrt() - r).abs() < 0.06;
    if ring(-0.155, 0.125) || ring(0.155, 0.155) {
        black
    } else {
        white
    }
}

fn candy(v: Vec3) -> Vec3 {
    let turn = v.y.atan2(v.x) / TAU + v.z * 0.55;
    if (turn * 6.0).rem_euclid(1.0) < 0.5 {
        rgb(0xe0344a)
    } else {
        rgb(0xfbf3ee)
    }
}

// How deep a point is in one of `count` holes: 1 in the middle, 0 at the edge.
fn holes(v: Vec3, count: usize, size: f32) -> f32 {
    let hole = |n: usize| {
        let wide = size * (0.45 + 0.75 * luck(n as f32 + 3.0));
        let off = v.dot(spread(n, count)).clamp(-1.0, 1.0).acos();
        1.0 - off / wide
    };
    (0..count).map(hole).fold(0.0, f32::max)
}

fn cheese(v: Vec3) -> Vec3 {
    match holes(v, 16, 0.32) {
        d if d > 0.18 => rgb(0xd99420),
        d if d > 0.0 => rgb(0xb8741a),
        _ => rgb(0xf7cf4c),
    }
}

fn moon(v: Vec3) -> Vec3 {
    let sea = (v.x * 2.3 + 1.0).sin() + (v.y * 2.9).sin() + (v.z * 2.1 - 0.6).sin();
    let ground = if sea > 0.9 {
        rgb(0xa9adb5)
    } else {
        rgb(0xd5d6d2)
    };
    match holes(v, 22, 0.24) {
        d if d > 0.28 => ground * 0.80,
        d if d > 0.0 => ground * 1.12,
        _ => ground,
    }
}

fn planet(v: Vec3) -> Vec3 {
    if v.y.abs() > 0.88 + 0.04 * (v.z.atan2(v.x) * 5.0).sin() {
        return rgb(0xf4f8fa);
    }
    let land = (v.x * 3.1 + 0.5).sin() * (v.y * 2.7 + 1.9).cos()
        + 0.7 * (v.z * 4.3 + v.x * 2.0).sin()
        + 0.35 * (v.y * 9.0 + v.x * 6.0).sin();
    match land {
        l if l > 0.75 => rgb(0xc9b267),
        l if l > 0.28 => rgb(0x57a84a),
        l if l > 0.18 => rgb(0xe9dca0),
        _ => rgb(0x2f74c4),
    }
}

fn eyeball(v: Vec3) -> Vec3 {
    let off = v.z.clamp(-1.0, 1.0).acos();
    let round = v.y.atan2(v.x);
    match off {
        o if o < 0.26 => rgb(0x101417),
        o if o < 0.58 => rgb(0x3f9fd0) * (0.85 + 0.25 * (round * 17.0).sin().abs()),
        o if o < 0.64 => rgb(0x1f4f74),
        o if o > 1.0 => {
            let vein = (round * 4.0 + (o * 9.0).sin() * 0.5).sin().abs();
            if vein < 0.09 {
                rgb(0xdc6a62)
            } else {
                rgb(0xf5efe8)
            }
        }
        _ => rgb(0xfbf8f3),
    }
}

fn disco(v: Vec3) -> Vec3 {
    let rows = 11.0;
    let up = v.y.clamp(-1.0, 1.0).acos() / PI * rows;
    let row = up.floor();
    let count = (((row + 0.5) / rows * PI).sin() * rows * 2.0)
        .round()
        .max(3.0);
    let round = (v.z.atan2(v.x) / TAU + 0.5) * count;
    let edge = up
        .fract()
        .min(1.0 - up.fract())
        .min(round.fract().min(1.0 - round.fract()));
    if edge < 0.09 {
        return rgb(0x3b4252);
    }
    let light = luck(row * 31.0 + round.floor());
    let tint = [0xdfe8f2, 0xb7c7dc, 0xf3c6ea, 0xbfeaf2][(light * 97.0) as usize % 4];
    rgb(tint) * (0.62 + 0.50 * light)
}

fn ladybird(v: Vec3) -> Vec3 {
    let ink = rgb(0x1d1a1c);
    if v.z > 0.80 || v.y.abs() < 0.05 {
        return ink;
    }
    let spots = [
        (0.45, 0.55, 0.45),
        (-0.45, 0.60, 0.40),
        (0.0, 0.85, -0.25),
        (0.75, 0.45, -0.35),
    ];
    let near = |(x, y, z): (f32, f32, f32)| {
        vec3(v.x, v.y.abs(), v.z).dot(vec3(x, y, z).normalize()) > 0.945
    };
    if spots.into_iter().any(near) || (-0.75..-0.05).contains(&v.x) && near((-0.7, 0.4, -0.5)) {
        ink
    } else {
        rgb(0xd8302c)
    }
}

fn moth(v: Vec3) -> Vec3 {
    // The spots a moth wears on its wings to look like something bigger.
    let eyes = [
        (0.62, 0.35, 0.70),
        (-0.62, 0.35, 0.70),
        (0.55, -0.55, -0.62),
        (-0.55, -0.55, -0.62),
    ];
    for (x, y, z) in eyes {
        let off = v.dot(vec3(x, y, z).normalize()).clamp(-1.0, 1.0).acos();
        match off {
            o if o < 0.12 => return rgb(0xf5c242),
            o if o < 0.27 => return rgb(0x52276e),
            o if o < 0.35 => return rgb(0xd9a93c),
            _ => {}
        }
    }
    let scallop = (v.y * 7.0 + (v.x * 6.0).cos() * 0.6).rem_euclid(2.4);
    if v.x.abs() < 0.10 {
        rgb(0x7a5a3a)
    } else if scallop < 0.30 {
        rgb(0xc7a57a)
    } else {
        rgb(0xeee2cb)
    }
}

// ---- Drawing

// How far the picture reaches past the ball, for its dark edge.
const ROOM: f32 = 1.12;

/// A square picture of a ball. `lit` is false for one that gets its light later.
fn picture(skin: &Skin, spin: Quat, size: u16, samples: usize, lit: bool) -> Image {
    let mut bytes = Vec::with_capacity(size as usize * size as usize * 4);
    let back = spin.conjugate();
    let light = vec3(-0.45, -0.62, 0.64).normalize();
    let shiny = (light + vec3(0.0, 0.0, 1.0)).normalize();
    let step = 2.0 * ROOM / size as f32;
    for row in 0..size {
        for column in 0..size {
            let (mut sum, mut cover) = (Vec3::ZERO, 0.0);
            for n in 0..samples * samples {
                let part = |k: usize| (k as f32 + 0.5) / samples as f32;
                let x = (column as f32 + part(n % samples)) * step - ROOM;
                let y = (row as f32 + part(n / samples)) * step - ROOM;
                let far = x * x + y * y;
                if far > ROOM * ROOM {
                    continue;
                }
                cover += 1.0;
                if far > 0.985 {
                    sum += rgb(0x181d1b);
                    continue;
                }
                let v = vec3(x, y, (1.0 - far).sqrt());
                let color = (skin.paint)(back * v);
                sum += if lit {
                    let shade = 0.60 + 0.46 * v.dot(light).max(0.0);
                    let glint = v.dot(shiny).max(0.0).powf(38.0) * skin.gloss * 0.85;
                    color * shade + Vec3::splat(glint)
                } else {
                    color
                };
            }
            let color = sum / f32::max(cover, 1.0) * 255.0;
            let alpha = 255.0 * cover / (samples * samples) as f32;
            let byte = |c: f32| c.clamp(0.0, 255.0) as u8;
            bytes.extend([byte(color.x), byte(color.y), byte(color.z), byte(alpha)]);
        }
    }
    Image {
        bytes,
        width: size,
        height: size,
    }
}

// Light and shade on their own, for a picture that is turned on the spot.
fn sheen() -> Image {
    let (size, light) = (160_u16, vec3(-0.45, -0.62, 0.64).normalize());
    let mut bytes = Vec::with_capacity(size as usize * size as usize * 4);
    for n in 0..size as usize * size as usize {
        let at = |k: usize| (k as f32 + 0.5) / size as f32 * 2.0 * ROOM - ROOM;
        let (x, y) = (at(n % size as usize), at(n / size as usize));
        let far = x * x + y * y;
        if far > 1.0 {
            bytes.extend([0; 4]);
            continue;
        }
        let v = vec3(x, y, (1.0 - far).sqrt());
        let glint = v.dot((light + Vec3::Z).normalize()).max(0.0).powf(38.0) * 0.55;
        let dim = (0.40 - 0.46 * v.dot(light).max(0.0)).max(0.0);
        let (white, alpha) = if glint > dim { (255, glint) } else { (0, dim) };
        bytes.extend([white, white, white, (alpha * 255.0) as u8]);
    }
    Image {
        bytes,
        width: size,
        height: size,
    }
}

#[derive(Default)]
struct Pictures {
    // One of each skin, without light, made the first time it is needed.
    still: Vec<Option<Texture2D>>,
    sheen: Option<Texture2D>,
    // The one in play and the big one on the ball screen, painted again as they turn.
    rolling: [Option<Texture2D>; 2],
}

thread_local! {
    static PICTURES: RefCell<Pictures> = RefCell::default();
}

fn put(texture: &Texture2D, at: Vec2, r: f32, turn: f32, tint: Color) {
    let side = r * ROOM * 2.0;
    let params = DrawTextureParams {
        dest_size: Some(vec2(side, side)),
        rotation: turn,
        ..Default::default()
    };
    draw_texture_ex(texture, at.x - side * 0.5, at.y - side * 0.5, tint, params);
}

/// A ball lying about somewhere, turned by `turn`.
pub(crate) fn draw_still(skin: usize, at: Vec2, r: f32, turn: f32) {
    PICTURES.with_borrow_mut(|p| {
        p.still.resize_with(SKINS.len(), || None);
        let paint = || Texture2D::from_image(&picture(&SKINS[skin], Quat::IDENTITY, 192, 2, false));
        put(p.still[skin].get_or_insert_with(paint), at, r, turn, WHITE);
        let light = || Texture2D::from_image(&sheen());
        put(p.sheen.get_or_insert_with(light), at, r, 0.0, WHITE);
    });
}

/// The one you picked, for the scenes and the menus.
pub(crate) fn draw_yours(at: Vec2, r: f32, turn: f32) {
    draw_still(chosen(), at, r, turn);
}

/// A ball that rolls. There can only be one `large` and one small one in a picture.
pub(crate) fn draw_rolling(skin: usize, at: Vec2, r: f32, spin: Quat, large: bool) {
    let scale = fit_pitch(screen_width(), screen_height()).0;
    let size = (r * ROOM * 2.0 * scale).round().clamp(16.0, 224.0) as u16;
    let image = picture(&SKINS[skin], spin, size, 2, true);
    PICTURES.with_borrow_mut(|p| {
        let slot = &mut p.rolling[large as usize];
        match slot {
            Some(old) if old.width() as u16 == size => old.update(&image),
            _ => *slot = Some(Texture2D::from_image(&image)),
        }
        if let Some(texture) = slot {
            put(texture, at, r, 0.0, WHITE);
        }
    });
}

/// How a ball lies after rolling from one place to another.
pub(crate) fn roll(spin: Quat, way: Vec2) -> Quat {
    let far = way.length();
    if far < 0.01 {
        return spin;
    }
    // A little slower than it should, or it would only flicker.
    let angle = far / BALL_R * 0.6;
    (Quat::from_axis_angle(vec3(-way.y, way.x, 0.0) / far, angle) * spin).normalize()
}

/// How far up the screen something is that is this many crossbars above the grass.
pub(crate) const UP: f32 = 46.0;

/// A trail color that says something about the ball which matters more than how well it
/// was kicked.
pub(crate) fn warning(ball: &Ball) -> Option<Color> {
    if ball.meteor || ball.burning {
        Some(Color::from_rgba(255, 146, 62, 170))
    } else if ball.comet {
        Some(Color::from_rgba(150, 220, 255, 170))
    } else {
        ball.can_be_headed().then(|| fade(ACCENT, 0.85))
    }
}

/// A band along the trail, this many balls wide, from one color near the ball to another
/// at the far end.
pub(crate) fn band(
    dots: &[(Vec2, f32, f32)],
    wake: &strikes::Wake,
    wide: f32,
    near: Color,
    far: Color,
) {
    let at = |n: usize| dots[n].0 - vec2(0.0, dots[n].1 * UP);
    let mut vertices = Vec::new();
    for (n, dot) in dots.iter().enumerate() {
        let left = strikes::left(wake, dot.2);
        let way = at((n + 1).min(dots.len() - 1)) - at(n.saturating_sub(1));
        let side = way.normalize_or_zero().perp() * BALL_R * wide * left;
        let shade = fade(mix(far, near, left), left);
        for p in [at(n) + side, at(n) - side] {
            vertices.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, shade));
        }
    }
    let last = dots.len() as u16 - 1;
    draw_mesh(&Mesh {
        vertices,
        indices: (0..last)
            .flat_map(|n| [0, 1, 2, 1, 3, 2].map(|k| n * 2 + k))
            .collect(),
        texture: None,
    });
}

fn draw_trail(game: &Game) {
    let Some(newest) = game.trail.last() else {
        return;
    };
    let ball = &game.ball;
    // Up to the ball itself, which has moved on since.
    let mut dots = game.trail.clone();
    let gap = newest.0.distance(ball.pos);
    if ball.carrier.is_none() && gap > 1.0 && gap < 60.0 {
        dots.push((ball.pos, ball.height(), newest.2.min(0.02)));
    }
    if dots.len() < 2 || dots.len() > 200 {
        return;
    }
    strikes::draw_wake(game, &dots);
    let wake = &game.wake;
    band(&dots, wake, wake.wide, wake.near, wake.far);
}

// Where a high pass comes down, and what the selected player can do about it.
fn draw_landing(game: &Game) {
    let ball = &game.ball;
    let Some((left, _)) = ball.landing().filter(|_| ball.frozen <= 0.0) else {
        return;
    };
    let spot = ball.pos + ball.vel.normalize_or_zero() * left;
    let ready = ball.can_be_headed();
    let color = if ready {
        fade(ACCENT, 0.9)
    } else {
        Color::from_rgba(255, 255, 255, 110)
    };
    draw_circle_lines(spot.x, spot.y, 13.0 + left * 0.05, 2.0, color);
    let yours = !game.autoplay && game.players[game.selected].pos.distance(spot) < 130.0;
    if yours && game.settings.hints && game.phase == Phase::Playing {
        let y = (spot.y - 40.0).max(60.0);
        draw_label("Hold left click to head it", spot.x, y, 18.0, color);
    }
}

/// The ball in a match with everything that belongs to it.
pub(crate) fn draw_in_play(game: &Game) {
    let ball = &game.ball;
    draw_landing(game);
    draw_trail(game);
    strikes::draw(game);
    effects::draw_glow(game);
    let height = ball.height();
    let shade = Color::from_rgba(7, 22, 18, 105);
    let off = vec2(1.0, 2.5) + vec2(3.0, 5.0) * height;
    draw_ellipse(
        ball.pos.x + off.x,
        ball.pos.y + off.y,
        BALL_R,
        BALL_R * (1.0 - 0.22 * height.min(1.0)),
        0.0,
        shade,
    );
    // Closer to whoever is looking down on it.
    let r = BALL_R * (1.0 + 0.16 * height.min(2.2));
    let at = ball.pos - vec2(0.0, height * UP + strikes::hop(ball));
    draw_rolling(chosen(), at, r, game.spin, false);
    if let Some(fake) = &game.fake_ball {
        draw_yours(fake.pos, BALL_R, fake.pos.x * 0.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_classic_ball_has_twelve_black_patches_on_mostly_white() {
        let count = 6000;
        let on = |kind: usize| {
            (0..count)
                .filter(|n| patch(spread(*n, count)) == kind)
                .count()
        };
        let (black, white) = (on(0) as f32 / count as f32, on(1) as f32 / count as f32);
        assert!((0.20..0.36).contains(&black), "black {black}");
        assert!(white > 0.5, "white {white}");
        // Black in the middle of a pentagon, white in the middle of a hexagon.
        assert_eq!(patch(vec3(1.0, 1.618, 0.0).normalize()), 0);
        assert_eq!(patch(vec3(1.0, 1.0, 1.0).normalize()), 1);
        assert_eq!(patch(vec3(-1.0, 1.0, -1.0).normalize()), 1);
    }

    #[test]
    fn every_skin_has_its_own_name_and_paints_real_colors() {
        for (n, skin) in SKINS.iter().enumerate() {
            assert!(SKINS[..n].iter().all(|s| s.name != skin.name));
            let colors: Vec<Vec3> = (0..400).map(|k| (skin.paint)(spread(k, 400))).collect();
            assert!(
                colors
                    .iter()
                    .all(|c| c.is_finite() && c.min_element() >= 0.0)
            );
            // More than one color, or nobody sees it roll.
            assert!(
                colors.iter().any(|c| c.distance(colors[0]) > 0.12),
                "{}",
                skin.name
            );
        }
    }

    #[test]
    fn the_top_of_the_ball_goes_the_way_the_ball_goes() {
        let spin = roll(Quat::IDENTITY, vec2(3.0, 0.0));
        let top = spin * Vec3::Z;
        assert!(top.x > 0.1 && top.y.abs() < 0.001);
        let spin = roll(Quat::IDENTITY, vec2(0.0, 3.0));
        assert!((spin * Vec3::Z).y > 0.1);
    }
}
