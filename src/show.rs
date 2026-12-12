//! Mirui knows about a few semantic changes and one private revision for ink.
//! None of the theatrical paint or clock code has to invalidate text manually.
use crate::thread::{Pos, STEP_MS, p};
use crate::{album::Face, house::*};
use mirui::prelude::*;

#[derive(Copy, Clone)]
pub struct Choice {
    pub key: PhysicalKey,
    pub text: &'static str,
    pub destination: Scene,
}

pub const CHOICES: [Choice; 4] = [
    Choice {
        key: PhysicalKey::Digit1,
        text: "1  再选一次",
        destination: Scene::Doors,
    },
    Choice {
        key: PhysicalKey::Digit2,
        text: "2  裁缝间",
        destination: Scene::Needle,
    },
    Choice {
        key: PhysicalKey::Digit3,
        text: "3  回到门外",
        destination: Scene::Knock,
    },
    Choice {
        key: PhysicalKey::Digit4,
        text: "4  旧相片",
        destination: Scene::Album,
    },
];

pub const ALBUM: [&str; 3] = [
    "左边是我。每晚回家，我都敲三下。",
    "右边是妹妹。她总要多敲一下。那晚，雪一直没停。",
    "妈妈说，划掉右边那张脸。",
];

impl Story {
    pub fn caption(&self) -> &'static str {
        match self.scene {
            Scene::Knock => match (self.beat.count, self.knocking_back) {
                (0, _) if self.last_knock.is_some() && self.age >= 60 => "你还没敲。门里先敲了。",
                (0, _) => "按你的节奏，敲三下门。",
                (1, _) => "还差两下。",
                (2, _) => "最后一下。",
                (_, 0) => "……",
                (_, _) => "门里面，有人学你。",
            },
            Scene::Hall => {
                if self.lock.opened {
                    "门开了。带它走到门缝的光里。"
                } else if !self.lock.visited {
                    "你穿白衣。点一下左手印，走过去。"
                } else if self.actor.pos.near(PRINTS[1], 55) {
                    if self.echo().near(PRINTS[1], 55) {
                        "它也过来了。回到左边，停一下再去右边。"
                    } else {
                        "留在这里。等两秒前的你。"
                    }
                } else {
                    "现在去右手印，站住。左边交给它。"
                }
            }
            Scene::Table => {
                if self.supper.finished > 0 {
                    "「 别   让   它   进   来 」"
                } else if self.supper.hit > 0 {
                    "它把一张嘴缝回去了。看到手，马上离开红圈。"
                } else if self.supper.reach > 34 {
                    "手要落下来了，快离开红圈！"
                } else if self.supper.cut == 0 {
                    "跑到线结的另一边，用你们之间的红线割开它。"
                } else if self.supper.cut.count_ones() == 4 {
                    "还剩一张嘴。把红线从最后一个结上拉过去。"
                } else {
                    "继续拉断线结。等他们把话说完。"
                }
            }
            Scene::Eye => {
                let eye = self.eye;
                if eye.finished > 0 {
                    "照片拼好了。原来妈妈有两个女儿。"
                } else if eye.warning > 0 {
                    "它看见红影动了。下次提示「停」时就别动。"
                } else if eye.pulling() {
                    "跑出白圈！让红影替你按住相片。"
                } else if eye.torn {
                    "撕下来了。等下一张。"
                } else if eye.recording() {
                    "停。现在的脚步，两秒后会被它看见。"
                } else if eye.phase() >= MEMORY_BEGINS - 39 && eye.phase() < MEMORY_BEGINS {
                    "快停下。让红影也停下。"
                } else if eye.watching() {
                    "走。它只看两秒前的你。"
                } else if eye.pocket < eye.collected {
                    "站住。等红影走到你的脚下。"
                } else if eye.missed {
                    "刚才没撕下来。再去踩住那张相片。"
                } else {
                    "去捡白色相片。看见「停」就停下。"
                }
            }
            Scene::Album => self
                .photo
                .erased
                .map_or_else(|| ALBUM[self.album.min(2) as usize], Face::epigraph),
            Scene::Needle => {
                if self.snare.escaped && self.photo.erased == Some(Face::Mother) {
                    "「妈，别把我们锁在外面。」"
                } else if self.snare.escaped {
                    "「姐姐，等一下。接电话。」"
                } else if self.snare.caught == 2 {
                    "最后一针，把那声姐姐缝在了喉咙里。"
                } else if self.snare.hugging > 0 {
                    "别动。再抱紧一点。"
                } else if self.snare.bind > 0 && self.photo.erased == Some(Face::Mother) {
                    "她在喊你。「……妈妈？」"
                } else if self.snare.bind > 0 {
                    "她第一次开口。「……姐姐？」"
                } else if self.snare.caught == 1 {
                    "再圈一次，缝住她的嘴。或走近她，停下两秒。"
                } else if self.snare.panic > 0 {
                    "被抓住了。绕开她，让脚下的线首尾相接。"
                } else if !self.actor.moved {
                    "她不再学你了。拖着白衣绕她画一圈，交叉脚下的线。"
                } else {
                    "绕着她走，让脚下的线交叉。别让她碰到你。"
                }
            }
            Scene::Doors if self.verdict.refused > 0 => "她的嘴已经缝死了。听筒里只有风。",
            Scene::Doors if self.age < self.beat.ready() => "妈妈说，谁敲得对，就给谁开门。",
            Scene::Doors if self.verdict.opening.is_some() => "松手重听。按住，放她进来。",
            Scene::Doors if self.verdict.silence >= 300 => "「妈妈，我不敲了。让我进去吧。」",
            Scene::Doors if self.photo.erased == Some(Face::Mother) => "「妈，开门啊。外面好冷。」",
            Scene::Doors if self.snare.escaped => "长按一扇门，或接起中间的电话。",
            Scene::Doors => "点门重听。长按一扇门，放她进来。",
            Scene::End(ending) => ending.lines()[2],
        }
    }
    pub fn note(&self) -> &'static str {
        if self.slow_knocks() {
            return "点击跳过余下的回声";
        }
        match self.scene {
            Scene::Knock if self.beat.count < 3 => "轻点任意处   /   空格",
            Scene::Hall if self.lock.opened => "走向上方的门",
            Scene::Hall => "点击或拖动   /   方向键   /   WASD",
            Scene::Table if self.supper.finished > 0 => "",
            Scene::Table if self.guiding() => "提示    沿白虚线，从一头跑到另一头",
            Scene::Table => "走过头一点，让线结落在两人中间",
            Scene::Eye if self.eye.finished > 0 => "",
            Scene::Eye if self.eye.warning > 0 => "已经收好的碎片还在",
            Scene::Eye if self.eye.pulling() => "点远处，快撕下来",
            Scene::Eye if self.eye.torn => "它只盯着两秒前的你",
            Scene::Eye if self.eye.collected > self.eye.pocket => "等它睁眼，立即往远处跑",
            Scene::Eye if self.eye.recording() => "停在原地",
            Scene::Eye if self.eye.watching() => "红影别动，白衣可以走",
            Scene::Eye => "等红影踩住它，再跑出白圈",
            Scene::Album if self.album == 3 => "点击   /   去找妹妹",
            Scene::Album if self.album == 2 => "按住来回划几次   /   连按数字键 1、2 或 3",
            Scene::Album => "点击   /   翻看背面",
            Scene::Needle if self.snare.finish > 0 => "",
            Scene::Needle if self.snare.hugging > 0 => "抱住她",
            Scene::Needle => "红线只留三秒多，圈不要画得太大",
            Scene::Doors if self.age < self.beat.ready() => "先听左边，再听右边",
            Scene::Doors if self.photo.erased == Some(Face::Mother) => {
                "长按开门。或者，什么都不做。"
            }
            Scene::Doors => "左门   1        右门   2        摘机   3",
            _ => "",
        }
    }
}

