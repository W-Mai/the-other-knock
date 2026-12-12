//! Borrow MIRX texels directly from the image of this program.
use crate::house::{Ending, Scene};
use mirui::core::cache::MaxSize;
use mirui::render::{
    font::{Font, FontManager, FontToken},
    texture::{MirxTextureOptions, Texture},
};
use mirui::ui::widgets::image::ImageSource;
use mirx::reader::PayloadLimits;
macro_rules! plate {
    ($tag:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $tag, ".mirx")).as_slice()
    };
}

pub fn backdrop(scene: Scene, scratched: bool) -> ImageSource {
    let bytes = match scene {
        Scene::Knock => plate!("knocker"),
        Scene::Hall => plate!("threshold"),
        Scene::Table => plate!("supper"),
        Scene::Eye => plate!("underbed"),
        Scene::Album if scratched => plate!("portrait"),
        Scene::Album => plate!("before"),
        Scene::Needle => plate!("seam"),
        Scene::Doors => plate!("twins"),
        Scene::End(Ending::Copy) => plate!("embrace"),
        Scene::End(Ending::Sister) => plate!("threshold"),
        Scene::End(Ending::Receiver) => plate!("knocker"),
        Scene::End(Ending::Mother) => plate!("before"),
    };
    let options = MirxTextureOptions::new().with_limits(PayloadLimits::HOST);
    ImageSource::from(Texture::from_mirx_with(bytes, options).expect("valid embedded plate"))
}

fn typefaces() -> (Font, Font) {
    let serif = Font::from_mirx(
        "Noto Serif SC",
        24,
        include_bytes!("../assets/fonts/story.mirx"),
        &PayloadLimits::HOST,
    )
    .unwrap();
    let heading = Font::from_mirx(
        "Noto Serif SC Display",
        112,
        include_bytes!("../assets/fonts/title.mirx"),
        &PayloadLimits::HOST,
    )
    .unwrap();
    (serif, heading)
}

pub fn register(fonts: &FontManager) {
    let (serif, heading) = typefaces();
    fonts.add_static(FontToken::Default, serif);
    fonts.add_static(FontToken::Heading, heading);
}

pub fn lettering() -> FontManager {
    let (serif, heading) = typefaces();
    let fonts = FontManager::new(MaxSize::Unbound, serif.clone());
    fonts.add_static(FontToken::Default, serif);
    fonts.add_static(FontToken::Heading, heading);
    fonts
}
