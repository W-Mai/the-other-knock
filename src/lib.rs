//! 替我回家 · A small, playable ghost story written for Mirui.
pub mod album;
pub mod house;
mod ink;
mod plates;
pub mod show;
mod sound;
mod stage;
pub mod thread;
#[cfg(target_arch = "wasm32")]
mod web;

use house::{Ending, KNOTS, Scene};
use ink::*;
use mirui::app::plugins::AudioPlugin;
use mirui::audio::AudioSink;
use mirui::input::event::scroll::TouchAction;
use mirui::prelude::*;
use mirui::render::font::FontManager;
use mirui::ui::widgets::{Image, ParagraphStyle, Text};
use show::{CHOICES, Game};
use stage::Knocker;
use thread::Pos;

const CENTER: ParagraphStyle = ParagraphStyle::label();
const START: ParagraphStyle = ParagraphStyle::label_start();
const SWITCH: StylePreset<Text> = style! {
    font_size: 18, text_color: ColorToken::OnSurfaceVariant, paragraph: CENTER, width: 88, height: 51,
};
const EXIT: StylePreset<Text> = style! {
    font_size: 21, text_color: ColorToken::OnSurface, paragraph: START, height: 58, width: 155,
};
const WORDS: [&str; 5] = ["别", "让", "它", "进", "来"];

#[compose]
fn cover(game: model!(Game)) -> Entity {
    let tilt = animated!(
        SMOOTH,
        if game.reply() > 0 {
            Fixed::from_int(7)
        } else {
            Fixed::ZERO
        }
    );
    ui! {
        Stack (frame:(1280,720)) {
            Text (left:148,top:181,frame:(390,30),font_size:17,text_color:ASH,paragraph:START,"T H E    O T H E R    K N O C K")
            Text (left:77,top:208,frame:(550,143),font:FontToken::Heading,font_size:115,text_color:PAPER,paragraph:START,
                translate_x:${tilt.get()},"替我回家")
            Text (left:74,top:376,frame:(557,44),font_size:26,text_color:ASH,paragraph:START,"「妈，门外那个也是我。」")
            walk 0..3usize with k {
                Knocker (frame:40,left:78+56*k as i32,top:483,
                    touched:${ if k<game.knocks() as usize { Fixed::ONE } else { Fixed::ZERO } },
                    echo:${ if k<game.reply() as usize { Fixed::ONE }else{ Fixed::ZERO } },
                    animate: (touched = BOUNCY, echo = INTERACTIVE))
            }
            Text (left:265,top:480,frame:(410,44),font_size:23,text_color:${if game.reply()>0{LIGHT}else{PAPER}},
                paragraph: START, text:${game.caption().0},capacity:128)
            Text (left:88,top:548,frame:(476,30),font_size:17,text_color:GREY,paragraph:START,
                text:${game.note().0},capacity:90)
        }
    }
}

#[compose]
fn caption(game: model!(Game)) -> Entity {
    ui! {
        Stack (frame:(1280,720)) {
            Text (left:45,top:22,frame:(200,43),font_size:20,text_color: PAPER,paragraph:START,
                text:${game.scene().label()},capacity:64)
            Text (left:10,top:621,frame:(1260,48),font_size:26,text_color:PAPER,paragraph:CENTER,
                text:${game.caption().0},capacity:180)
            Text (left:10,top:667,frame:(1260,37),font_size:18,text_color:GREY,paragraph:CENTER,
                text:${game.note().0},capacity:130)
            Stack (frame:(1280,720)) {
                walk 0..5usize with n {
                    if ${game.scene()==Scene::Table && game.visible_words()&(1<<n)!=0}{
                        Text (left:KNOTS[n].x.to_int()-28,top:KNOTS[n].y.to_int()-32,frame:(56,64),font_size:36,
                            text_color:PAPER,paragraph:CENTER,text:WORDS[n])
                    }
                }
            }
        }
    }
}
fn last(e: Scene) -> Ending {
    match e {
        Scene::End(kind) => kind,
        _ => Ending::Copy,
    }
}

#[compose]
fn epilogue(game: model!(Game)) -> Entity {
    ui! {
        Stack (frame:(1280,720)){
            Text (left:92,top:111,frame:(330,40),font_size:18,text_color:LIGHT,paragraph:START,"门    后")
            Text (left:87,top:152,frame:(450,96),font:FontToken::Heading,font_size:72,text_color:PAPER,paragraph:START,
                text:${last(game.scene()).title()},capacity:32)
            walk 0..3usize with n {
                if ${game.end_lines() as usize>n}{
                    Text (left:91,top:295+59*n as i32,frame:(628,53),font_size:25,paragraph:START,
                        text_color:if n==2{LIGHT}else{PAPER},text:${last(game.scene()).lines()[n]},capacity:130)
                }
            }
            if ${ game.end_lines() >= 4 } {
                Row (left: 92, top: 531, frame: (650, 58), gap: 4) {
                    walk 0..CHOICES.len() with n {
                        Text (style: EXIT, text: CHOICES[n].text)
                            on Tap { game.revisit(CHOICES[n].destination); }
                    }
                }
            }
        }
    }
}

