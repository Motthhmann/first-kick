//! Colours, text and widgets shared by every screen. Widgets draw themselves and
//! report clicks in one call, so each layout is written down once.
use crate::pen::{mix, placed};
use crate::tips::Tip;
use crate::*;
use std::cell::RefCell;
use std::collections::BTreeMap;

// One neutral ramp, three text colours and one accent: the yellow of a training bib,
// which is also the ring round the player you control.
pub(crate) const BASE: Color = Color::from_hex(0x101413);
pub(crate) const PANEL: Color = Color::from_hex(0x181d1b);
pub(crate) const RAISED: Color = Color::from_hex(0x242b28);
pub(crate) const HOVER: Color = Color::from_hex(0x303935);
pub(crate) const TEXT: Color = Color::from_hex(0xeef1ea);
pub(crate) const SOFT: Color = Color::from_hex(0xb4bdb6);
pub(crate) const MUTED: Color = Color::from_hex(0x89938c);
pub(crate) const ACCENT: Color = Color::from_hex(0xf3d95a);
pub(crate) const INK: Color = Color::from_hex(0x171a10);
pub(crate) const GOOD: Color = Color::from_hex(0x5cc98f);
pub(crate) const BAD: Color = Color::from_hex(0xef7468);

pub(crate) const LINE: Color = Color::new(0.93, 0.95, 0.92, 0.10);

/// Text sizes. Nothing on screen is smaller than `SMALL`.
pub(crate) const SMALL: f32 = 17.0;
pub(crate) const BODY: f32 = 20.0;
pub(crate) const LARGE: f32 = 26.0;
pub(crate) const TITLE: f32 = 40.0;

pub(crate) fn fade(color: Color, alpha: f32) -> Color {
    Color {
        a: color.a * alpha,
        ..color
    }
}

thread_local! {
    // One font for each size of letter, so each has its own small sheet of letters.
    // Macroquad's sheet doubles by accident now and then, and it is sent to the graphics
    // card again for every new letter met while drawing. With all sizes on one sheet that
    // took gigabytes. Here a sheet is small and filled before the first drawing from it.
    static FONTS: RefCell<BTreeMap<u16, Font>> = const { RefCell::new(BTreeMap::new()) };
}

// Runs `with` on the font for this size, which has every letter of `text` ready.
fn lettered<T>(text: &str, pixels: f32, with: impl FnOnce(&Font) -> T) -> T {
    let pixels = pixels as u16;
    FONTS.with_borrow_mut(|fonts| {
        let font = fonts.entry(pixels).or_insert_with(|| {
            let bytes = include_bytes!("../../assets/fonts/Barlow-SemiBold.ttf");
            let font = load_ttf_font_from_bytes(bytes).unwrap();
            if pixels <= 80 {
                font.populate_font_cache(&(' '..='~').collect::<Vec<_>>(), pixels);
            }
            font
        });
        font.populate_font_cache(&text.chars().collect::<Vec<_>>(), pixels);
        with(font)
    })
}

// Glyph height in window pixels for a size on the pitch, so text stays sharp when
// the picture is scaled.
fn glyph_pixels(size: f32) -> f32 {
    let zoom = (fit_pitch(screen_width(), screen_height()).0 * 4.0).ceil() / 4.0;
    cached_size(size * zoom)
}

// Every size of a letter is kept in memory for good, so text that grows or is made to
// fit has to share a few sizes. The rest is scaling, which nobody sees at this height.
fn cached_size(pixels: f32) -> f32 {
    let step = match pixels {
        p if p <= 20.0 => 1.0,
        p if p <= 40.0 => 2.0,
        p if p <= 80.0 => 8.0,
        // A sheet of letters this large takes tens of megabytes, so there is only one.
        _ => return 160.0,
    };
    ((pixels / step).round() * step).max(1.0)
}

pub(crate) fn text_width(text: &str, size: f32) -> f32 {
    let pixels = glyph_pixels(size);
    lettered(text, pixels, |font| {
        measure_text(text, Some(font), pixels as u16, size / pixels).width
    })
}

pub(crate) fn draw_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let pixels = glyph_pixels(size);
    lettered(text, pixels, |font| {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: Some(font),
                font_size: pixels as u16,
                font_scale: size / pixels,
                color,
                ..Default::default()
            },
        )
    });
}

pub(crate) fn draw_centered(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(text, x - text_width(text, size) * 0.5, y, size, color);
}

