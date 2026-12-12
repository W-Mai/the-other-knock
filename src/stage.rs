use crate::{
    album::Face,
    house::*,
    ink::*,
    show::Game,
    thread::{LAG, Pos, TAIL, p, ratio},
};
use mirui::prelude::*;

#[component]
pub struct PaperTheatre {
    pub game: model!(Game),
}

#[component]
pub struct Curtain {
    pub game: model!(Game),
}

#[component]
#[derive(Default)]
pub struct Knocker {
    #[property]
    pub touched: Fixed,
    #[property]
    pub echo: Fixed,
}

#[view(component=Knocker, invalidation=Visual)]
pub fn count(k: component!(), out: paint!()) {
    let mut q = Ink::begin(out, 0, false);
    let pt = p(20, 20);
    let n = k.touched.clamp(Fixed::ZERO, Fixed::ONE);
    let v = k.echo.clamp(Fixed::ZERO, Fixed::ONE);
    let r = 11 + (n * 2).to_int();
    q.ring(pt, r, Color::lerp(ASH, RED, v), 1, 225);
    q.ring(pt, r + 3, Color::lerp(GREY, LIGHT, v), 1, 90);
    q.spot(pt, (n * 8).to_int() + 2, Color::lerp(PAPER, RED, v), 220);
    if n > Fixed::ZERO {
        q.stitch(pt, if v > Fixed::HALF { BLACK } else { BLOOD }, 255);
    }
}

#[view(component=Curtain,priority=64)]
pub fn fade(game: model!(component.game, watch(revision)), paint: paint!()) {
    let s = &game.story;
    let f = if let Some((_, n)) = s.transition {
        FADE - n
    } else {
        s.intro
    };
    if f > 0 {
        let mut q = Ink::begin(paint, s.age, game.reduced);
        q.fill(p(0, 0), WIDTH, HEIGHT, BLACK, (f * 255 / FADE) as u8);
    }
}
#[view(component=PaperTheatre,priority=60)]
pub fn performance(game: model!(component.game, watch(revision)), paint: paint!()) {
    let s = &game.story;
    let mut q = Ink::begin(paint, s.age, game.reduced);
    match s.scene {
        Scene::Knock => q.cover(s),
        Scene::Hall => q.threshold(s),
        Scene::Table => q.table(s),
        Scene::Eye => q.underneath(s),
        Scene::Album => q.album(s),
        Scene::Needle => q.seam(s),
        Scene::Doors => q.doors(s),
        Scene::End(e) => q.end(s, e),
    }
    q.dust();
    // Feather a little soot behind the controls, including on bright plates.
    for j in 0..16 {
        let w = 242 - j * 2;
        q.fill(p(WIDTH - w, j * 6), w, 6, BLACK, (153 - j * 10) as u8);
    }
    if s.scene.movable() {
        q.walkers(s);
    }
    for burst in &s.bursts {
        if burst.live {
            let a = i32::from(burst.age);
            let c = if burst.white { PAPER } else { LIGHT };
            let r = if q.still { 25 } else { 12 + a * 2 - a * a / 46 };
            q.ring(burst.at, r, c, 1, (172 - 4 * a) as u8);
            if a < 20 {
                q.ring(burst.at, r + 9, c, 1, (100 - 5 * a) as u8);
            }
        }
    }
    if !matches!(s.scene, Scene::Knock | Scene::End(_)) {
        for j in 0..16 {
            q.fill(p(0, 585 + j * 6), 1280, 6, BLACK, (j * 15) as u8);
        }
        q.fill(p(0, 681), 1280, 39, BLACK, 241);
        q.line(p(32, 32), p(32, 58), RED, 3, 240);
    }
    if s.pulse > 0 && !q.still {
        let o = s.pulse as u8;
        let c = if s.scene == Scene::Hall { PAPER } else { BLOOD };
        q.fill(p(0, 0), WIDTH, HEIGHT, c, o);
        if s.pulse > 16 {
            for n in 0..12 {
                let y = (hash((q.t + 87 * n) as u32) % 720) as i32;
                q.line(p(0, y), p(1280, y + n % 2), RED, 1, o * 2);
            }
        }
    }
}