#[model]
#[derive(Default)]
pub struct Game {
    pub story: Story,
    #[observe]
    pub revision: u32,
    last: Option<u32>,
    extra: u32,
    pub reduced: bool,
}

#[model]
impl Game {
    #[observe]
    pub fn scene(&self) -> Scene {
        self.story.scene
    }
    #[observe]
    pub fn caption(&self) -> Line {
        Line(self.story.caption())
    }
    #[observe]
    pub fn note(&self) -> Line {
        Line(self.story.note())
    }
    #[observe]
    pub fn paused(&self) -> bool {
        self.story.paused
    }
    #[observe]
    pub fn muted(&self) -> bool {
        self.story.muted
    }
    #[observe]
    pub fn scratched(&self) -> bool {
        self.story.scene == Scene::Album && self.story.photo.erased == Some(Face::Sister)
    }
    #[observe]
    pub fn lock_open(&self) -> bool {
        self.story.scene == Scene::Hall && self.story.lock.opened
    }
    #[observe]
    pub fn visible_words(&self) -> u8 {
        self.story.supper.cut
    }
    #[observe]
    pub fn reply(&self) -> u8 {
        self.story.knocking_back
    }
    #[observe]
    pub fn knocks(&self) -> u8 {
        self.story.beat.count
    }
    #[observe]
    pub fn end_lines(&self) -> u8 {
        if !matches!(self.story.scene, Scene::End(_)) {
            return 0;
        }
        [14, 65, 126, 200]
            .into_iter()
            .filter(|a| self.story.age >= *a)
            .count() as u8
    }

