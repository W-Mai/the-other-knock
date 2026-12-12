//! Stage coordinates and drawing commands are shared by WebCanvas and SDL.
//! A path is compiled at build time. Its instance transform is the only moving part.
use crate::thread::{Pos, p, ratio};
use mirui::prelude::{
    draw::{DrawCommand, FillRule, PaintCtx},
    *,
};
use mirui::render::scene::Paint;
use mirui::types::Transform;

pub const BLACK: Color = Color::rgb(3, 3, 5);
pub const GREY: Color = Color::rgb(166, 159, 166);
pub const ASH: Color = Color::rgb(217, 213, 216);
pub const PAPER: Color = Color::rgb(250, 246, 249);
pub const BLOOD: Color = Color::rgb(153, 0, 21);
pub const RED: Color = Color::rgb(236, 14, 40);
pub const LIGHT: Color = Color::rgb(255, 64, 74);

pub fn sine(a: i32) -> Fixed {
    Fixed::sin_deg((a.rem_euclid(360)).into())
}
pub fn wave(a: i32, r: i32) -> i32 {
    (sine(a) * r).to_int()
}
pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}

pub struct Ink<'a, 'b> {
    pub out: &'a mut PaintCtx<'b>,
    pub t: i32,
    pub still: bool,
    matrix: Transform,
}

impl<'a, 'b> Ink<'a, 'b> {
    pub fn begin(out: &'a mut PaintCtx<'b>, tick: u32, reduced: bool) -> Self {
        let r = out.rect();
        let matrix = out.transform().compose(&Transform::translate(r.x, r.y));
        Self {
            out,
            t: if reduced {
                0
            } else {
                (tick % 1_000_000) as i32
            },
            still: reduced,
            matrix,
        }
    }
    pub fn fill(&mut self, at: Pos, w: i32, h: i32, c: Color, o: u8) {
        if w <= 0 || h <= 0 || o == 0 {
            return;
        }
        self.out.draw(&DrawCommand::Fill {
            area: Rect::new(at.x, at.y, w, h),
            radius: Fixed::ZERO,
            quad: None,
            transform: self.matrix,
            color: c,
            opa: o,
        });
    }
    pub fn spot(&mut self, at: Pos, r: i32, c: Color, o: u8) {
        if r <= 0 || o == 0 {
            return;
        }
        let rr: Fixed = r.into();
        self.out.draw(&DrawCommand::Fill {
            area: Rect::new(at.x - rr, at.y - rr, r * 2, r * 2),
            radius: rr,
            quad: None,
            transform: self.matrix,
            color: c,
            opa: o,
        });
    }
    pub fn ring(&mut self, at: Pos, r: i32, c: Color, w: i32, o: u8) {
        if r <= 0 || o == 0 {
            return;
        }
        let rr: Fixed = r.into();
        self.out.draw(&DrawCommand::Border {
            area: Rect::new(at.x - rr, at.y - rr, r * 2, r * 2),
            radius: rr,
            quad: None,
            width: w.into(),
            transform: self.matrix,
            color: c,
            opa: o,
        });
    }
    pub fn line(&mut self, a: Pos, b: Pos, c: Color, w: i32, o: u8) {
        if o == 0 || a == b {
            return;
        }
        self.out.draw(&DrawCommand::Line {
            p1: a.into(),
            p2: b.into(),
            transform: self.matrix,
            color: c,
            width: w.into(),
            opa: o,
        });
    }
    pub fn art(
        &mut self,
        shape: &'static Path,
        at: Pos,
        factors: Pos,
        angle: i32,
        c: Color,
        o: u8,
    ) {
        if o == 0 {
            return;
        }
        let mut transform = self.matrix.compose(&Transform::translate(at.x, at.y));
        if angle != 0 {
            transform = transform.compose(&Transform::rotate_deg(angle.into()));
        }
        transform = transform.compose(&Transform::scale(factors.x, factors.y));
        self.out.draw(&DrawCommand::FillPath {
            path: shape,
            transform,
            paint: &Paint::Color(c.into()),
            fill_rule: FillRule::NonZero,
            opa: o,
        });
    }
    pub fn arc(&mut self, at: Pos, r: i32, deg: i32, c: Color, w: i32, o: u8) {
        if deg <= 0 {
            return;
        }
        let mut last = at + Pos::polar(0, r);
        for a in (8..=deg + 7).step_by(8) {
            let next = at + Pos::polar(a.min(deg), r);
            self.line(last, next, c, w, o);
            last = next;
        }
    }
    pub fn silk(&mut self, a: Pos, b: Pos, sag: Pos, c: Color, w: i32, o: u8) {
        let mut last = a;
        for i in 1..=18 {
            let u = ratio(i, 18);
            let next = a.lerp(b, u) + sag * (u * (Fixed::ONE - u) * 4);
            self.line(last, next, c, w, o);
            last = next;
        }
    }
    pub fn halo(&mut self, at: Pos, r: i32, c: Color, max: u8) {
        for n in 1..=5 {
            self.spot(at, r * n / 5, c, max / n as u8);
        }
    }
    // Three unequal stitches in place of a check mark.
    pub fn stitch(&mut self, at: Pos, c: Color, o: u8) {
        for (x, h) in [(-6, 6), (0, 8), (5, 5)] {
            self.line(at + p(x - 3, -h), at + p(x + 2, h), c, 2, o);
        }
    }
    pub fn dust(&mut self) {
        if self.still {
            return;
        }
        for i in 0..42 {
            let h = hash(i) as i32 & i32::MAX;
            let x = (h % 1292 + wave(self.t / 2 + h % 359, 19)) - 6;
            let y = ((h / 1423) % 761 + self.t * (1 + i as i32 % 4) / 9) % 761 - 30;
            let o = (39 + wave(self.t * 2 + i as i32 * 13, 36)) as u8;
            self.line(
                p(x, y),
                p(x + 1, y + (h % 4)),
                if i % 5 == 3 { LIGHT } else { PAPER },
                1,
                o,
            );
        }
    }
}

