use macroquad::audio::{self, Sound};
use include_dir::{Dir, include_dir};
use crate::*;

static SOUNDS_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/res/sounds");

pub struct SoundHandle {
    sound: Option<Sound>,
    volume: f32,
    has_started: bool,
}

impl SoundHandle {
    pub fn new(path: &str, volume: f32) -> SoundHandle
    {
        println!("Loading sound {}", path);
        let file = SOUNDS_DIR.get_file(path).unwrap().contents();
        let sound = core::run_async(audio::load_sound_from_bytes(file)).ok();
        if !sound.is_some() {
            println!("Could not find sound {}", path);
        }
        SoundHandle {
            sound: sound,
            volume: volume,
            has_started: false
        }
    }

    pub const fn default() -> SoundHandle { 
        SoundHandle {
            sound: None,
            volume: 0.0,
            has_started: false
        }
    }

    pub fn is_valid(&self) -> bool {
        self.sound.is_some()
    }

    pub fn play(&self) {
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        let volume = self.volume;
        audio::play_sound(sound, audio::PlaySoundParams { looped: false, volume: volume });
    }

    pub fn start(&mut self) {
        if self.has_started {
            return
        }
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        let volume = self.volume;
        audio::play_sound(sound, audio::PlaySoundParams { looped: true, volume: volume });
        self.has_started = true;
    }

    pub fn stop(&mut self) {
        if !self.has_started {
            return
        }
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        audio::stop_sound(sound);
        self.has_started = false;
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume;
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        let volume = volume;
        audio::set_sound_volume(sound, volume);
    }

    pub fn get_volume(&self) -> f32 {
        self.volume
    }
}