pub(crate) fn draw_right(text: &str, right: f32, y: f32, size: f32, color: Color) {
    draw_text(text, right - text_width(text, size), y, size, color);
}

// A label on a dark plate, readable on top of anything.
pub(crate) fn draw_label(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let width = text_width(text, size) + 20.0;
    let x = x.clamp(width * 0.5 + 4.0, W - width * 0.5 - 4.0);
    let plate = Rect::new(x - width * 0.5, y - size, width, size * 1.4);
    round_rect(plate, 6.0, fade(BASE, 0.93));
    draw_centered(text, x, y, size, color);
}

pub(crate) fn wrapped(text: &str, width: f32, size: f32) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let longer = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && text_width(&longer, size) > width {
            out.push(std::mem::replace(&mut line, word.to_owned()));
        } else {
            line = longer;
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// Draws wrapped text from the first baseline `y` and returns the next free one.
pub(crate) fn paragraph(text: &str, x: f32, y: f32, width: f32, size: f32, color: Color) -> f32 {
    let mut y = y;
    for line in wrapped(text, width, size) {
        draw_text(&line, x, y, size, color);
        y += (size * 1.35).round();
    }
    y
}

// Points round a rectangle with rounded corners.
fn outline(r: Rect, radius: f32) -> Vec<Vec2> {
    const STEPS: usize = 6;
    let radius = radius.min(r.w * 0.5).min(r.h * 0.5);
    let centers = [
        vec2(r.x + r.w - radius, r.y + r.h - radius),
        vec2(r.x + radius, r.y + r.h - radius),
        vec2(r.x + radius, r.y + radius),
        vec2(r.x + r.w - radius, r.y + radius),
    ];
    let mut points = Vec::with_capacity(4 * (STEPS + 1));
    for (corner, center) in centers.into_iter().enumerate() {
        for step in 0..=STEPS {
            let turn = corner as f32 + step as f32 / STEPS as f32;
            let angle = turn * std::f32::consts::FRAC_PI_2;
            points.push(center + Vec2::from_angle(angle) * radius);
        }
    }
    points
}

fn vertex(p: Vec2, color: Color) -> Vertex {
    Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, color)
}

pub(crate) fn round_rect(r: Rect, radius: f32, color: Color) {
    let points = outline(r, radius);
    let count = points.len() as u16;
    draw_mesh(&Mesh {
        vertices: points.iter().map(|p| vertex(*p, color)).collect(),
        indices: (1..count - 1).flat_map(|i| [0, i, i + 1]).collect(),
        texture: None,
    });
}

pub(crate) fn round_line(r: Rect, radius: f32, width: f32, color: Color) {
    let inner = Rect::new(
        r.x + width,
        r.y + width,
        r.w - width * 2.0,
        r.h - width * 2.0,
    );
    let (outer, inner) = (
        outline(r, radius),
        outline(inner, (radius - width).max(0.0)),
    );
    let count = outer.len() as u16;
    let points = outer.iter().chain(&inner);
    let indices = (0..count).flat_map(|i| {
        let next = (i + 1) % count;
        [i, next, count + i, next, count + next, count + i]
    });
    draw_mesh(&Mesh {
        vertices: points.map(|p| vertex(*p, color)).collect(),
        indices: indices.collect(),
        texture: None,
    });
}

pub(crate) fn panel(r: Rect) {
    round_rect(r, 14.0, PANEL);
    round_line(r, 14.0, 1.0, LINE);
}

/// Fills the whole window, including the bars beside the pitch.
pub(crate) fn cover(color: Color) {
    draw_rectangle(-W * 4.0, -H * 4.0, W * 9.0, H * 9.0, color);
}

pub(crate) fn rule(x: f32, y: f32, width: f32) {
    draw_rectangle(x, y, width, 1.0, LINE);
}

/// A key as it looks on a keyboard. Returns its width.
pub(crate) fn keycap(text: &str, x: f32, y: f32) -> f32 {
    let width = (text_width(text, SMALL) + 16.0).max(28.0);
    let cap = Rect::new(x, y, width, 28.0);
    round_rect(Rect::new(x, y + 2.0, width, 28.0), 6.0, BASE);
    round_rect(cap, 6.0, RAISED);
    round_line(cap, 6.0, 1.0, fade(TEXT, 0.22));
    draw_centered(text, x + width * 0.5, y + 20.0, SMALL, TEXT);
    width
}