static SKIRT: Path = path!(
    "M -7 -37 Q -15 -39 -15 -31 L -11 -28 Q -10 -20 -20 -7 L -14 -9 L -15 -6 L -6 -9 L -7 -5 L 1 -8 L 3 -5 L 14 -7 L 18 -6 Q 11 -19 10 -29 L 15 -32 Q 12 -38 7 -37 L 3 -41 L -3 -41 Z"
);
static HAIR: Path = path!(
    "M -13 -35 Q -18 -44 -14 -55 Q -10 -65 0 -64 Q 14 -65 16 -51 Q 16 -38 22 -32 L 15 -36 L 18 -29 L 9 -34 L 5 -37 L -5 -36 L -10 -30 L -10 -36 L -18 -29 Z"
);
static MASK: Path = path!(
    "M -9 -52 Q -10 -56 -4 -56 L -5 -50 L 2 -55 L 1 -52 L 8 -57 Q 15 -48 8 -41 Q 0 -34 -8 -42 Z"
);
static SHADOW: Path = path!("M -26 0 Q -21 -5 4 -5 Q 36 -4 30 -1 Q 25 7 3 6 Q -27 5 -26 0 Z");
static BOW: Path = path!("M 0 0 L -9 -6 L -8 1 L -5 5 L 0 1 L 9 6 L 10 -5 Z");

impl Ink<'_, '_> {
    pub fn doll(
        &mut self,
        feet: Pos,
        dir: i32,
        stride: i32,
        moving: bool,
        ghost: bool,
        force: i32,
    ) {
        let coat = if ghost { RED } else { PAPER };
        let hair = if ghost { BLOOD } else { BLACK };
        let accent = if ghost { BLACK } else { RED };
        let mv = if moving { wave(stride, 8) } else { 0 };
        let base = feet + p(0, -mv.abs() / 3 + wave(self.t * 3, 1));
        self.art(&SHADOW, feet + p(0, 1), p(1, 1), 0, BLACK, 213);
        self.halo(feet + p(0, -25), 45, if ghost { RED } else { BLACK }, 54);
        for i in [-1, 1] {
            let foot = feet + p(i * (5 + mv), -i * mv / 4 - 2);
            self.line(base + p(i * 6, -15), foot, BLACK, 7, 250);
            self.line(base + p(i * 6, -15), foot, coat, 3, 245);
            self.line(foot - p(1, 0), foot + p(4 * dir, 0), coat, 3, 255);
            let elbow = base + p(15 * i, -24 - i * mv / 2 - force);
            let wrist = base + p((17 + force) * i, -17 - mv * i - force);
            self.line(base + p(11 * i, -34), elbow, BLACK, 8, 227);
            self.line(elbow, wrist, BLACK, 7, 236);
            self.line(base + p(11 * i, -34), elbow, coat, 5, 255);
            self.line(elbow, wrist, coat, 4, 250);
            self.spot(wrist, 3, coat, 255);
        }
        for i in 1..=4 {
            let mut tail = base + p(-dir * 10, -42 + i * 2);
            for j in 1..=4 {
                let tip = base
                    + p(
                        -dir * (9 + j * (2 + i + mv.abs() / 3)),
                        -43 + j * 4 + i * 2 + wave(self.t * 6 + j * 48 + i * 11, 5),
                    );
                self.line(tail, tip, hair, 5 - i, 225);
                tail = tip;
            }
        }
        self.art(&SKIRT, base, p(dir, 1), mv / 2, coat, 255);
        for i in [-9, 0, 7] {
            self.line(
                base + p(i, -10),
                base + p(i / 2, -26),
                if ghost { BLACK } else { GREY },
                1,
                125,
            );
        }
        let brow = base + p(dir, -1 - force / 3);
        self.art(&HAIR, brow, p(dir, 1), mv / 3, hair, 255);
        self.art(&MASK, brow + p(dir * 2, 0), p(dir, 1), mv / 3, coat, 255);
        for i in [-1, 1] {
            self.spot(brow + p(4 * dir + 4 * i, -47), 2, BLACK, 255);
            if ghost {
                self.line(
                    brow + p(4 * dir + 4 * i, -47),
                    brow + p(4 * dir + 3 * i, -40),
                    BLACK,
                    1,
                    195,
                );
            }
        }
        if ghost {
            self.line(brow + p(-3, -41), brow + p(6, -43), PAPER, 1, 230);
            for x in [-1, 1, 4] {
                self.line(brow + p(x, -44), brow + p(x + 1, -40), BLACK, 1, 255);
            }
            self.line(brow + p(-10, -55), brow + p(10, -58), LIGHT, 1, 255);
        }
        self.art(&BOW, base + p(0, -35), p(1, 1), mv, accent, 255);
        self.line(
            base + p(0, -34),
            base + p(-dir * 11, -17 + mv / 3),
            accent,
            2,
            255,
        );
        self.line(base + p(0, -34), base + p(6, -21), accent, 2, 227);
    }
}
