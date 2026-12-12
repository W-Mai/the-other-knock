use mirui::audio::SilentAudioSink;
use mirui::prelude::*;
use mirui::surface::{InputEvent, PointerKind};
use the_other_knock::{house::Scene, install};

#[test]
fn frame_and_input() {
    let mut app = App::headless(1280, 720);
    app.add_resource(MonoClock::new(|| 0));
    let game = install(&mut app, SilentAudioSink::default(), false);
    app.prepare_text_layout().unwrap();
    app.step();
    assert_eq!(game.scene(), Scene::Knock);
    assert_eq!(game.knocks(), 0);
    app.send_input(InputEvent::PointerDown {
        kind: PointerKind::Mouse,
        id: 0,
        x: 286.into(),
        y: 507.into(),
    });
    app.step();
    assert_eq!(game.knocks(), 1);
}

#[test]
fn embedded_preview_keeps_the_same_press_target_and_a_live_model() {
    use the_other_knock::{show::Game, study};
    let (mut app, game) = study::preview_with(Game::default());
    app.set_motion_policy(MotionPolicy::Reduced);
    app.advance_ms(32);
    let original = app.find_by_id("floor").unwrap();
    app.run_timeline(SimTimeline::new(vec![SimAction::tap_center().on("floor")]));
    assert_eq!(game.knocks(), 1);
    app.run_timeline(SimTimeline::new(vec![SimAction::tap_center().on("pause")]));
    assert!(game.paused());
    app.run_timeline(SimTimeline::new(vec![SimAction::tap_center().on("resume")]));
    assert!(!game.paused());
    assert_eq!(app.find_by_id("floor"), Some(original));
}