/// A thin bar for a value from 0 to 1.
pub(crate) fn meter(x: f32, y: f32, width: f32, value: f32, color: Color) {
    round_rect(Rect::new(x, y, width, 6.0), 3.0, RAISED);
    let filled = width * value.clamp(0.0, 1.0);
    if filled > 1.0 {
        round_rect(Rect::new(x, y, filled, 6.0), 3.0, color);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    /// The one action a screen is for.
    Primary,
    Plain,
    Disabled,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Hit {
    pub(crate) hover: bool,
    pub(crate) focus: bool,
    pub(crate) clicked: bool,
}

/// Mouse and keyboard state for one frame of menus. Arrow keys and Tab walk through
/// the widgets in the order they are drawn, and Enter presses the focused one.
#[derive(Default)]
pub(crate) struct Ui {
    pub(crate) mouse: Vec2,
    pub(crate) wheel: f32,
    pub(crate) pressed: bool,
    pub(crate) down: bool,
    pub(crate) released: bool,
    pub(crate) enter: bool,
    pub(crate) step: i32,
    /// Seconds since this screen opened.
    pub(crate) age: f32,
    focus: Option<usize>,
    count: usize,
    last_mouse: Vec2,
    // The widget under the mouse or the keyboard focus, in this frame and the last.
    over: Option<usize>,
    was_over: Option<usize>,
    // What the bubble is about in this frame, and how long it has been up.
    tip: Option<(Rect, Tip)>,
    tip_over: Option<Rect>,
    pub(crate) tip_age: f32,
    /// Sounds to play this frame.
    pub(crate) cues: Vec<Cue>,
}

impl Ui {
    /// Reads the devices. Call once per frame, before any widget.
    pub(crate) fn read_input(&mut self) {
        self.mouse = cursor_on_pitch();
        self.wheel = mouse_wheel().1.signum() * (mouse_wheel().1 != 0.0) as i32 as f32;
        self.pressed = is_mouse_button_pressed(MouseButton::Left);
        self.down = is_mouse_button_down(MouseButton::Left);
        self.released = is_mouse_button_released(MouseButton::Left);
        self.enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        let back = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        let tab = is_key_pressed(KeyCode::Tab) as i32;
        let next = is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Right);
        let previous = is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Left);
        self.step = next as i32 - previous as i32 + if back { -tab } else { tab };
        self.age += get_frame_time();
    }

    /// Moves the keyboard focus over the widgets counted in the last frame.
    pub(crate) fn begin(&mut self) {
        let count = std::mem::take(&mut self.count);
        let over = self.over.take();
        // Not for whatever happens to be under the mouse when a screen opens.
        if over.is_some() && over != self.was_over && self.age > 0.12 {
            self.cues.push(Cue::Tick);
        }
        self.was_over = over;
        if self.mouse.distance(self.last_mouse) > 2.0 || self.pressed {
            self.focus = None;
            self.last_mouse = self.mouse;
        }
        if self.step != 0 && count > 0 {
            let last = count as i32 - 1;
            self.focus = Some(match self.focus {
                Some(f) => (f as i32 + self.step).rem_euclid(count as i32),
                None if self.step > 0 => 0,
                None => last,
            } as usize);
        }
    }

    /// Call when another screen opens.
    pub(crate) fn reset(&mut self) {
        self.age = 0.0;
        self.focus = None;
        self.count = 0;
        self.over = None;
        self.tip = None;
        self.pressed = false;
        self.enter = false;
    }

    /// Any area that can be pressed.
    pub(crate) fn hit(&mut self, area: Rect) -> Hit {
        self.press(area, Cue::Click)
    }

    /// The same with its own sound.
    pub(crate) fn press(&mut self, area: Rect, cue: Cue) -> Hit {
        let focus = self.focus == Some(self.count);
        let hover = area.contains(self.mouse);
        if hover || focus {
            self.over = Some(self.count);
        }
        self.count += 1;
        let clicked = (hover && self.pressed) || (focus && self.enter);
        if clicked {
            self.cues.push(cue);
        }
        Hit {
            hover,
            focus,
            clicked,
        }
    }

    pub(crate) fn button(&mut self, area: Rect, label: &str, look: Look) -> bool {
        if look == Look::Disabled {
            round_rect(area, 9.0, fade(RAISED, 0.5));
            draw_centered(
                label,
                area.x + area.w * 0.5,
                area.y + area.h * 0.5 + 7.0,
                BODY,
                MUTED,
            );
            return false;
        }
        let back = matches!(label, "Back" | "Main menu");
        let hit = self.press(area, if back { Cue::Back } else { Cue::Click });
        let (fill, ink) = match (look, hit.hover) {
            (Look::Primary, false) => (ACCENT, INK),
            (Look::Primary, true) => (Color::from_hex(0xffe97c), INK),
            (_, true) => (HOVER, TEXT),
            _ => (RAISED, TEXT),
        };
        round_rect(area, 9.0, fill);
        if look == Look::Plain {
            round_line(area, 9.0, 1.0, LINE);
        }
        focus_ring(area, 9.0, hit);
        draw_centered(
            label,
            area.x + area.w * 0.5,
            area.y + area.h * 0.5 + 7.0,
            BODY,
            ink,
        );
        hit.clicked
    }

    /// A row of options with one in use. Returns the one that was pressed.
    pub(crate) fn choice(&mut self, area: Rect, options: &[&str], current: usize) -> Option<usize> {
        round_rect(area, 10.0, RAISED);
        let width = (area.w - 8.0) / options.len() as f32;
        let mut picked = None;
        for (i, option) in options.iter().enumerate() {
            let cell = Rect::new(
                area.x + 4.0 + width * i as f32,
                area.y + 4.0,
                width,
                area.h - 8.0,
            );
            let hit = self.press(cell, Cue::Toggle);
            if i == current {
                round_rect(cell, 6.0, TEXT);
            } else if hit.hover {
                round_rect(cell, 6.0, HOVER);
            }
            focus_ring(cell, 6.0, hit);
            let ink = if i == current { INK } else { SOFT };
            let middle = vec2(cell.x + cell.w * 0.5, cell.y + cell.h * 0.5 + 6.0);
            draw_centered(option, middle.x, middle.y, 18.0, ink);
            if hit.clicked {
                picked = Some(i);
            }
        }
        picked
    }

    /// A list entry on the menus. The match ball sits next to whichever one is on.
    pub(crate) fn entry(&mut self, area: Rect, label: &str) -> bool {
        let hit = self.hit(area);
        let on = hit.hover || hit.focus;
        if on {
            round_rect(area, 9.0, RAISED);
            let turn = get_time() as f32 * 1.6;
            balls::draw_yours(vec2(area.x + 24.0, area.y + area.h * 0.5), BALL_R, turn);
        }
        focus_ring(area, 9.0, hit);
        let color = if on { TEXT } else { SOFT };
        draw_text(
            label,
            area.x + if on { 48.0 } else { 16.0 },
            area.y + area.h * 0.5 + 8.0,
            24.0,
            color,
        );
        hit.clicked
    }

    /// Has a bubble pop up while the mouse is on `area`. The last one asked for wins, so
    /// something small can sit on something large.
    pub(crate) fn explain(&mut self, area: Rect, about: impl FnOnce() -> Tip) {
        if area.contains(self.mouse) {
            self.tip = Some((area, about()));
        }
    }

    /// Call after everything the bubble should cover.
    pub(crate) fn draw_tip(&mut self) {
        let Some((area, tip)) = self.tip.take() else {
            self.tip_over = None;
            return;
        };
        if self.tip_over != Some(area) {
            self.tip_over = Some(area);
            self.tip_age = 0.0;
        }
        self.tip_age += get_frame_time();
        bubble(area, &tip, self.tip_age);
    }

    /// A short fade when a screen opens. Call after everything else is drawn.
    pub(crate) fn fade_in(&self) {
        let left = (1.0 - self.age / 0.22).clamp(0.0, 1.0);
        if left > 0.0 {
            cover(fade(BASE, left * left * left));
        }
    }
}

