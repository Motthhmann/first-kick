//! A ground of the leagues as a picture postcard: the real pitch, very small, on paper.
use crate::grounds::Ground;
use crate::pen::placed;
use crate::pitches;
use crate::stage::fit;
use crate::ui::draw_text;
use crate::ui::*;
use crate::*;

pub(crate) struct Postcard {
    pub(crate) middle: Vec2,
    pub(crate) width: f32,
    /// Nobody pins these up straight.
    pub(crate) turn: f32,
}

const EDGE: f32 = 12.0;
/// Paper below the picture, for the name.
pub(crate) const FOOT: f32 = 52.0;

impl Postcard {
    fn picture(&self) -> Vec2 {
        let width = self.width - EDGE * 2.0;
        vec2(width, width * H / W)
    }

    pub(crate) fn height(&self) -> f32 {
        EDGE + self.picture().y + FOOT
    }

    /// Where a point of the picture is on the screen, both from 0 to 1.
    pub(crate) fn at(&self, x: f32, y: f32) -> Vec2 {
        let size = self.picture();
        let corner = vec2(-size.x * 0.5, EDGE - self.height() * 0.5);
        self.middle + Vec2::from_angle(self.turn).rotate(corner + size * vec2(x, y))
    }

    /// `shade` darkens the picture, so that whatever goes on top can be read.
    pub(crate) fn draw(&self, place: usize, shade: f32) {
        let ground = Ground::at(place);
        let (size, high) = (self.picture(), self.height());
        let (left, top) = (-self.width * 0.5, -high * 0.5);
        placed(self.middle, self.turn, Vec2::ONE, || {
            let card = Rect::new(left, top, self.width, high);
            round_rect(
                Rect::new(left + 3.0, top + 6.0, card.w, high),
                5.0,
                fade(BLACK, 0.38),
            );
            round_rect(card, 3.0, PAPER);
            let corner = vec2(left + EDGE, top + EDGE);
            let scale = size.x / W;
            placed(corner, 0.0, vec2(scale, scale), || {
                pitches::draw_under(&ground, false);
                draw_rectangle(0.0, 0.0, W, H, fade(BASE, shade));
            });
            // Whatever grows over the edge of the picture goes under the paper.
            let end = corner + size;
            draw_rectangle(left, top, self.width, EDGE, PAPER);
            draw_rectangle(left, top, EDGE, high, PAPER);
            draw_rectangle(end.x, top, EDGE, high, PAPER);
            draw_rectangle(left, end.y, self.width, FOOT, PAPER);
            let name = ground.world().name;
            let room = self.width - EDGE * 2.0 - 8.0;
            let line = high * 0.5 - 17.0;
            draw_text(name, left + EDGE + 4.0, line, fit(name, room, 25.0), INK);
        });
    }

    /// A rubber stamp next to the name.
    pub(crate) fn stamp(&self, word: &str) {
        let ink = fade(Color::from_hex(0x9c2f2a), 0.86);
        let half = text_width(word, 20.0) * 0.5 + 12.0;
        let size = self.picture();
        let x = size.x * 0.5 - half - 2.0;
        let y = self.height() * 0.5 - FOOT * 0.5;
        let middle = self.middle + Vec2::from_angle(self.turn).rotate(vec2(x, y));
        placed(middle, self.turn - 0.05, Vec2::ONE, || {
            let edge = Rect::new(-half, -16.0, half * 2.0, 32.0);
            round_line(edge, 5.0, 2.5, ink);
            draw_centered(word, 0.0, 7.0, 20.0, ink);
        });
    }
}
