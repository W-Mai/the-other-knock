//! Two nearly identical door resonances. The second is damped and a semitone low.
use crate::house::Sound;
use mirui::audio::{
    AudioBank, AudioCue, AudioHandle, AudioTone, CueId, NoteEvent, Score, Waveform::*,
};

const MUSIC_BOX: CueId = CueId::new(1);
const VOICE: CueId = CueId::new(2);
pub static BANK: AudioBank = AudioBank::new(&[
    AudioCue::new(
        MUSIC_BOX,
        Score::new(
            100,
            532,
            false,
            &[
                NoteEvent::new(0, 176, 78, 55, Sine),
                NoteEvent::new(0, 72, 90, 13, Triangle),
                NoteEvent::new(40, 167, 73, 58, Sine),
                NoteEvent::new(109, 188, 72, 50, Sine),
                NoteEvent::new(129, 226, 48, 35, Sine),
                NoteEvent::new(152, 88, 83, 18, Triangle),
                NoteEvent::new(274, 212, 61, 29, Sine),
                NoteEvent::new(280, 192, 60, 23, Sine),
                NoteEvent::new(294, 151, 35, 66, Sine),
                NoteEvent::new(420, 103, 78, 15, Sine),
            ],
        ),
    ),
    AudioCue::new(
        VOICE,
        Score::new(
            100,
            230,
            false,
            &[
                NoteEvent::new(0, 201, 47, 47, Triangle),
                NoteEvent::new(1, 191, 48, 41, Sine),
                NoteEvent::new(42, 138, 59, 30, Sine),
                NoteEvent::new(47, 128, 71, 11, Triangle),
                NoteEvent::new(78, 120, 60, 23, Sine),
                NoteEvent::new(118, 87, 47, 42, Sine),
            ],
        ),
    ),
]);

pub fn perform(audio: &AudioHandle, sound: Sound) {
    let hit = |offset, pitch, duration, gain, wave| {
        audio.tone(AudioTone::new(pitch, wave, duration, gain).with_delay_ms(offset));
    };
    match sound {
        Sound::Mute(mute) => {
            if mute {
                audio.stop_all();
            }
            audio.set_muted(mute);
        }
        Sound::Room => {
            hit(0, 30, 4020, 45, Sine);
            hit(100, 31, 3360, 28, Sine);
            hit(500, 49, 2200, 10, Triangle);
        }
        Sound::Knock | Sound::Answer => {
            let d = if sound == Sound::Answer { 2 } else { 0 };
            hit(0, 64 - d, 39, 69, Triangle);
            hit(1, 46 - d, 121, 135, Sine);
            hit(8, 37 - d, 275, 135, Sine);
            hit(17, 29 - d, 341, 97, Sine);
            hit(106, 42 - d, 236, 33, Sine);
            if d > 0 {
                hit(8, 83, 359, 14, Triangle);
            }
        }
        Sound::Breath => {
            audio.play(VOICE);
        }
        Sound::End => {
            audio.play(MUSIC_BOX);
        }
        Sound::Open => {
            hit(0, 26, 1232, 100, Sine);
            hit(5, 27, 1100, 71, Sine);
            hit(74, 61, 498, 23, Triangle);
            hit(153, 59, 700, 11, Triangle);
        }
        Sound::Imprint => {
            hit(0, 55, 200, 52, Triangle);
            hit(11, 43, 544, 67, Sine);
        }
        Sound::Snap(n) => {
            let k = [74, 73, 66, 62, 61][n as usize];
            hit(0, 95, 27, 36, Triangle);
            hit(3, k, 615, 68, Sine);
            hit(41, k - 12, 412, 43, Sine);
            hit(67, k + 7, 182, 18, Triangle);
        }
        Sound::Swipe | Sound::Hush => {
            for i in 0..5 {
                hit(60 * i, 38 + 4 * i as u8, 330, 25, Triangle);
            }
            hit(122, 78, 696, 10, Sine);
        }
        Sound::Catch => {
            hit(0, 32, 790, 130, Triangle);
            hit(2, 49, 451, 79, Triangle);
            hit(6, 50, 355, 69, Triangle);
            hit(67, 39, 550, 53, Sine);
        }
        Sound::Scratch => {
            for i in 0..5 {
                hit(22 * i, 67 - 3 * i as u8, 84, 18, Triangle);
            }
        }
        Sound::Chime(n) => {
            let k = [75, 78, 79][usize::from(n)];
            hit(0, k, 1630, 60, Sine);
            hit(12, k + 12, 61, 22, Triangle);
            hit(72, k - 12, 852, 29, Sine);
        }
        Sound::Watch => {
            hit(0, 65, 1610, 22, Sine);
            hit(17, 66, 1583, 26, Sine);
            hit(18, 29, 1510, 78, Sine);
        }
        Sound::Stitch => {
            for i in 0..6 {
                hit(i * 112, 92 - 4 * i as u8, 40, 37, Triangle);
                hit(i * 112 + 20, 47, 88, 67, Sine);
            }
            hit(52, 43, 1646, 97, Sine);
        }
        Sound::Embrace => {
            audio.play(VOICE);
            hit(53, 70, 1932, 41, Sine);
        }
        Sound::Bell => {
            for i in 0..3 {
                hit(187 * i, 81, 366, 28, Triangle);
                hit(187 * i + 13, 87, 226, 21, Sine);
            }
        }
        Sound::Step => {
            hit(0, 44, 46, 20, Triangle);
            hit(4, 32, 100, 34, Sine);
        }
        Sound::Switch => {
            hit(0, 72, 42, 29, Triangle);
        }
    }
}
