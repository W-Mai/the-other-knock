//! These runs only exercise actions available to the player. No scene skips.
use the_other_knock::{
    house::*,
    thread::{Pos, p},
};

fn wait(g: &mut Story, n: u32) {
    for _ in 0..n {
        g.advance();
    }
}
fn click(g: &mut Story, at: Pos) {
    g.press(at);
    g.release();
}
fn enter(g: &mut Story, scene: Scene, max: u32) {
    for _ in 0..max {
        if g.scene == scene && g.intro == 0 {
            return;
        }
        g.advance();
    }
    panic!(
        "stuck in {:?} while trying to reach {scene:?}, at {}, {}, mask {:05b}",
        g.scene,
        g.actor.pos.x.to_int(),
        g.actor.pos.y.to_int(),
        g.supper.cut
    );
}
fn door() -> Story {
    let mut g = Story::default();
    for (at, after) in [(p(130, 271), 13), (p(800, 400), 21), (p(236, 522), 42)] {
        click(&mut g, at);
        wait(&mut g, after);
    }
    assert_eq!(g.beat.beats, [0, 13, 34]);
    assert_eq!(g.knocking_back, 1);
    assert_eq!(g.last_hit, p(130, 271));
    wait(&mut g, 13);
    assert_eq!(g.last_hit, p(800, 400));
    wait(&mut g, 21);
    assert_eq!(g.last_hit, p(236, 522));
    enter(&mut g, Scene::Hall, 130);
    click(&mut g, PRINTS[0]);
    wait(&mut g, 42);
    assert_eq!(g.lock.pressed, [true, false]);
    click(&mut g, PRINTS[1]);
    wait(&mut g, 100);
    assert!(g.lock.opened);
    click(&mut g, DOOR);
    enter(&mut g, Scene::Table, 127);
    g
}

fn take(g: &mut Story, at: Pos) {
    click(g, at);
    wait(g, MEMORY_ENDS + 18);
    assert!(g.eye.pulling());
    let offset = if at.x > 640 { -236 } else { 236 };
    click(g, at + p(offset, 32));
    wait(g, EYE_PERIOD - MEMORY_ENDS - 18);
}

fn story_to_seam_with(face: the_other_knock::album::Face) -> Story {
    let mut g = door();
    for (at, n) in [
        (p(236, 251), 48),
        (p(500, 578), 84),
        (p(705, 246), 64),
        (p(1011, 567), 82),
        (p(1159, 249), 90),
    ] {
        click(&mut g, at);
        wait(&mut g, n);
    }
    enter(&mut g, Scene::Eye, 200);
    for at in PIECES {
        take(&mut g, at);
    }
    enter(&mut g, Scene::Album, 155);
    for _ in 0..2 {
        click(&mut g, p(640, 420));
        wait(&mut g, 20);
    }
    for _ in 0..5 {
        click(&mut g, face.center());
    }
    assert_eq!(g.photo.erased, Some(face));
    wait(&mut g, 52);
    click(&mut g, p(640, 612));
    enter(&mut g, Scene::Needle, 63);
    g
}
fn circle(g: &mut Story) {
    let center = p(654, 367);
    for n in 0..=73 {
        g.go(center + Pos::polar(270 + 5 * n, 133));
        wait(g, 1);
    }
}
fn endgame(hug: bool) -> Story {
    through(hug, the_other_knock::album::Face::Sister)
}
fn through(hug: bool, face: the_other_knock::album::Face) -> Story {
    let mut g = story_to_seam_with(face);
    click(&mut g, p(521, 367));
    wait(&mut g, 17);
    circle(&mut g);
    assert_eq!(g.snare.caught, 1);
    wait(&mut g, 69);
    if hug {
        let spirit = g.snare.spirit;
        click(&mut g, spirit);
        wait(&mut g, 125);
        assert!(g.snare.escaped);
    } else {
        circle(&mut g);
        assert_eq!(g.snare.caught, 2);
    }
    enter(&mut g, Scene::Doors, 158);
    let ready = g.beat.ready();
    wait(&mut g, ready);
    let side = g.beat.sister();
    assert_eq!(g.verdict.sounded[side], 4);
    assert_eq!(g.verdict.sounded[1 - side], 3);
    g
}

#[test]
fn path_to_telephone_and_memory_of_previous_visitor() {
    let mut g = endgame(true);
    click(&mut g, PHONE);
    enter(&mut g, Scene::End(Ending::Receiver), 75);
    assert_eq!(g.endings, Ending::Receiver.flag());
    g.title();
    wait(&mut g, 60);
    assert_eq!(g.last_hit, p(130, 271));
    assert_eq!(g.beat.count, 0);
    wait(&mut g, 34);
    assert_eq!(g.last_hit, p(236, 522));
}

