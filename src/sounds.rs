use macroquad::audio::{self, Sound};

pub struct SoundHandle {
    sound: Option<Sound>,
    volume: f32,
    stop_on_drop: bool,
    has_started: bool,
}

impl SoundHandle {
    pub fn new(path: &str, volume: f32, stop_on_drop: bool) -> SoundHandle
    {
        println!("Loading sound {}", path);
        let sound = crate::run_async(audio::load_sound(path)).ok();
        if !sound.is_some() {
            println!("Could not find sound {}", path);
        }
        SoundHandle {
            sound: crate::run_async(audio::load_sound(path)).ok(),
            volume: volume,
            stop_on_drop: stop_on_drop,
            has_started: false
        }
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

impl Drop for SoundHandle {
    fn drop(&mut self) {
        if self.stop_on_drop {
            self.stop()
        }
    }
}