// Grows out of what it is about, a little too far, and settles.
fn bubble(area: Rect, tip: &Tip, age: f32) {
    const WIDTH: f32 = 340.0;
    const TAIL: f32 = 13.0;
    const TEXT_SIZE: f32 = 18.0;
    let room = WIDTH - 36.0;
    let lines: Vec<(Vec<String>, Color)> = tip
        .lines
        .iter()
        .map(|(text, color)| (wrapped(text, room, TEXT_SIZE), *color))
        .collect();
    let rows: usize = lines.iter().map(|(rows, _)| rows.len()).sum();
    let bar = if tip.progress.is_some() { 30.0 } else { 0.0 };
    let height = 50.0 + rows as f32 * 24.0 + lines.len() as f32 * 5.0 + bar + 8.0;
    let above = area.y - TAIL - height > 6.0;
    let point = vec2(
        (area.x + area.w * 0.5).clamp(40.0, W - 40.0),
        if above {
            area.y - 2.0
        } else {
            area.y + area.h + 2.0
        },
    );
    let left = (point.x - WIDTH * 0.5).clamp(8.0, W - WIDTH - 8.0) - point.x;
    let top = if above { -TAIL - height } else { TAIL };
    let t = (age / 0.20).min(1.0) - 1.0;
    let grown = (1.0 + 2.9 * t * t * t + 1.9 * t * t).max(0.02);
    placed(point, 0.0, vec2(grown, grown), || {
        let edge = mix(tip.color, BASE, 0.25);
        let near = if above { -TAIL - 1.0 } else { TAIL + 1.0 };
        let tail = |half: f32, tip: f32, color: Color| {
            draw_triangle(vec2(-half, near), vec2(half, near), vec2(0.0, tip), color);
        };
        let body = Rect::new(left, top, WIDTH, height);
        round_rect(
            Rect::new(left + 3.0, top + 5.0, WIDTH, height),
            18.0,
            fade(BLACK, 0.35),
        );
        tail(13.0, 0.0, edge);
        round_rect(body, 18.0, edge);
        let inner = Rect::new(left + 2.0, top + 2.0, WIDTH - 4.0, height - 4.0);
        round_rect(inner, 16.0, RAISED);
        tail(10.0, near * 0.28, RAISED);
        let x = left + 18.0;
        let mut at = x;
        for _ in 0..tip.pips {
            draw_circle(at + 5.0, top + 26.0, 5.0, tip.color);
            at += 15.0;
        }
        at += if tip.pips > 0 { 6.0 } else { 0.0 };
        draw_text(&tip.title, at, top + 33.0, 23.0, tip.color);
        draw_right(&tip.note, left + WIDTH - 18.0, top + 32.0, SMALL, MUTED);
        let mut y = top + 60.0;
        for (rows, color) in &lines {
            for row in rows {
                draw_text(row, x, y, TEXT_SIZE, *color);
                y += 24.0;
            }
            y += 5.0;
        }
        if let Some((done, all)) = tip.progress {
            let gap = 5.0;
            let wide = ((room - 48.0) - gap * (all - 1) as f32) / all as f32;
            for n in 0..all {
                let color = if n < done { tip.color } else { HOVER };
                let x = x + n as f32 * (wide + gap);
                round_rect(Rect::new(x, y - 8.0, wide, 10.0), 5.0, color);
            }
            let text = format!("{done}/{all}");
            draw_right(&text, left + WIDTH - 18.0, y + 3.0, TEXT_SIZE, TEXT);
        }
    });
}