#[test]
fn sew_and_replay_each_door() {
    let mut g = endgame(false);
    click(&mut g, PHONE);
    assert!(g.verdict.refused > 0 && g.transition.is_none());
    let side = g.beat.sister();
    click(&mut g, HINGES[side]);
    wait(&mut g, 7);
    assert_eq!(g.verdict.sounded[side], 1);
    wait(&mut g, 90);
    assert_eq!(g.verdict.sounded[side], 4);
    for (i, end) in [(side, Ending::Sister), (1 - side, Ending::Copy)] {
        g.press(HINGES[i]);
        wait(&mut g, HOLD.into());
        g.release();
        enter(&mut g, Scene::End(end), 63);
        assert_ne!(g.endings & end.flag(), 0);
        wait(&mut g, 209);
        g.revisit(Scene::Doors);
        enter(&mut g, Scene::Doors, 80);
        wait(&mut g, 299);
    }
    assert_eq!(g.endings, 3);
}
#[test]
fn gaze_catches_motion_from_the_past_and_preserves_the_banked_piece() {
    let mut g = Story::default();
    g.start(Scene::Eye);
    take(&mut g, PIECES[0]);
    assert_eq!(g.eye.pocket, 1);
    click(&mut g, PIECES[1]);
    wait(&mut g, MEMORY_BEGINS);
    assert_eq!(g.eye.collected, 2);
    click(&mut g, PIECES[2]);
    wait(&mut g, 105);
    assert!(!g.eye.failed);
    wait(&mut g, 8);
    assert!(g.eye.failed);
    assert_eq!(g.eye.collected, 1);
    wait(&mut g, EYE_PERIOD - 113 - MEMORY_BEGINS);
    assert!(!g.eye.failed);
}

#[test]
fn pause_stops_the_house_and_aborts_a_half_open_door() {
    let mut g = endgame(true);
    g.press(HINGES[1]);
    wait(&mut g, 30);
    g.pause();
    let time = g.age;
    wait(&mut g, 140);
    assert_eq!(g.age, time);
    g.pause();
    wait(&mut g, 140);
    assert_eq!(g.scene, Scene::Doors);
    assert_eq!(g.transition, None);
}

#[test]
fn a_fourth_ending_for_a_missing_mother_and_an_unanswered_knock() {
    use the_other_knock::album::Face;
    let mut g = through(true, Face::Mother);
    wait(&mut g, 250);
    assert!(g.verdict.silence > 200);
    click(&mut g, HINGES[1]);
    assert_eq!(g.verdict.silence, 0);
    wait(&mut g, 600);
    assert_eq!(g.scene, Scene::End(Ending::Mother));
    assert_eq!(g.endings, 8);
}
#[test]
fn standing_still_alone_wont_tear_a_photo() {
    let mut g = Story::default();
    g.start(Scene::Eye);
    click(&mut g, PIECES[0]);
    wait(&mut g, GAZE_ENDS);
    assert!(g.eye.missed);
    assert_eq!(g.eye.pocket, 0);
    wait(&mut g, EYE_PERIOD - GAZE_ENDS);
    take(&mut g, PIECES[0]);
    assert_eq!(g.eye.pocket, 1);
}
#[test]
fn crossing_the_wrong_face_also_counts() {
    use the_other_knock::album::Face;
    let mut g = Story::default();
    g.start(Scene::Album);
    wait(&mut g, 25);
    for _ in 0..2 {
        click(&mut g, p(614, 606));
        wait(&mut g, 25);
    }
    let center = Face::SelfPortrait.center();
    g.press(center + p(-68, 60));
    g.scratch(center + p(69, -54), false);
    g.scratch(center + p(-45, 56), false);
    assert_eq!(g.photo.erased, Some(Face::SelfPortrait));
    assert_eq!(g.album, 3);
}

#[test]
fn rapid_scribble_runs_at_the_dolls_pace_and_does_not_cut_corners() {
    let mut g = Story::default();
    g.start(Scene::Needle);
    let start = p(521, 367);
    g.press(start);
    for n in 0..=72 {
        g.drag(p(654, 367) + Pos::polar(270 + 5 * n, 133));
    }
    g.release();
    assert!(g.route.len() > 40);
    wait(&mut g, 105);
    assert_eq!(g.snare.caught, 1);
    assert!(g.route.is_empty());
}
#[test]
fn a_thoughtful_visitor_can_skip_a_protracted_replay() {
    let mut g = Story::default();
    click(&mut g, p(263, 335));
    wait(&mut g, 606);
    click(&mut g, p(194, 229));
    wait(&mut g, 9);
    click(&mut g, p(249, 319));
    wait(&mut g, 131);
    assert!(g.slow_knocks());
    click(&mut g, p(1, 1));
    enter(&mut g, Scene::Hall, 90);
    assert_eq!(g.beat.beats, [0, 606, 615]);
    g.start(Scene::Doors);
    wait(&mut g, 180);
    assert!(g.slow_knocks());
    click(&mut g, p(2, 2));
    assert_eq!(g.verdict.sounded.iter().sum::<u8>(), 7);
    assert!(g.verdict.opening.is_none());
}
