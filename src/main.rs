#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use mirui::{
    app::{App, plugins::StdInstantClockPlugin},
    audio::SdlAudioSink,
    prelude::{RendererFactory, Surface},
    surface::{
        InputEvent, PointerKind,
        sdl::SdlSurface,
        sdl_gpu::{SdlGpuConfig, SdlGpuDriver, SdlGpuFactory, SdlGpuSurface},
    },
};

const TITLE: &str = "替我回家  /  The Other Knock";
const WIDTH: u16 = the_other_knock::house::WIDTH as u16;
const HEIGHT: u16 = the_other_knock::house::HEIGHT as u16;

fn run<B: Surface, F: RendererFactory<B>>(mut app: App<B, F>) {
    app.add_plugin(StdInstantClockPlugin);
    let game = the_other_knock::install(&mut app, SdlAudioSink::new(), false);
    if std::env::args().any(|s| s == "--check") {
        app.prepare_text_layout().expect("lettering");
        app.step();
        app.render().expect("first frame");
        assert_eq!(game.scene(), the_other_knock::house::Scene::Knock);
        app.send_input(InputEvent::PointerDown {
            kind: PointerKind::Mouse,
            id: 0,
            x: 214.into(),
            y: 492.into(),
        });
        app.step();
        app.render().expect("knock response");
        assert_eq!(game.knocks(), 1);
        println!("Mirui SDL · cover rendered and first knock registered");
    } else {
        app.run();
    }
}

fn main() {
    let config = SdlGpuConfig {
        driver: SdlGpuDriver::Auto,
        ..Default::default()
    };
    // Software rendering also works with a virtual display or an older GPU.
    if !std::env::args().any(|s| s == "--software")
        && let Ok(window) = SdlGpuSurface::with_config(TITLE, WIDTH, HEIGHT, config)
    {
        run(App::with_factory(window, SdlGpuFactory::new()));
    } else {
        run(App::new(SdlSurface::new_with_vsync(
            TITLE, WIDTH, HEIGHT, false,
        )));
    }
}