#[compose]
fn menu(game: model!(Game)) -> Entity {
    ui! {
        Stack (frame:(1280,720),bg_color:Color::rgba(2,1,4,229)){
            Text (left:0,top:144,frame:(1280,88),font_size:52,text_color:PAPER,paragraph:CENTER,"屏   息")
            Text (left:0,top:234,frame:(1280,60),font_size:22,text_color:ASH,paragraph:CENTER,text:${game.caption().0},capacity:180)
            Text (left:478,top:322,frame:(324,58),id:"resume",font_size:26,text_color:LIGHT,paragraph:CENTER,"继  续")
                on Tap {game.pause();}
            Text (left:478,top:397,frame:(324,58),id:"restart",font_size:24,text_color:PAPER,paragraph:CENTER,"重来这一幕")
                on Tap {game.reset();}
            Text (left:478,top:472,frame:(324,58),id:"home",font_size:24,text_color:PAPER,paragraph:CENTER,"回到门外")
                on Tap {game.title();}
            Text (left:0,top:605,frame:(1280,48),font_size:17,text_color:GREY,paragraph:CENTER,"Esc   继续         R   重来         M   声音")
        }
    }
}

#[event]
fn touch(input: event!(Pressed), game: model!(Game)) {
    game.press(Pos {
        x: input.x,
        y: input.y,
    });
}
#[event]
fn grab(input: event!(DragStart), game: model!(Game)) -> bool {
    game.drag(Pos {
        x: input.x,
        y: input.y,
    });
    true
}
#[event]
fn pull(input: event!(DragMove), game: model!(Game)) -> bool {
    game.drag(Pos {
        x: input.x,
        y: input.y,
    });
    true
}
#[event]
fn keyboard(input: event!(Key), game: model!(Game)) -> bool {
    use PhysicalKey::*;
    if input.repeat == Some(true)
        || input
            .modifiers
            .is_some_and(|m| m.control || m.meta || m.alt)
    {
        return false;
    }
    match input.physical {
        Some(
            k @ (Space | Enter | Escape | KeyP | KeyR | KeyM | KeyA | KeyD | KeyS | KeyW
            | ArrowLeft | ArrowRight | ArrowUp | ArrowDown | Digit1 | Digit2 | Digit3 | Digit4),
        ) => {
            game.key(k, input.pressed);
            true
        }
        _ => false,
    }
}

#[compose]
pub fn play(game: model!(Game)) -> Entity {
    ui! {
        Stack (frame: (1280, 720), bg_color: BLACK, clip_children: true) {
            Image (
                frame: (1280, 720),
                src: ${ plates::backdrop(game.scene(), game.scratched()) }
            )
            if ${ game.scene() == Scene::Knock } {
                cover(game)
            }
            View (frame: (1280, 720)) [
                stage::PaperTheatre { game: game.clone() },
                mirui::ui::IgnoreHitTest
            ]
            if ${ !matches!(game.scene(), Scene::Knock | Scene::End(_)) } {
                caption(game)
            }
            View (frame: (1280, 720), id: "floor") [TouchAction::None]
                on Pressed(touch::callback(game.clone()))
                on DragStart(grab::callback(game.clone()))
                on DragMove(pull::callback(game.clone()))
                on Released { game.release(); }
                on DragEnd { game.release(); }
                on PressCancelled { game.cancel(); }
                on DragCancel { game.cancel(); }
            if ${ matches!(game.scene(), Scene::End(_)) } {
                epilogue(game)
            }
            View (frame: (1280, 720)) [
                stage::Curtain { game: game.clone() },
                mirui::ui::IgnoreHitTest
            ]
            if ${ game.paused() } {
                menu(game)
            }
            Text (
                style: SWITCH, left: 1081, top: 16, id: "mute",
                text: ${ if game.muted() { "静音" } else { "有声" } }, capacity: 20
            ) on Tap { game.silent(); }
            Text (
                style: SWITCH, left: 1169, top: 16, id: "pause",
                text: ${ if game.paused() { "继续" } else { "暂停" } }, capacity: 20
            ) on Tap { game.pause(); }
        }
    }
}

#[install]
fn ink_and_paper(setup: &mut Setup<'_>) {
    setup
        .with_widget(stage::count::view())
        .with_widget(stage::performance::view())
        .with_widget(stage::fade::view());
}

#[preview(name="The Other Knock",size=(1280,720),theme="dark",install=ink_and_paper)]
pub fn study(game: model!(Game)) -> Entity {
    res!(FontManager).with(|fonts| plates::register(&fonts));
    ui! { play(game) }
}

pub fn install<B: Surface, F: RendererFactory<B>>(
    app: &mut App<B, F>,
    sink: impl AudioSink + 'static,
    reduced: bool,
) -> show::GameHandle {
    app.with_theme(
        Theme::dark()
            .with(ColorToken::OnSurface, PAPER)
            .with(ColorToken::OnSurfaceVariant, ASH)
            .with(ColorToken::Surface, BLACK)
            .with(ColorToken::Primary, RED),
    );
    if reduced {
        app.set_motion_policy(MotionPolicy::Reduced);
    }
    app.with_fonts(plates::lettering())
        .with_default_widgets()
        .with_default_systems()
        .install(ink_and_paper)
        .add_plugin(AudioPlugin::new(sink, &sound::BANK));
    let root = app.spawn_root().id();
    let mut initial = Game::default();
    initial.reduced = reduced;
    let game = app.add_model(initial).finish();
    let audio = app.audio().expect("audio plugin");
    game.on_effect(move |s: &house::Sound| sound::perform(&audio, *s))
        .expect("one listener per performance");
    app.on_event(Key::EVENT, keyboard::callback(game.clone()));
    app.add_system(show::clockwork::system(game.clone()));
    app.compose(root, play(game.clone()));
    game
}