pub(crate) fn focus_ring(area: Rect, radius: f32, hit: Hit) {
    if hit.focus {
        let ring = Rect::new(area.x - 4.0, area.y - 4.0, area.w + 8.0, area.h + 8.0);
        round_line(ring, radius + 4.0, 2.0, ACCENT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_kept_in_few_sizes_close_to_the_wanted_one() {
        let mut sizes = std::collections::BTreeSet::new();
        for n in 80..2000 {
            let wanted = n as f32 * 0.1;
            let size = cached_size(wanted);
            sizes.insert(size as u32);
            let near = if wanted <= 80.0 { 0.2 } else { 1.0 };
            assert!((size / wanted - 1.0).abs() < near, "{wanted} became {size}");
        }
        assert!(sizes.len() < 31, "{} sizes", sizes.len());
    }

    const A: Rect = Rect::new(0.0, 0.0, 10.0, 10.0);
    const B: Rect = Rect::new(20.0, 0.0, 10.0, 10.0);

    // One frame with two widgets; which of them was pressed.
    fn frame(ui: &mut Ui) -> [bool; 2] {
        ui.begin();
        [ui.hit(A).clicked, ui.hit(B).clicked]
    }

    #[test]
    fn the_keyboard_walks_through_the_widgets_and_the_mouse_takes_over() {
        let mut ui = Ui::default();
        frame(&mut ui);
        ui.enter = true;
        assert_eq!(frame(&mut ui), [false, false]);
        ui.step = 1;
        assert_eq!(frame(&mut ui), [true, false]);
        assert_eq!(frame(&mut ui), [false, true]);
        assert_eq!(frame(&mut ui), [true, false]);
        ui.step = 0;
        ui.enter = false;
        ui.mouse = vec2(25.0, 5.0);
        ui.pressed = true;
        assert_eq!(frame(&mut ui), [false, true]);
        ui.pressed = false;
        ui.enter = true;
        assert_eq!(frame(&mut ui), [false, false]);
    }
}