    pub fn clock(&mut self, now: u32) {
        let Some(last) = self.last.replace(now) else {
            return;
        };
        let dt = now.wrapping_sub(last);
        if self.story.paused || dt > 800 {
            return;
        }
        self.extra += dt;
        if self.extra >= u32::from(STEP_MS) {
            while self.extra >= u32::from(STEP_MS) {
                self.extra -= u32::from(STEP_MS);
                self.story.advance();
            }
            self.refresh();
        }
    }
    fn refresh(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
    pub fn press(&mut self, at: Pos) {
        self.story.press(at);
        self.refresh();
    }
    pub fn drag(&mut self, at: Pos) {
        if self.story.scene == Scene::Album {
            self.story.scratch(at, false);
        } else if let Some(side) = self.story.verdict.opening
            && self.story.scene == Scene::Doors
        {
            if match side {
                0 => at.x > 524,
                1 => at.x < 756,
                _ => !at.near(PHONE, 125),
            } {
                self.story.cancel();
            }
        } else {
            self.story.drag(at);
        }
        self.refresh();
    }
    pub fn release(&mut self) {
        self.story.release();
        self.refresh();
    }
    pub fn cancel(&mut self) {
        self.story.cancel();
        self.refresh();
    }
    pub fn pause(&mut self) {
        self.story.pause();
        self.last = None;
        self.refresh();
    }
    pub fn silent(&mut self) {
        self.story.mute();
        self.refresh();
    }
    pub fn reset(&mut self) {
        self.story.restart();
        self.refresh();
    }
    pub fn title(&mut self) {
        self.story.title();
        self.refresh();
    }
    pub fn revisit(&mut self, dest: Scene) {
        self.story.revisit(dest);
        self.refresh();
    }
    pub fn inactive(&mut self) {
        if self.story.scene.movable()
            || self.story.scene == Scene::Doors
            || self.story.scene == Scene::Knock && self.story.beat.count > 0
        {
            self.story.cancel();
            if !self.story.paused {
                self.pause();
            }
        }
        self.last = None;
    }
    pub fn key(&mut self, key: PhysicalKey, pressed: bool) {
        use PhysicalKey::*;
        match key {
            ArrowLeft | KeyA => self.story.direction(1, pressed),
            ArrowRight | KeyD => self.story.direction(2, pressed),
            ArrowUp | KeyW => self.story.direction(4, pressed),
            ArrowDown | KeyS => self.story.direction(8, pressed),
            Escape | KeyP if pressed => self.pause(),
            KeyR if pressed => self.reset(),
            KeyM if pressed => self.silent(),
            Space | Enter
                if pressed
                    && (self.story.slow_knocks()
                        || self.story.paused
                        || matches!(self.story.scene, Scene::Knock | Scene::Album)) =>
            {
                if self.story.scene == Scene::Album && self.story.album == 2 {
                    self.press(Face::Sister.center());
                } else {
                    self.press(p(
                        [184, 285, 386][self.story.beat.count.min(2) as usize],
                        468,
                    ));
                }
            }
            Digit1 | Digit2 | Digit3
                if self.story.scene == Scene::Album
                    && self.story.album == 2
                    && pressed
                    && !self.story.paused =>
            {
                let f = match key {
                    Digit1 => Face::SelfPortrait,
                    Digit2 => Face::Mother,
                    _ => Face::Sister,
                };
                self.story.scratch(f.center(), true);
            }
            Digit1 | Digit2 | Digit3 if self.story.scene == Scene::Doors && !self.story.paused => {
                if !pressed {
                    self.release();
                } else {
                    self.press(match key {
                        Digit1 => HINGES[0],
                        Digit2 => HINGES[1],
                        _ => PHONE,
                    });
                }
            }
            _ if pressed && matches!(self.story.scene, Scene::End(_)) => {
                if let Some(choice) = CHOICES.iter().find(|choice| choice.key == key) {
                    self.revisit(choice.destination);
                }
            }
            _ => {}
        }
        self.refresh();
    }
    #[effects]
    fn play(&mut self) -> [Option<Sound>; QUEUE] {
        core::mem::take(&mut self.story.sounds)
    }
}

#[system(order = Animation)]
pub fn clockwork(game: model!(Game), time: res!(MonoClock)) {
    game.clock(time.now_ms());
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Line(pub &'static str);