impl Ink<'_, '_> {
    fn cover(&mut self, s: &Story) {
        let throb = wave(self.t * 2, 6);
        // A thread runs out of the mouth, through the name and on to the visitor.
        let left = p(0, 308);
        let hook = p(282, 316);
        let end = p(868, 362);
        self.silk(left, hook, p(5, -22 + throb / 2), RED, 1, 209);
        self.silk(left + p(0, -7), hook, p(4, -8 - throb / 2), BLOOD, 1, 177);
        self.silk(hook, end, p(20, 38 + throb), RED, 2, 212);
        self.silk(hook + p(0, 6), end, p(2, 54 + throb), LIGHT, 1, 171);
        self.silk(
            p(480, 341),
            p(923, 353),
            p(-14, 72 + throb * 2),
            BLOOD,
            1,
            163,
        );
        self.silk(p(456, 342), p(472, 343), p(-9, 15 + throb / 2), RED, 1, 195);
        self.silk(p(506, 352), p(488, 344), p(12, -18), RED, 1, 252);
        self.stitch(p(481, 345), LIGHT, 230);
        self.line(p(84, 196), p(131, 196), RED, 2, 228);
        self.line(p(84, 197), p(102, 192), RED, 1, 184);
        for (i, eye) in [p(754, 220), p(905, 105), p(1080, 102)]
            .into_iter()
            .enumerate()
        {
            let aim = eye + (s.last_hit - eye).normal() * (3 + (i as i32)).into();
            let o = (116 + wave(self.t * 2 + 100 * i as i32, 40)) as u8;
            self.halo(aim, 10, RED, o / 4);
            self.spot(aim, 2, LIGHT, o);
        }
        if s.pulse > 0 {
            self.silk(
                end,
                s.last_hit,
                p(0, i32::from(s.pulse) * 3),
                RED,
                1,
                (s.pulse * 18) as u8,
            );
        }
    }
    fn walkers(&mut self, s: &Story) {
        let w = &s.actor;
        let needle = s.scene == Scene::Needle;
        let echo = if needle { s.snare.spirit } else { s.echo() };
        if !needle {
            let lag = if s.scene == Scene::Table { 0 } else { 12 };
            for i in (2..LAG).step_by(3) {
                let a = w.trail.past(i);
                let b = w.trail.past(i + 3);
                self.line(a, b, RED, 1, (35 + i) as u8);
                if i % 15 == 2 && !a.near(b, 3) {
                    self.line(a, a + (a - b).normal().perp() * 3.into(), PAPER, 2, 135);
                }
            }
            if !w.pos.near(echo, 22) {
                let slack = p(0, lag);
                self.silk(w.pos, echo, slack, BLACK, 5, 190);
                self.silk(w.pos, echo, slack, LIGHT, 2, 245);
                if lag == 0 {
                    self.silk(w.pos, echo, p(1, wave(self.t * 16, 2)), PAPER, 1, 135);
                }
            }
        }
        if !w.pos.near(w.goal, 20) && w.keys == 0 && s.stun == 0 {
            self.ring(w.goal, 9, PAPER, 1, 147);
            self.spot(w.goal, 2, PAPER, 190);
        }
        let before = w.trail.past(LAG + 1);
        let opposite = if needle {
            w.pos.x - echo.x
        } else {
            echo.x - before.x
        };
        let dir = if opposite < 0 { -1 } else { 1 };
        if needle || !echo.near(w.pos, 15) {
            let moving = if needle {
                s.snare.bind == 0 && s.snare.hugging == 0
            } else {
                echo != before
            };
            self.doll(
                echo,
                dir,
                self.t * 17,
                moving,
                true,
                if needle { 6 } else { 0 },
            );
        } else if s.actor.moved {
            self.doll(echo + p(-6, 2), dir, self.t * 8, false, true, 0);
        }
        self.doll(
            w.pos,
            w.facing,
            w.pace,
            w.pos != w.before,
            false,
            if s.stun > 0 { 6 } else { 0 },
        );
        self.spot(w.pos, 3, PAPER, 216);
        if needle && let Some(face) = s.photo.erased {
            let head = if face == Face::Sister {
                echo + p(0, -49)
            } else {
                w.pos + p(0, -50)
            };
            for i in -2..3 {
                self.line(
                    head + p(-9, i * 2 + 5),
                    head + p(9, i * 3 - 5),
                    if face == Face::SelfPortrait {
                        BLACK
                    } else {
                        PAPER
                    },
                    1,
                    234,
                );
            }
            self.stitch(head, if face == Face::Sister { BLACK } else { BLOOD }, 240);
        }
        if needle && s.snare.hugging > 0 {
            self.arc(
                w.pos + p(0, -32),
                46,
                i32::from(s.snare.hugging) * 360 / 100,
                PAPER,
                2,
                240,
            );
        }
    }
    fn deface(&mut self, s: &Story) {
        let photo = &s.photo;
        if photo.erased != Some(Face::Sister)
            && let Some(face) = photo.erased
        {
            // The last marks spread on their own. Lines lie on the paper's surface.
            let c = face.center();
            let n = (s.age.saturating_sub(photo.changed).min(31) as i32) * 4;
            for k in 0..n {
                let seed = hash(k as u32 + 73);
                let j = seed as i32 & 0x7fffffff;
                let a = c + p(j % 188 - 105, (j / 277) % 257 - 83);
                let b = a + p(37 + (j / 37) % 121, -44 - (j / 433) % 116);
                self.line(
                    a,
                    b,
                    if k % 5 == 0 { BLACK } else { PAPER },
                    1 + j % 2,
                    85 + (j % 147) as u8,
                );
            }
            let a = c + p(-41, 154);
            let b = c + p(34, -162);
            self.line(a, b, BLOOD, 2, 226);
            for j in 1..10 {
                if n >= j * 12 {
                    let at = a.lerp(b, ratio(j, 10));
                    self.line(at + p(-16, -3), at + p(20, 4), BLACK, 4, 200);
                    self.line(at + p(-16, -5), at + p(20, 3), RED, 2, 253);
                }
            }
        }
        for (j, stroke) in photo.strokes[..photo.count.min(photo.strokes.len())]
            .iter()
            .enumerate()
        {
            let delta = stroke.b - stroke.a;
            let v = delta.normal().perp();
            self.line(stroke.a, stroke.b, BLACK, 4, 206);
            for i in -2..=2 {
                let off = v * (i * 4).into();
                self.line(
                    stroke.a + off,
                    stroke.b + off + p(i * 2, -i),
                    if (j + i.unsigned_abs() as usize).is_multiple_of(7) {
                        BLOOD
                    } else {
                        PAPER
                    },
                    i32::from(i == 0) + 1,
                    209,
                );
            }
        }
    }
    fn album(&mut self, s: &Story) {
        self.deface(s);
        if s.album == 2 {
            let to = Face::Sister.center();
            self.silk(
                p(657, 596),
                to + p(77, 87),
                p(106, 46 + wave(self.t * 3, 8)),
                RED,
                1,
                206,
            );
            self.stitch(to + p(77, 87), LIGHT, 252);
            for face in Face::ALL {
                let value = s.photo.scores[face as usize];
                if value != 0 {
                    let at = face.center() + p(0, 182);
                    self.line(at - p(62, 0), at + p(63, 0), BLACK, 6, 245);
                    self.line(
                        at - p(62, 0),
                        at + p(i32::from(value / 2) - 62, 0),
                        RED,
                        3,
                        251,
                    );
                }
            }
        }
        for i in 0..4 {
            let at = p(592 + i * 32, 591);
            if i <= s.album as i32 {
                self.stitch(at, RED, 242);
            } else {
                self.spot(at, 2, ASH, 192);
            }
        }
    }
    fn end(&mut self, s: &Story, e: Ending) {
        if e == Ending::Mother {
            self.deface(s);
        }
        if e != Ending::Copy {
            for j in 0..24 {
                self.fill(
                    p(j * 35, 0),
                    35,
                    720,
                    BLACK,
                    (253 - (j * j * 240 / 529)) as u8,
                );
            }
        }
        self.silk(p(0, 260), p(327, 262), p(0, -9), RED, 1, 215);
        self.silk(
            p(327, 262),
            p(790, 320),
            p(0, 23 + wave(self.t * 2, 4)),
            BLOOD,
            1,
            151,
        );
        for i in 0..4 {
            let a = p(108 + i * 36, 640);
            if s.endings & (1 << i) != 0 {
                self.stitch(a, RED, 255);
            } else {
                self.ring(a, 6, GREY, 1, 190);
            }
        }
    }
}

