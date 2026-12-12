//! A single strip of time feeds both the delayed walking partner and the last room's snare.
use mirui::prelude::{Fixed, Point};
use std::ops::{Add, Mul, Sub};

pub const STEP_MS: u16 = 20;
pub const LAG: usize = 2_000 / STEP_MS as usize;
pub const TAIL: usize = 3_400 / STEP_MS as usize;
const N: usize = TAIL + 2;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Pos {
    pub x: Fixed,
    pub y: Fixed,
}
pub const fn p(x: i32, y: i32) -> Pos {
    Pos {
        x: Fixed::from_int(x),
        y: Fixed::from_int(y),
    }
}
pub const fn ratio(a: i32, b: i32) -> Fixed {
    Fixed::from_ratio(a, b)
}

impl From<Pos> for Point {
    fn from(v: Pos) -> Self {
        Point::new(v.x, v.y)
    }
}
impl Add for Pos {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self {
            x: self.x + b.x,
            y: self.y + b.y,
        }
    }
}
impl Sub for Pos {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self {
            x: self.x - b.x,
            y: self.y - b.y,
        }
    }
}
impl Mul<Fixed> for Pos {
    type Output = Self;
    fn mul(self, t: Fixed) -> Self {
        Self {
            x: self.x * t,
            y: self.y * t,
        }
    }
}
impl Pos {
    pub fn dot(self, b: Self) -> Fixed {
        self.x * b.x + self.y * b.y
    }
    pub fn len(self) -> Fixed {
        self.dot(self).sqrt()
    }
    pub fn normal(self) -> Self {
        let d = self.len();
        if d < Fixed::from_ratio(1, 8) {
            return p(0, 0);
        }
        Self {
            x: self.x / d,
            y: self.y / d,
        }
    }
    pub fn near(self, other: Self, r: i32) -> bool {
        let v = self - other;
        v.dot(v) <= Fixed::from_int(r * r)
    }
    pub fn towards(self, dest: Self, step: Fixed) -> Self {
        let v = dest - self;
        if v.len() <= step {
            dest
        } else {
            self + v.normal() * step
        }
    }
    pub fn lerp(self, dest: Self, t: Fixed) -> Self {
        self + (dest - self) * t
    }
    pub fn perp(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }
    pub fn clamp(self, low: Self, high: Self) -> Self {
        Self {
            x: self.x.clamp(low.x, high.x),
            y: self.y.clamp(low.y, high.y),
        }
    }
    pub fn polar(angle: i32, r: i32) -> Self {
        let a = Fixed::from_int(angle.rem_euclid(360));
        Self {
            x: Fixed::sin_deg(a) * r,
            y: -Fixed::cos_deg(a) * r,
        }
    }
}

/// A stitch only parts along the stretched interior of the thread.
pub fn cuts(a: Pos, b: Pos, knot: Pos) -> bool {
    let line = b - a;
    let len_sq = line.dot(line);
    if len_sq < Fixed::from_int(98 * 98) {
        return false;
    }
    let t = (knot - a).dot(line) / len_sq;
    t > ratio(1, 20) && t < ratio(19, 20) && a.lerp(b, t).near(knot, 24)
}

#[derive(Clone, Copy)]
pub struct Trail {
    buffer: [Pos; N],
    head: usize,
}
impl Trail {
    pub fn new(origin: Pos) -> Self {
        Self {
            buffer: [origin; N],
            head: 0,
        }
    }
    pub fn put(&mut self, point: Pos) {
        self.head = (self.head + 1) % N;
        self.buffer[self.head] = point;
    }
    pub fn past(&self, age: usize) -> Pos {
        debug_assert!(age < N);
        self.buffer[(self.head + N - age) % N]
    }
    /// Cross the closing segment against an even–odd ray from the moving quarry.
    /// A 28 px tolerance lets a finger close a loop without exact pixel alignment.
    pub fn encloses(&self, subject: Pos) -> Option<usize> {
        let head = self.past(0);
        if head == self.past(1) {
            return None;
        }
        let mut inside = false;
        let mut last = head;
        for i in 1..=TAIL {
            let here = self.past(i);
            inside ^= cross_ray(last, here, subject);
            if i > 16 && head.near(here, 28) && (inside ^ cross_ray(here, head, subject)) {
                return Some(i);
            }
            last = here;
        }
        None
    }
}
fn cross_ray(a: Pos, b: Pos, q: Pos) -> bool {
    if (a.y > q.y) == (b.y > q.y) {
        return false;
    }
    let ab = b - a;
    let aq = q - a;
    let cross = ab.x * aq.y - ab.y * aq.x;
    if ab.y > Fixed::ZERO {
        cross > Fixed::ZERO
    } else {
        cross < Fixed::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn echo_is_exactly_two_seconds_late_after_many_wraps() {
        let mut trail = Trail::new(p(0, 0));
        for k in 1..8000 {
            trail.put(p(k, 1));
            if k > LAG as i32 {
                assert_eq!(trail.past(LAG), p(k - LAG as i32, 1));
            }
        }
    }
    #[test]
    fn mirror_accepts_either_direction_and_rejects_open_or_empty_loops() {
        let c = p(621, 411);
        for direction in [-1, 1] {
            let mut trail = Trail::new(c + Pos::polar(0, 98));
            for i in 1..50 {
                trail.put(c + Pos::polar(i * 6 * direction, 98));
            }
            assert_eq!(trail.encloses(c), None);
            for i in 50..=60 {
                trail.put(c + Pos::polar(i * 6 * direction, 98));
            }
            assert!(trail.encloses(c).is_some());
            assert_eq!(trail.encloses(c + p(161, 0)), None);
        }
    }
    #[test]
    fn point_or_slack_cannot_cut_a_knot() {
        assert!(!cuts(p(0, 0), p(0, 0), p(0, 0)));
        assert!(!cuts(p(0, 0), p(75, 0), p(35, 0)));
        assert!(!cuts(p(20, 10), p(520, 10), p(780, 10)));
        assert!(cuts(p(980, 421), p(203, 327), p(580, 381)));
    }
}
