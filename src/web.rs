use mirui::app::{App, plugins::StdInstantClockPlugin};
use mirui::audio::WebAudioSink;
use mirui::render::web_canvas::WebCanvasRendererFactory;
use mirui::surface::web_canvas::WebCanvasSurface;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn log_error(text: &str);
}
use crate::{house::Scene, show::GameHandle};

#[wasm_bindgen]
pub struct Player {
    app: App<WebCanvasSurface, WebCanvasRendererFactory>,
    game: GameHandle,
}
#[wasm_bindgen]
impl Player {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas: HtmlCanvasElement, reduced: bool) -> Result<Self, JsError> {
        std::panic::set_hook(Box::new(|info| log_error(&info.to_string())));
        let surface = WebCanvasSurface::new(canvas);
        surface.set_logical_size(Some((1280, 720)));
        let mut app = App::with_factory(surface, WebCanvasRendererFactory::new());
        app.add_plugin(StdInstantClockPlugin);
        let game = super::install(&mut app, WebAudioSink::new(), reduced);
        app.prepare_text_layout()
            .map_err(|err| JsError::new(&format!("{err:?}")))?;
        Ok(Self { app, game })
    }
    pub fn tick(&mut self) -> bool {
        self.app.step()
    }
    pub fn inactive(&self) {
        self.game.inactive();
    }
    pub fn phase(&self) -> String {
        if self.game.paused() {
            return "Paused".into();
        }
        format!("{:?}", self.game.scene())
    }
    pub fn caption(&self) -> String {
        if self.game.paused() {
            return "游戏已暂停。按 Esc 继续。".into();
        }
        let label = match self.game.scene() {
            Scene::Knock => "替我回家",
            Scene::End(e) => e.title(),
            scene => scene.label(),
        };
        format!(
            "{}。{} {}",
            label,
            self.game.caption().0,
            self.game.note().0
        )
    }
}