static PALM: Path = path!(
    "M -14 29 L -14 20 Q -26 10 -27 -2 Q -27 -8 -23 -5 L -16 3 L -18 -17 Q -18 -25 -13 -21 L -10 -6 L -11 -29 Q -10 -35 -6 -30 L -4 -7 L -3 -35 Q -1 -40 3 -35 L 3 -8 L 6 -30 Q 10 -36 12 -30 L 11 -6 L 15 -20 Q 20 -25 21 -18 L 18 5 Q 18 14 12 20 L 13 28 Z"
);
impl Ink<'_, '_> {
    fn threshold(&mut self, s: &Story) {
        for (i, &at) in PRINTS.iter().enumerate() {
            let touched = s.lock.pressed[i] || s.lock.opened;
            let r = if i == 0 { 1 } else { -1 };
            let c = if touched { RED } else { PAPER };
            let o = if touched || s.lock.visited == (i == 1) {
                245
            } else {
                150
            };
            self.halo(at, 76, BLACK, 107);
            self.ring(at, 53, c, 1, o - 66);
            self.ring(at, 57, c, 1, 77);
            self.art(&PALM, at, p(r, 1), -r * 12, c, o);
            self.stitch(at + p(0, 5), if touched { BLACK } else { BLOOD }, 224);
            if !s.lock.opened && (s.lock.visited == (i == 1) || s.lock.pressed[i]) {
                let pt = at + p(0, -82 + wave(self.t * 5, 5));
                self.line(pt + p(-7, -7), pt, LIGHT, 2, 255);
                self.line(pt + p(7, -7), pt, LIGHT, 2, 255);
            }
            self.silk(
                at + p(25 * r, -49),
                DOOR,
                p(0, 55 + wave(self.t * 2, 5)),
                if touched { RED } else { BLOOD },
                if touched { 2 } else { 1 },
                o,
            );
        }
        if s.lock.opened {
            self.halo(DOOR, 107, PAPER, 39);
            self.ring(DOOR, 38 + wave(self.t * 4, 6), PAPER, 2, 193);
            self.ring(DOOR, 46 + wave(self.t * 4, 6), PAPER, 1, 122);
        }
    }
    fn table(&mut self, s: &Story) {
        let sup = &s.supper;
        for (n, &a) in KNOTS.iter().enumerate() {
            let mouth = MOUTHS[n];
            let twist = wave(self.t * 3 + 85 * n as i32, 9);
            if sup.cut & (1 << n) == 0 {
                self.silk(mouth, a, p(twist - 5, 11), BLACK, 4, 117);
                self.silk(mouth, a, p(twist - 5, 11), RED, 2, 209);
                self.silk(mouth + p(4, 0), a, p(twist + 6, 7), RED, 1, 143);
                self.stitch(mouth, BLOOD, 197);
                self.halo(a, 46, RED, 48);
                self.spot(a, 18, BLACK, 237);
                self.ring(a, 24 + wave(self.t * 4 + 37 * n as i32, 2), RED, 1, 187);
                for i in 0..4 {
                    let angle = i * 90 + self.t;
                    let b = a + Pos::polar(angle, 13);
                    self.ring(b, 8, if i % 2 == 0 { LIGHT } else { RED }, 2, 249);
                    self.line(b, a, RED, 2, 255);
                }
                self.stitch(a, PAPER, 250);
                self.spot(a, 3, RED, 253);
            } else {
                self.spot(a, 32, BLACK, 176);
                self.art(&LIPS, mouth, p(1, 1), [-19, -8, 4, 11, 16][n], BLACK, 237);
                self.silk(
                    mouth + p(6, -3),
                    mouth + p(8 + twist, 18),
                    p(3, 5),
                    RED,
                    1,
                    230,
                );
                self.line(a + p(-17, 22), a + p(16, 22), BLOOD, 1, 239);
            }
        }
        if s.guiding()
            && let Some((_, &at)) = KNOTS
                .iter()
                .enumerate()
                .find(|(i, _)| sup.cut & (1 << i) == 0)
        {
            let v = if at.x > 980 { p(91, 82) } else { p(107, -86) };
            let first = at - v;
            let last = at + v;
            for j in 0..24 {
                if (9..=14).contains(&j) {
                    continue;
                }
                self.line(
                    first.lerp(last, ratio(j * 2, 48)),
                    first.lerp(last, ratio(j * 2 + 1, 48)),
                    PAPER,
                    1,
                    229,
                );
            }
            self.ring(first, 13, ASH, 1, 188);
            self.ring(last, 13, ASH, 1, 188);
            let cursor = first.lerp(last, ratio(self.t % 86, 85));
            self.spot(cursor, 4, PAPER, 226);
        }
        if sup.reach > 0 {
            let t = sup.reach as i32;
            let at = sup.hand;
            if t > 34 {
                self.spot(at, 74, BLOOD, 59);
                self.ring(at, 74, RED, 2, 239);
                self.ring(at, 74 + (t - 34) * 2, RED, 1, 165);
                self.arc(at, 78, (82 - t) * 360 / 48, LIGHT, 3, 214);
                self.stitch(at, LIGHT, 220);
            }
            let t_in = if t >= 34 {
                ratio((63 - t).clamp(0, 29), 29)
            } else {
                ratio(t.min(26), 26)
            };
            let travel = t_in * t_in * (Fixed::from_int(3) - t_in * 2);
            let edge = p(if sup.side < 0 { -95 } else { 1375 }, at.y.to_int() + 86);
            let wrist = edge.lerp(at + p(sup.side * 64, 6), travel);
            let squeeze = (16 - (t - 33).abs()).max(0);
            self.hand(wrist, sup.side, squeeze);
        }
    }

