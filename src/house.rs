//! Deterministic game rules. No host clocks, renderers or input device types live here.
use crate::album::{Album, Face};
use crate::thread::{self, LAG, Pos, Trail, p, ratio};
use mirui::prelude::Fixed;
use std::collections::VecDeque;

pub const WIDTH: i32 = 1280;
pub const HEIGHT: i32 = 720;
pub const PRINTS: [Pos; 2] = [p(388, 417), p(892, 417)];
pub const DOOR: Pos = p(654, 214);
pub const KNOTS: [Pos; 5] = [
    p(205, 349),
    p(416, 479),
    p(656, 312),
    p(932, 481),
    p(1100, 345),
];
pub const MOUTHS: [Pos; 5] = [p(232, 87), p(452, 79), p(663, 72), p(892, 89), p(1133, 92)];
pub const PIECES: [Pos; 3] = [p(290, 320), p(987, 486), p(573, 353)];
pub const HINGES: [Pos; 2] = [p(350, 328), p(930, 328)];
pub const PHONE: Pos = p(640, 375);
pub const EYE_PERIOD: u32 = 330;
pub const MEMORY_BEGINS: u32 = 145;
pub const MEMORY_ENDS: u32 = 225;
pub const TIMING_WINDOW: u32 = MEMORY_ENDS - MEMORY_BEGINS;
pub const GAZE_BEGINS: u32 = MEMORY_BEGINS + LAG as u32;
pub const GAZE_ENDS: u32 = GAZE_BEGINS + TIMING_WINDOW;
pub const FADE: u16 = 21;
pub const HOLD: u16 = 46;
pub const SILENCE: u16 = 420;
pub const TEAR: i32 = 156;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ending {
    Copy,
    Sister,
    Receiver,
    Mother,
}
impl Ending {
    pub fn flag(self) -> u8 {
        1 << self as u8
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Copy => "替身",
            Self::Sister => "空位",
            Self::Receiver => "分机",
            Self::Mother => "风声",
        }
    }
    pub fn lines(self) -> [&'static str; 3] {
        match self {
            Self::Copy => [
                "妈妈抱住了敲三下的人。",
                "我在她身后，试着喊了一声妈。",
                "这一次，它比我早了两秒。",
            ],
            Self::Sister => [
                "妹妹说，她在外面等了二十年。",
                "她把我的拖鞋，整整齐齐地摆在门外。",
                "「姐姐，该换你了。」",
            ],
            Self::Mother => [
                "我一直没开门。雪地里的哭声慢慢停了。",
                "镜子里，那张被划掉的脸开始跟着我动。",
                "原来做妈妈这么简单。",
            ],
            Self::Receiver => [
                "我说，妈，我们俩都在门外。",
                "电话那头，妈妈突然压低了声音。",
                "「那现在抱着我的，是谁？」",
            ],
        }
    }
}

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub enum Scene {
    #[default]
    Knock,
    Hall,
    Table,
    Eye,
    Album,
    Needle,
    Doors,
    End(Ending),
}
impl Scene {
    pub fn movable(self) -> bool {
        matches!(self, Self::Hall | Self::Table | Self::Eye | Self::Needle)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Knock | Self::End(_) => "",
            Self::Hall => "壹    玄关",
            Self::Table => "贰    家宴",
            Self::Eye => "叁    床底",
            Self::Album => "相片背面",
            Self::Needle => "肆    裁缝间",
            Self::Doors => "伍    认门",
        }
    }
    pub fn origin(self) -> Pos {
        match self {
            Self::Hall => p(640, 555),
            Self::Table => p(155, 541),
            Self::Eye => p(735, 505),
            Self::Needle => p(389, 479),
            _ => p(640, 420),
        }
    }
    pub fn bounds(self) -> (Pos, Pos) {
        match self {
            Self::Hall => (p(143, 204), p(1120, 592)),
            Self::Table => (p(83, 246), p(1197, 598)),
            Self::Eye => (p(94, 236), p(1186, 593)),
            Self::Needle => (p(120, 203), p(1160, 603)),
            _ => (p(0, 0), p(WIDTH, HEIGHT)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Knock,
    Answer,
    Open,
    Imprint,
    Snap(u8),
    Swipe,
    Scratch,
    Catch,
    Chime(u8),
    Hush,
    Watch,
    Stitch,
    Embrace,
    Bell,
    Breath,
    Room,
    Step,
    Switch,
    End,
    Mute(bool),
}
pub const QUEUE: usize = 12;

#[derive(Default, Clone, Copy)]
pub struct Rhythm {
    pub dots: [Pos; 3],
    pub beats: [u32; 3],
    pub count: u8,
    first: u32,
}
impl Rhythm {
    fn tap(&mut self, now: u32, at: Pos) {
        if self.count >= 3 {
            return;
        }
        let i = usize::from(self.count);
        if i == 0 {
            self.first = now;
        }
        self.dots[i] = at;
        self.beats[i] = now - self.first;
        self.count += 1;
    }
    /// The owner of the extra knock switches with the visitor's own timing.
    pub fn sister(&self) -> usize {
        ((self.beats[1] * 3 + self.beats[2]) % 2) as usize
    }
    pub fn taps(&self, side: usize) -> usize {
        if side == self.sister() { 4 } else { 3 }
    }
    pub fn time(&self, beat: usize) -> u32 {
        if beat == 3 {
            self.beats[2] + 31
        } else {
            self.beats[beat]
        }
    }
    pub fn reply(&self) -> u32 {
        self.first + self.beats[2] + 42
    }
    pub fn audition(&self, side: usize) -> u32 {
        if side == 0 {
            50
        } else {
            50 + self.time(self.taps(0) - 1) + 60
        }
    }
    pub fn ready(&self) -> u32 {
        self.audition(1) + self.time(self.taps(1) - 1) + 21
    }
}

#[derive(Clone, Copy)]
pub struct Walker {
    pub pos: Pos,
    pub before: Pos,
    pub goal: Pos,
    pub facing: i32,
    pub pace: i32,
    pub keys: u8,
    pub moved: bool,
    pub trail: Trail,
}
impl Walker {
    fn at(pos: Pos) -> Self {
        Self {
            pos,
            before: pos,
            goal: pos,
            facing: 1,
            pace: 0,
            keys: 0,
            moved: false,
            trail: Trail::new(pos),
        }
    }
    fn update(&mut self, scene: Scene, stop: bool, route: &mut VecDeque<Pos>) {
        let (low, high) = scene.bounds();
        let speed = match scene {
            Scene::Needle => 13,
            Scene::Eye => 10,
            _ => 11,
        };
        self.before = self.pos;
        if !stop {
            if self.keys != 0 {
                let axis =
                    |a: u8, b: u8| i32::from(self.keys & b != 0) - i32::from(self.keys & a != 0);
                self.goal = self.pos + p(axis(1, 2) * 100, axis(4, 8) * 100);
            }
            let mut budget = Fixed::from_int(speed);
            while budget > Fixed::ZERO {
                let end = self.goal.clamp(low, high);
                let distance = (end - self.pos).len();
                self.pos = self.pos.towards(end, budget).clamp(low, high);
                if distance > budget {
                    break;
                }
                let Some(next) = route.pop_front() else {
                    break;
                };
                self.goal = next;
                budget -= distance;
            }
        }
        let velocity = self.pos - self.before;
        if velocity.x.abs() > 1 {
            self.facing = if velocity.x < 0 { -1 } else { 1 };
        }
        if self.pos != self.before {
            self.moved = true;
            self.pace = (self.pace + velocity.len().to_int() * 2) % 360;
        }
        self.trail.put(self.pos);
    }
}

#[derive(Default, Clone, Copy)]
pub struct Lock {
    pub pressed: [bool; 2],
    pub visited: bool,
    pub contact: u16,
    pub opened: bool,
}

#[derive(Default, Clone, Copy)]
pub struct Supper {
    pub cut: u8,
    pub last_cut: u32,
    pub hand: Pos,
    pub reach: u16,
    pub side: i32,
    pub strike_in: u16,
    pub hit: u16,
    pub finished: u32,
}
#[derive(Default, Clone, Copy)]
pub struct Gaze {
    pub clock: u32,
    pub collected: u8,
    pub pocket: u8,
    pub sight: Pos,
    pub failed: bool,
    pub warning: u16,
    pub finished: u32,
    pub failures: u8,
    pub anchor: Pos,
    pub torn: bool,
    pub missed: bool,
}
impl Gaze {
    pub fn phase(self) -> u32 {
        self.clock % EYE_PERIOD
    }
    pub fn pulling(self) -> bool {
        (MEMORY_ENDS..GAZE_ENDS).contains(&self.phase())
            && self.collected > self.pocket
            && !self.torn
            && !self.failed
    }
    pub fn recording(self) -> bool {
        (MEMORY_BEGINS..MEMORY_ENDS).contains(&self.phase())
    }
    pub fn watching(self) -> bool {
        (GAZE_BEGINS..GAZE_ENDS).contains(&self.phase())
    }
}
#[derive(Clone, Copy, Default)]
pub struct Snare {
    pub spirit: Pos,
    pub caught: u8,
    pub knot: Pos,
    pub bind: u16,
    pub hugging: u16,
    pub panic: u16,
    pub escaped: bool,
    pub finish: u32,
    pub misses: u8,
}
#[derive(Clone, Copy, Default)]
pub struct Verdict {
    pub opening: Option<usize>,
    pub held: u16,
    pub replay: Option<(usize, u32)>,
    pub sounded: [u8; 2],
    pub pulse: [u32; 2],
    pub refused: u16,
    pub silence: u16,
}
#[derive(Clone, Copy, Default)]
pub struct Burst {
    pub at: Pos,
    pub age: u16,
    pub white: bool,
    pub live: bool,
}
pub struct Story {
    pub scene: Scene,
    pub age: u32,
    pub beat: Rhythm,
    pub actor: Walker,
    pub route: VecDeque<Pos>,
    pub lock: Lock,
    pub supper: Supper,
    pub eye: Gaze,
    pub snare: Snare,
    pub verdict: Verdict,
    pub bursts: [Burst; 6],
    pub pulse: u16,
    pub stun: u16,
    pub elapsed: u32,
    pub transition: Option<(Scene, u16)>,
    pub intro: u16,
    pub paused: bool,
    pub muted: bool,
    pub last_hit: Pos,
    pub endings: u8,
    pub album: u8,
    pub photo: Album,
    pub read: u32,
    pub last_knock: Option<Rhythm>,
    pub knocking_back: u8,
    pub(crate) sounds: [Option<Sound>; QUEUE],
}
impl Default for Story {
    fn default() -> Self {
        Self {
            scene: Scene::Knock,
            age: 0,
            beat: Rhythm::default(),
            route: VecDeque::new(),
            actor: Walker::at(Scene::Knock.origin()),
            lock: Lock::default(),
            supper: Supper::default(),
            eye: Gaze::default(),
            snare: Snare::default(),
            verdict: Verdict::default(),
            bursts: [Burst::default(); 6],
            pulse: 0,
            stun: 0,
            elapsed: 0,
            transition: None,
            intro: 0,
            paused: false,
            muted: false,
            last_hit: p(236, 512),
            endings: 0,
            album: 0,
            photo: Album::default(),
            read: 0,
            last_knock: None,
            knocking_back: 0,
            sounds: [None; QUEUE],
        }
    }
}

impl Story {
    fn sound(&mut self, s: Sound) {
        if matches!(s, Sound::Mute(_)) {
            self.sounds.fill(None);
        } else if self.muted || self.paused {
            return;
        }
        if let Some(slot) = self.sounds.iter_mut().find(|x| x.is_none()) {
            *slot = Some(s);
        }
    }
    fn ripple(&mut self, at: Pos, white: bool) {
        self.bursts.rotate_right(1);
        self.bursts[0] = Burst {
            at,
            white,
            age: 0,
            live: true,
        };
    }
    fn knock(&mut self, at: Pos, inside: bool) {
        self.pulse = 12;
        self.last_hit = at;
        self.ripple(at, !inside);
        self.sound(if inside { Sound::Answer } else { Sound::Knock });
    }
    pub fn echo(&self) -> Pos {
        self.actor.trail.past(LAG)
    }
    pub fn start(&mut self, scene: Scene) {
        if self.paused {
            self.sound(Sound::Mute(self.muted));
        }
        self.scene = scene;
        self.age = 0;
        self.actor = Walker::at(scene.origin());
        self.route.clear();
        self.elapsed = 0;
        self.transition = None;
        self.intro = FADE;
        self.stun = 0;
        self.pulse = 0;
        self.paused = false;
        self.bursts = [Burst::default(); 6];
        match scene {
            Scene::Knock => {
                if self.beat.count == 3 {
                    self.last_knock = Some(self.beat);
                }
                self.beat = Rhythm::default();
                self.knocking_back = 0;
            }
            Scene::Hall => self.lock = Lock::default(),
            Scene::Table => {
                self.supper = Supper {
                    strike_in: 146,
                    ..Supper::default()
                }
            }
            Scene::Eye => self.eye = Gaze::default(),
            Scene::Album => {
                self.album = 0;
                self.photo = Album::default();
                self.read = 0;
                self.sound(Sound::Scratch);
            }
            Scene::Needle => {
                self.snare = Snare {
                    spirit: p(701, 361),
                    ..Snare::default()
                }
            }
            Scene::Doors => {
                self.verdict = Verdict::default();
                self.sound(Sound::Bell);
            }
            Scene::End(end) => {
                self.endings |= end.flag();
                self.sound(Sound::End);
            }
        }
    }
    fn leave(&mut self, to: Scene) {
        if self.transition.is_none() {
            self.transition = Some((to, FADE));
            self.actor.keys = 0;
            self.sound(Sound::Open);
        }
    }
    pub fn restart(&mut self) {
        if self.transition.is_some() {
            return;
        }
        let dest = match self.scene {
            Scene::End(_) => Scene::Knock,
            other => other,
        };
        self.start(dest);
    }
    /// The retained controls and keyboard share the same destinations.
    pub fn revisit(&mut self, scene: Scene) {
        if !self.paused
            && self.age >= 200
            && matches!(self.scene, Scene::End(_))
            && matches!(
                scene,
                Scene::Knock | Scene::Doors | Scene::Needle | Scene::Album
            )
        {
            self.leave(scene);
        }
    }
    pub fn title(&mut self) {
        self.start(Scene::Knock);
    }
    pub fn mute(&mut self) {
        self.muted = !self.muted;
        self.sound(Sound::Mute(self.muted || self.paused));
        if !self.muted && !self.paused {
            self.sound(Sound::Switch);
        }
    }
    pub fn pause(&mut self) {
        if self.transition.is_some() {
            return;
        }
        self.paused = !self.paused;
        self.route.clear();
        self.actor.keys = 0;
        self.actor.goal = self.actor.pos;
        self.verdict.opening = None;
        self.verdict.held = 0;
        self.sound(Sound::Mute(self.muted || self.paused));
    }
    pub fn direction(&mut self, mask: u8, held: bool) {
        if self.paused || !self.scene.movable() {
            return;
        }
        if held {
            self.route.clear();
            self.actor.keys |= mask;
        } else {
            self.actor.keys &= !mask;
            if self.actor.keys == 0 {
                self.actor.goal = self.actor.pos;
            }
        }
    }
    pub fn go(&mut self, at: Pos) {
        if self.paused || self.transition.is_some() || !self.scene.movable() || self.stun > 0 {
            return;
        }
        self.actor.keys = 0;
        self.route.clear();
        let (lo, hi) = self.scene.bounds();
        self.actor.goal = at.clamp(lo, hi);
    }
    /// Follow the whole gesture even if the pointer outruns the walking speed.
    /// Tapping starts a new route. Only the sewing room stores pending segments.
    pub fn drag(&mut self, at: Pos) {
        if self.scene != Scene::Needle {
            self.go(at);
            return;
        }
        if self.transition.is_some() || self.paused || self.stun > 0 || self.snare.finish != 0 {
            return;
        }
        let (lo, hi) = self.scene.bounds();
        let at = at.clamp(lo, hi);
        if self
            .route
            .back()
            .copied()
            .unwrap_or(self.actor.goal)
            .near(at, 5)
        {
            return;
        }
        self.actor.keys = 0;
        if self.route.len() >= 256 {
            self.route.pop_back();
        }
        self.route.push_back(at);
    }
    pub fn guiding(&self) -> bool {
        self.scene == Scene::Table
            && self.supper.finished == 0
            && self.age.saturating_sub(self.supper.last_cut) > 385
    }
    pub fn slow_knocks(&self) -> bool {
        self.beat.beats[2] > 150
            && match self.scene {
                Scene::Knock => self.beat.count == 3 && self.age >= self.beat.reply() + 75,
                Scene::Doors => self.age < self.beat.ready() && self.age >= 150,
                _ => false,
            }
    }
    pub fn scratch(&mut self, at: Pos, down: bool) {
        if self.paused || self.transition.is_some() || self.scene != Scene::Album || self.album != 2
        {
            return;
        }
        if self.photo.carve(at, down, self.age) {
            self.sound(Sound::Scratch);
            if let Some(target) = self.photo.erased {
                self.album = 3;
                self.read = self.age;
                self.ripple(target.center(), false);
                self.sound(Sound::Breath);
            }
        }
    }
    pub fn press(&mut self, at: Pos) {
        if self.transition.is_some() {
            return;
        }
        if self.paused {
            self.pause();
            return;
        }
        if self.slow_knocks() {
            if self.scene == Scene::Knock {
                self.leave(Scene::Hall);
            } else {
                self.verdict.sounded = [self.beat.taps(0) as u8, self.beat.taps(1) as u8];
                self.age = self.beat.ready();
                self.sound(Sound::Knock);
            }
            return;
        }
        match self.scene {
            Scene::Knock => {
                if self.beat.count < 3 {
                    self.beat.tap(self.age, at);
                    self.knock(at, false);
                    if self.beat.count == 1 {
                        self.sound(Sound::Room);
                    }
                }
            }
            Scene::Album if self.album == 2 => self.scratch(at, true),
            Scene::Album
                if self.age.saturating_sub(self.read) > if self.album == 3 { 42 } else { 14 } =>
            {
                self.read = self.age;
                if self.album < 2 {
                    self.album += 1;
                    self.sound(Sound::Scratch);
                } else {
                    self.leave(Scene::Needle);
                }
            }
            Scene::Doors if self.age >= self.beat.ready() => {
                self.verdict.opening = if at.x < 524 {
                    Some(0)
                } else if at.x > 756 {
                    Some(1)
                } else if at.near(PHONE, 121) {
                    Some(2)
                } else {
                    None
                };
                self.verdict.held = 0;
                if self.verdict.opening.is_some() {
                    self.verdict.silence = 0;
                    self.sound(Sound::Switch);
                }
            }
            scene if scene.movable() => {
                self.go(at);
                self.ripple(self.actor.goal, true);
            }
            _ => {}
        }
    }
    pub fn release(&mut self) {
        self.photo.tip = None;
        if self.scene == Scene::Doors
            && self.transition.is_none()
            && let Some(side) = self.verdict.opening.take()
        {
            self.verdict.held = 0;
            if side < 2 {
                self.verdict.sounded[side] = 0;
                self.verdict.replay = Some((side, self.age + 5));
            } else if self.snare.escaped {
                self.leave(Scene::End(Ending::Receiver));
            } else {
                self.verdict.refused = 118;
                self.sound(Sound::Hush);
            }
        }
    }
    pub fn cancel(&mut self) {
        self.route.clear();
        self.photo.tip = None;
        self.verdict.opening = None;
        self.verdict.held = 0;
        self.actor.keys = 0;
        self.actor.goal = self.actor.pos;
    }
    pub fn advance(&mut self) {
        if self.paused {
            return;
        }
        if let Some((to, left)) = self.transition {
            if left <= 1 {
                self.start(to);
            } else {
                self.transition = Some((to, left - 1));
            }
            return;
        }
        self.age = self.age.wrapping_add(1);
        self.intro = self.intro.saturating_sub(1);
        self.pulse = self.pulse.saturating_sub(1);
        self.stun = self.stun.saturating_sub(1);
        for b in &mut self.bursts {
            if b.live {
                b.age += 1;
                b.live = b.age < 44;
            }
        }
        if self.scene.movable() {
            let stuck = self.stun > 0 || (self.scene == Scene::Needle && self.snare.finish > 0);
            self.actor.update(self.scene, stuck, &mut self.route);
            if self.actor.moved {
                self.elapsed += 1;
            }
            if self.actor.pos != self.actor.before && self.age.is_multiple_of(16) {
                self.sound(Sound::Step);
            }
        }
        if self.age % 168 == 23 && (self.scene != Scene::Knock || self.beat.count > 0) {
            self.sound(Sound::Room);
        }
        match self.scene {
            Scene::Knock => self.doorstep(),
            Scene::Hall => self.hall(),
            Scene::Table => self.table(),
            Scene::Eye => self.bed(),
            Scene::Needle => self.sew(),
            Scene::Doors => self.choose(),
            Scene::End(_) if self.age == 140 => self.sound(Sound::Breath),
            _ => {}
        }
    }

    fn doorstep(&mut self) {
        if self.beat.count < 3 {
            // On a second visit the closed door remembers the former visitor.
            if self.beat.count == 0
                && let Some(old) = self.last_knock
            {
                for i in 0..3 {
                    if self.age == 60 + old.beats[i] {
                        self.knock(old.dots[i], true);
                    }
                }
            }
            return;
        }
        let then = self.beat.reply();
        while self.knocking_back < 3
            && self.age >= then + self.beat.beats[usize::from(self.knocking_back)]
        {
            let at = self.beat.dots[usize::from(self.knocking_back)];
            self.knock(at, true);
            self.knocking_back += 1;
        }
        if self.knocking_back == 3 && self.age >= then + self.beat.beats[2] + 59 {
            self.leave(Scene::Hall);
        }
    }

    fn hall(&mut self) {
        if self.lock.opened {
            if self.actor.pos.near(DOOR, 58) {
                self.leave(Scene::Table);
            }
            return;
        }
        let previous = self.lock.pressed;
        let echo = self.echo();
        self.lock.pressed = [
            self.actor.pos.near(PRINTS[0], 55) || echo.near(PRINTS[0], 55),
            self.actor.pos.near(PRINTS[1], 55) || echo.near(PRINTS[1], 55),
        ];
        self.lock.visited |= self.lock.pressed[0];
        for (i, at) in PRINTS.iter().enumerate() {
            if self.lock.pressed[i] && !previous[i] {
                self.sound(Sound::Imprint);
                self.ripple(*at, true);
            }
        }
        if self.lock.pressed == [true, true] {
            self.lock.contact += 1;
            if self.lock.contact >= 7 {
                self.lock.opened = true;
                self.sound(Sound::Chime(2));
                self.ripple(DOOR, true);
                self.pulse = 18;
            }
        } else {
            self.lock.contact = 0;
        }
    }

    fn table(&mut self) {
        let pos = self.actor.pos;
        let echo = self.echo();
        if self.supper.finished > 0 {
            if self.age - self.supper.finished > 139 {
                self.leave(Scene::Eye);
            }
            return;
        }
        self.supper.hit = self.supper.hit.saturating_sub(1);
        for (i, at) in KNOTS.iter().enumerate() {
            let bit = 1u8 << i;
            if self.supper.cut & bit == 0 && thread::cuts(pos, echo, *at) {
                self.supper.cut |= bit;
                self.supper.last_cut = self.age;
                self.sound(Sound::Snap(i as u8));
                self.ripple(*at, false);
                if self.supper.cut == 31 {
                    self.supper.finished = self.age;
                    self.pulse = 16;
                    self.supper.reach = 0;
                    self.sound(Sound::Breath);
                    return;
                }
            }
        }
        if !self.actor.moved && self.elapsed == 0 {
            return;
        }
        self.supper.strike_in = self.supper.strike_in.saturating_sub(1);
        if self.supper.strike_in == 0 {
            self.supper.strike_in = 141 - (self.supper.cut.count_ones() * 9) as u16;
            self.supper.hand = pos;
            self.supper.reach = 82;
            self.supper.side = if pos.x < 640 { -1 } else { 1 };
            self.sound(Sound::Swipe);
        }
        self.supper.reach = self.supper.reach.saturating_sub(1);
        if self.supper.reach == 34 {
            self.ripple(self.supper.hand, false);
            if pos.near(self.supper.hand, 74) {
                self.supper.hit = 83;
                self.stun = 18;
                self.pulse = 22;
                self.sound(Sound::Catch);
                // Re-stitch the closest mouth. Moving away before the fingers close avoids it.
                let mut best = None;
                for (i, k) in KNOTS.iter().enumerate() {
                    let d = (*k - pos).len();
                    if self.supper.cut & (1 << i) != 0 && best.is_none_or(|(_, b)| d < b) {
                        best = Some((i, d));
                    }
                }
                if let Some((i, _)) = best {
                    self.supper.cut &= !(1 << i);
                }
                self.actor = Walker::at(self.supper.hand);
            } else {
                self.sound(Sound::Scratch);
            }
        }
    }

    fn bed(&mut self) {
        let eye = self.eye;
        if eye.finished > 0 {
            if self.age - eye.finished > 65 {
                self.leave(Scene::Album);
            }
            return;
        }
        if !self.actor.moved && self.eye.clock == 0 {
            return;
        }
        self.eye.clock += 1;
        self.eye.warning = eye.warning.saturating_sub(1);
        let phase = self.eye.phase();
        if phase == 0 {
            self.eye.failed = false;
            self.eye.torn = false;
        }
        if phase == MEMORY_BEGINS - 39 {
            self.sound(Sound::Hush);
        }
        if phase == MEMORY_ENDS && self.eye.pulling() {
            self.sound(Sound::Snap(0));
        }
        if phase == GAZE_BEGINS {
            // This is the only instant she takes a reading. She sees the past.
            self.eye.sight = self.echo();
            self.sound(Sound::Watch);
        }
        let echo = self.echo();
        if self.eye.watching()
            && !self.eye.failed
            && !echo.near(self.eye.sight, 50 + 12 * i32::from(eye.failures.min(5)))
        {
            self.eye.failed = true;
            self.eye.failures = eye.failures.saturating_add(1);
            self.eye.warning = 95;
            self.stun = 22;
            self.pulse = 19;
            self.eye.collected = eye.pocket;
            self.eye.torn = false;
            self.ripple(echo, false);
            self.actor = Walker::at(self.eye.sight);
            self.sound(Sound::Catch);
        }
        if eye.collected == eye.pocket
            && eye.pocket < 3
            && !self.eye.failed
            && phase < MEMORY_BEGINS
            && self.actor.pos.near(PIECES[usize::from(eye.collected)], 48)
        {
            self.eye.collected += 1;
            self.eye.anchor = PIECES[usize::from(eye.collected)];
            self.eye.missed = false;
            self.ripple(self.actor.pos, true);
            self.sound(Sound::Chime(eye.collected));
        }
        if self.eye.pulling()
            && self.eye.watching()
            && echo.near(self.eye.anchor, 84)
            && !self.actor.pos.near(self.eye.anchor, TEAR)
        {
            self.eye.torn = true;
            self.ripple(self.actor.pos, true);
            self.ripple(self.eye.anchor, false);
            self.sound(Sound::Snap(eye.pocket + 1));
        }
        if phase == GAZE_ENDS && !self.eye.failed {
            if self.eye.torn {
                self.eye.pocket = self.eye.collected;
            } else if self.eye.pocket < self.eye.collected {
                self.eye.missed = true;
                self.eye.collected = self.eye.pocket;
                self.sound(Sound::Hush);
            }
            if self.eye.pocket != eye.pocket {
                self.sound(Sound::Scratch);
                self.ripple(self.actor.pos, true);
            }
            if self.eye.pocket == 3 {
                self.eye.finished = self.age;
                self.sound(Sound::Breath);
            }
        }
    }

    fn sew(&mut self) {
        let needle = self.snare;
        if needle.finish > 0 {
            if self.age - needle.finish > 105 {
                self.leave(Scene::Doors);
            }
            return;
        }
        if !self.actor.moved && self.snare.misses == 0 {
            return;
        }
        self.snare.panic = needle.panic.saturating_sub(1);
        if needle.bind > 0 {
            self.snare.bind -= 1;
            if self.snare.bind == 0 {
                self.actor.trail = Trail::new(self.actor.pos);
            }
            return;
        }
        let pos = self.actor.pos;
        let speed = if needle.caught > 0 {
            ratio(7, 3)
        } else {
            ratio(21 - i32::from(needle.misses.min(5)) * 2, 10)
        };
        if needle.panic == 0 {
            let aim = needle.spirit.towards(pos, speed);
            // Keep the pursuit on the cloth, so a loop can still be drawn at the edges.
            self.snare.spirit = aim.clamp(p(202, 274), p(1078, 531));
        }
        let spirit = self.snare.spirit;
        if self.actor.trail.encloses(spirit).is_some() && self.snare.panic == 0 {
            self.snare.caught += 1;
            self.route.clear();
            self.actor.goal = pos;
            self.snare.knot = spirit;
            self.snare.bind = 65;
            self.snare.hugging = 0;
            self.sound(Sound::Stitch);
            self.ripple(spirit, false);
            self.pulse = 14;
            if self.snare.caught == 2 {
                self.snare.finish = self.age;
            }
            return;
        }
        if needle.caught == 0 {
            if needle.panic == 0 && pos.near(spirit, 39) {
                self.snare.misses = needle.misses.saturating_add(1);
                self.stun = 17;
                self.pulse = 18;
                self.snare.panic = 54;
                self.ripple(pos, false);
                self.sound(Sound::Catch);
                self.route.clear();
                self.actor = Walker::at(if pos.x < 640 {
                    p(1003, 441)
                } else {
                    p(280, 441)
                });
            }
        } else if pos.near(spirit, 62) && pos == self.actor.before {
            self.snare.hugging = needle.hugging + 1;
            if self.snare.hugging == 1 {
                self.sound(Sound::Breath);
            }
            if self.snare.hugging >= 100 {
                self.snare.escaped = true;
                self.snare.finish = self.age;
                self.ripple(pos, true);
                self.sound(Sound::Embrace);
            }
        } else {
            self.snare.hugging = 0;
        }
    }

    fn at_the_door(&mut self, side: usize, when: u32) {
        if self.age < when {
            return;
        }
        while usize::from(self.verdict.sounded[side]) < self.beat.taps(side)
            && self.age - when >= self.beat.time(self.verdict.sounded[side] as usize)
        {
            self.verdict.sounded[side] += 1;
            self.verdict.pulse[side] = self.age;
            self.knock(HINGES[side], true);
        }
    }
    fn choose(&mut self) {
        self.verdict.refused = self.verdict.refused.saturating_sub(1);
        if self.age <= self.beat.ready() {
            for i in 0..2 {
                self.at_the_door(i, self.beat.audition(i));
            }
        } else if let Some((side, when)) = self.verdict.replay {
            self.at_the_door(side, when);
            if usize::from(self.verdict.sounded[side]) == self.beat.taps(side) {
                self.verdict.replay = None;
            }
        }
        if let Some(side) = self.verdict.opening {
            self.verdict.held += 1;
            if self.verdict.held == HOLD {
                self.verdict.opening = None;
                if side == 2 {
                    if self.snare.escaped {
                        self.leave(Scene::End(Ending::Receiver));
                    } else {
                        self.verdict.refused = 118;
                        self.sound(Sound::Hush);
                    }
                } else if side == self.beat.sister() {
                    self.leave(Scene::End(Ending::Sister));
                } else {
                    self.leave(Scene::End(Ending::Copy));
                }
            }
        }
        if self.photo.erased == Some(Face::Mother)
            && self.age >= self.beat.ready()
            && self.verdict.opening.is_none()
            && self.verdict.replay.is_none()
            && self.transition.is_none()
        {
            self.verdict.silence = self.verdict.silence.saturating_add(1);
            if matches!(self.verdict.silence, 120 | 225 | 292 | 348) {
                self.knock(HINGES[usize::from(self.verdict.silence % 2)], true);
            }
            if self.verdict.silence >= SILENCE {
                self.leave(Scene::End(Ending::Mother));
            }
        }
        if self.snare.escaped
            && self.age >= self.beat.ready()
            && (self.age - self.beat.ready()) % 200 == 35
        {
            self.sound(Sound::Bell);
            self.ripple(PHONE, true);
        }
    }
}
