//! A visitor may disobey the instruction on the photograph.
use crate::thread::{Pos, p};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    SelfPortrait,
    Mother,
    Sister,
}

impl Face {
    pub const ALL: [Face; 3] = [Self::SelfPortrait, Self::Mother, Self::Sister];
    pub const fn center(self) -> Pos {
        match self {
            Self::SelfPortrait => p(389, 285),
            Self::Mother => p(641, 214),
            Self::Sister => p(922, 277),
        }
    }
    fn contains(self, at: Pos) -> bool {
        let v = at - self.center();
        let x = v.x.to_int();
        let y = v.y.to_int();
        x.abs() < 125 && y.abs() < 178 && 2 * x * x + y * y < 30000
    }
    pub fn epigraph(self) -> &'static str {
        match self {
            Self::SelfPortrait => "我划掉了自己。妹妹从相纸里伸手，握住我的手。",
            Self::Sister => "照片背面是我的字。「妈，第四声是风。别开门。」",
            Self::Mother => "妈妈的脸没了。相纸背面写着「轮到你了」。",
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct Scratch {
    pub a: Pos,
    pub b: Pos,
}

pub struct Album {
    pub erased: Option<Face>,
    pub scores: [u16; 3],
    pub strokes: [Scratch; 72],
    pub count: usize,
    pub tip: Option<Pos>,
    pub changed: u32,
}
impl Default for Album {
    fn default() -> Self {
        Self {
            erased: None,
            scores: [0; 3],
            strokes: [Scratch::default(); 72],
            count: 0,
            tip: None,
            changed: 0,
        }
    }
}
impl Album {
    pub fn carve(&mut self, at: Pos, down: bool, age: u32) -> bool {
        if self.erased.is_some() {
            return false;
        }
        let last = if down { None } else { self.tip };
        let Some(face) = Face::ALL.into_iter().find(|f| f.contains(at)) else {
            self.tip = None;
            return false;
        };
        let i = face as usize;
        let start = last.filter(|point| face.contains(*point));
        if let Some(previous) = start
            && previous.near(at, 7)
        {
            return false;
        }
        let power = if let Some(from) = start {
            (at - from).len().to_int().clamp(7, 120) as u16
        } else {
            50
        };
        let center = at;
        let dy = if self.count.is_multiple_of(2) {
            33
        } else {
            -31
        };
        self.strokes[self.count % self.strokes.len()] = if let Some(a) = start {
            Scratch { a, b: at }
        } else {
            Scratch {
                a: center - p(24, dy),
                b: center + p(24, dy),
            }
        };
        self.count += 1;
        self.tip = Some(at);
        self.scores[i] = self.scores[i].saturating_add(power);
        if self.scores[i] >= 250 {
            self.erased = Some(face);
            self.changed = age;
        }
        down || self.count.is_multiple_of(5) || self.erased.is_some()
    }
}