    fn hand(&mut self, wrist: Pos, side: i32, grip: i32) {
        // The wrist leads. Each successive phalanx buckles a little later.
        let far = wrist + p(709 * side, 91);
        self.line(far, wrist, BLACK, 96, 242);
        self.line(far + p(0, -33), wrist + p(0, -32), GREY, 2, 155);
        self.line(far + p(0, 35), wrist + p(0, 33), GREY, 1, 115);
        for i in -2..3 {
            self.line(
                wrist + p(160 * side, 22 + i * 10),
                wrist + p(23 * side, i * 9),
                BLOOD,
                1,
                144,
            );
            self.line(
                wrist + p((27 + i * 3) * side, -36),
                wrist + p((35 + i * 4) * side, 35),
                ASH,
                2,
                151,
            );
        }
        self.art(&FIST, wrist, p(-side, 1), 0, ASH, 254);
        for i in 0..5 {
            let dy = [-29, -20, -5, 10, 23][i];
            let tip = [-55, -26, -7, 22, 57][i];
            let size = [29, 36, 44, 38, 31][i];
            let mut joint = wrist + p(-side * [0, 29, 36, 32, 22][i], dy);
            let knuckle = joint;
            for n in 0..3 {
                let angle = 90 + tip + grip * (n + 1) * if i < 3 { 1 } else { -1 };
                let dir = Pos::polar(angle, size - 6 * n);
                let next = joint
                    + Pos {
                        x: dir.x * (-side),
                        y: dir.y,
                    };
                let width = 15 - n * 3;
                self.line(joint, next, BLACK, width + 4, 255);
                self.line(joint, next, if n == 2 { GREY } else { ASH }, width, 255);
                self.line(joint + p(1, -1), next + p(1, -1), PAPER, 2, 212);
                self.spot(joint, width / 2, ASH, 255);
                self.line(
                    joint + p(-2, -width / 3),
                    joint + p(2, width / 3),
                    BLACK,
                    1,
                    146,
                );
                if n == 2 {
                    let nail = next + (next - joint).normal() * 10.into();
                    self.line(next, nail, BLACK, 6, 255);
                    self.line(next, nail, LIGHT, 1, 225);
                    self.line(nail, nail + p(-10 * side, 19), BLOOD, 1, 193);
                }
                joint = next;
            }
            self.line(knuckle, wrist + p(10 * side, dy / 3), GREY, 2, 243);
        }
        self.stitch(wrist + p(-side * 12, 4), BLOOD, 251);
    }
}
static LIPS: Path = path!("M -13 0 Q -2 -4 14 -1 Q 8 5 1 6 Q -6 6 -13 0 Z");
static FIST: Path = path!("M -19 -27 Q 10 -34 33 -29 L 44 0 L 29 27 Q 21 30 -18 23 Z");
impl Ink<'_, '_> {
    fn underneath(&mut self, s: &Story) {
        let eye = s.eye;
        let phase = eye.phase();
        let center = p(640, 104);
        let pupil = center + (s.echo() - p(640, 400)) * ratio(1, 27);
        let recording = eye.recording();
        let attentive = eye.watching();
        let c = if recording || attentive { LIGHT } else { PAPER };
        let bright = if attentive {
            226
        } else if recording {
            97
        } else {
            16
        };
        self.halo(pupil, 53, RED, bright / 2);
        self.spot(pupil, if attentive { 18 } else { 12 }, BLACK, 220);
        self.spot(pupil, if attentive { 8 } else { 3 }, RED, bright);
        self.spot(pupil + p(3, -4), 2, PAPER, 215);
        self.line(p(490, 204), p(790, 204), BLACK, 7, 220);
        self.line(p(490, 204), p(790, 204), ASH, 1, 116);
        for x in [0, MEMORY_BEGINS, MEMORY_ENDS, GAZE_ENDS] {
            let x = 490 + (x as i32 * 300 / EYE_PERIOD as i32);
            self.stitch(p(x, 204), if x == 490 { ASH } else { RED }, 198);
        }
        let at = 490 + (phase as i32 * 300 / EYE_PERIOD as i32);
        self.line(p(490, 204), p(at, 204), c, 2, 225);
        self.spot(p(at, 204), 4, c, 255);
        self.line(p(622, 204), p(694, 204), RED, 4, 199);
        for j in 0..3 {
            let spot = p(60 + 37 * j, 94);
            if j < (eye.collected as i32) {
                self.art(
                    &PHOTO,
                    spot,
                    Pos {
                        x: Fixed::HALF,
                        y: Fixed::HALF,
                    },
                    -8 + j * 5,
                    if j < eye.pocket as i32 { PAPER } else { RED },
                    252,
                );
                self.art(
                    &SISTER,
                    spot,
                    Pos {
                        x: Fixed::HALF,
                        y: Fixed::HALF,
                    },
                    -8 + j * 5,
                    BLACK,
                    244,
                );
            } else {
                self.ring(spot, 5, ASH, 1, 212);
            }
        }
        if eye.pocket < 3 && eye.collected == eye.pocket && eye.finished == 0 && !eye.failed {
            let at = PIECES[eye.collected as usize];
            let j = eye.collected as i32;
            self.halo(at, 53, PAPER, 43);
            self.ring(at, 43 + wave(self.t * 5, 4), PAPER, 1, 154);
            let drift = wave(self.t * 3, 3);
            self.art(&PHOTO, at, p(1, 1), -15 + 19 * j + drift, PAPER, 254);
            self.art(&SISTER, at, p(1, 1), -15 + 19 * j + drift, BLACK, 238);
            self.line(at + p(-14, 3), at + p(12, -5), RED, 2, 249);
            self.stitch(at + p(0, -2), BLOOD, 248);
        }
        if eye.collected > eye.pocket && !eye.torn {
            let at = eye.anchor;
            self.art(&PHOTO, at, p(1, 1), -8, PAPER, 244);
            self.art(&SISTER, at, p(1, 1), -8, BLACK, 238);
            self.stitch(at, BLOOD, 252);
            if eye.pulling() {
                self.ring(at, TEAR, PAPER, 2, 221);
                self.ring(at, TEAR + 4, ASH, 1, 155);
                let left = ((GAZE_ENDS - phase) * 360 / (GAZE_ENDS - MEMORY_ENDS)) as i32;
                self.arc(at, TEAR - 6, left, LIGHT, 3, 245);
                for deg in [0, 90, 180, 270] {
                    let tip = at + Pos::polar(deg, TEAR + 16 + wave(self.t * 12, 5));
                    self.line(tip + Pos::polar(deg - 142, 14), tip, PAPER, 2, 251);
                    self.line(tip + Pos::polar(deg + 142, 14), tip, PAPER, 2, 251);
                }
            }
        }
        if recording {
            let pos = s.actor.pos + p(0, -25);
            let remaining = (MEMORY_ENDS - phase) * 360 / TIMING_WINDOW;
            self.halo(pos, 74, BLOOD, 66);
            self.ring(pos, 53, BLOOD, 1, 222);
            self.arc(pos, 53, remaining as i32, LIGHT, 3, 245);
            self.line(pos + p(-9, -53), pos + p(-9, -70), LIGHT, 5, 254);
            self.line(pos + p(3, -53), pos + p(3, -70), LIGHT, 5, 254);
        } else if attentive {
            let pos = s.echo() + p(0, -29);
            for x in [-33, -14, 14, 33] {
                self.line(
                    pupil,
                    pos + p(x, 0),
                    RED,
                    1,
                    if x.abs() > 15 { 184 } else { 119 },
                );
            }
            self.ring(pos, 43, RED, 2, 220);
            self.arc(
                pos,
                49,
                ((phase - GAZE_BEGINS) * 360 / TIMING_WINDOW) as i32,
                LIGHT,
                3,
                240,
            );
        }
    }
    fn seam(&mut self, s: &Story) {
        let n = s.snare;
        let spirit = n.spirit;
        let thread = &s.actor.trail;
        let center = spirit + p(0, -28);
        if !s.actor.moved {
            // A running stitch around her is an invitation. It disappears on the first step.
            for j in 0..36 {
                self.line(
                    spirit + Pos::polar(j * 10, 135),
                    spirit + Pos::polar(j * 10 + 5, 135),
                    PAPER,
                    1,
                    130,
                );
            }
            let pos = spirit + Pos::polar(self.t * 3, 135);
            self.spot(pos, 3, ASH, 207);
            self.stitch(pos, RED, 201);
        }
        self.halo(center, 61, RED, 40);
        for k in [-2, -1, 1, 2] {
            self.silk(
                p(641 + 18 * k, 133),
                center + p(6 * k, -13),
                p(k * 9 + wave(self.t * 2 + k * 72, 5), 39),
                RED,
                1,
                128,
            );
        }
        if n.caught == 1 {
            self.stitch(spirit + p(0, -79), PAPER, 217);
        }
        let mut last = s.actor.goal;
        for &queued in &s.route {
            self.line(last, queued, PAPER, 1, 140);
            last = queued;
        }
        if n.bind == 0 {
            for i in (1..=TAIL).rev() {
                let a = thread.past(i - 1);
                let b = thread.past(i);
                if a == b {
                    continue;
                }
                let opa = (255 - i * 202 / TAIL) as u8;
                self.line(a, b, BLACK, 6, opa);
                self.line(a, b, LIGHT, 3, opa);
                self.line(a, b, PAPER, 1, opa / 2);
                if i % 4 == 1 {
                    let normal = (a - b).normal().perp() * 4.into();
                    self.line(a - normal, a + normal, RED, 2, opa);
                }
            }
        }
        if n.bind > 0 {
            let dt = if n.finish > 0 {
                s.age - n.finish
            } else {
                u32::from(65 - n.bind)
            };
            let f = ratio(dt.min(58) as i32, 58);
            for i in (1..=TAIL).step_by(2) {
                let vertex = |j: usize| {
                    thread
                        .past(j)
                        .lerp(center + Pos::polar((j * 8) as i32, 36), f)
                };
                self.line(vertex(i - 1), vertex(i + 1), LIGHT, 2, 221);
            }
            self.ring(center, 37, PAPER, 1, 193);
            for i in 0..(dt.min(54) / 6) as i32 {
                self.line(
                    center + Pos::polar(i * 40, 38),
                    center + Pos::polar(i * 40 + 165, 36),
                    RED,
                    2,
                    233,
                );
                self.stitch(center + Pos::polar(i * 40, 38), BLOOD, 199);
            }
        }
    }
    fn doors(&mut self, s: &Story) {
        let v = s.verdict;
        let ready = s.age >= s.beat.ready();
        for (j, door) in HINGES.into_iter().enumerate() {
            let eye = p(door.x.to_int(), 195);
            let n = v.sounded[j] as i32;
            if v.pulse[j] > 0 {
                let dt = s.age - v.pulse[j];
                let alpha = if dt < 36 { 239 - dt as u8 * 5 } else { 59 };
                self.halo(eye, 51, RED, alpha / 2);
                self.spot(eye, 6, LIGHT, alpha);
                self.ring(eye, 15, RED, 2, alpha);
            }
            if n > 0 {
                self.line(door + p(-62, 0), door + p(62, 0), BLACK, 27, 162);
                self.line(door + p(-71, 0), door + p(71, 0), RED, 1, 250);
                for i in 0..n {
                    let pt = door + p((2 * i + 1 - n) * 16, 0);
                    self.stitch(pt, if i == 3 { LIGHT } else { PAPER }, 240);
                }
            }
            if ready {
                let at = door + p(0, 147);
                self.halo(at, 42, BLACK, 88);
                self.ring(at, 24, ASH, 1, 204);
                self.spot(at, 4, PAPER, 188);
                self.arc(at, 20, 115, ASH, 1, 189);
            }
            if v.opening == Some(j) {
                self.arc(door, 86, v.held as i32 * 360 / HOLD as i32, LIGHT, 3, 254);
                self.ring(door, 89, RED, 1, 191);
            }
        }
        if v.silence > 0 {
            let a = i32::from(v.silence);
            let total = i32::from(SILENCE);
            let d = a * 258 / total;
            self.line(p(640 - d, 555), p(640 + d, 555), RED, 2, 220);
            // A winter night comes inside one flake at a time.
            for i in 1..(a / 3) {
                let h = hash(i as u32 + 333) as i32 & i32::MAX;
                let pt = p(
                    h % 1280 + wave(self.t * 2 + i * 73, 8),
                    ((h / 322) + (a - 3 * i) * (h % 3 + 1)) % 612,
                );
                self.spot(pt, 1 + i % 2, PAPER, (63 + h % 173) as u8);
            }
        }
        if s.snare.escaped && ready {
            self.halo(PHONE, 84, RED, 36);
            self.ring(PHONE, 66 + wave(self.t * 5, 4), PAPER, 1, 186);
            self.stitch(PHONE + p(0, 72), RED, 220);
        }
        if v.opening == Some(2) {
            self.arc(PHONE, 71, v.held as i32 * 360 / HOLD as i32, LIGHT, 3, 245);
        }
    }
}

static PHOTO: Path = path!("M -22 -25 L 16 -25 L 21 -15 L 16 -3 L 20 9 L 14 13 L 17 26 L -22 26 Z");
static SISTER: Path =
    path!("M -18 15 Q -16 8 -8 5 Q -16 -9 -7 -16 Q 1 -23 6 -15 Q 11 -7 6 4 Q 13 7 13 15 Z");
