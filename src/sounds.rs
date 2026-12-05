use std::{collections::HashMap, sync::{LazyLock, Mutex}};
use macroquad::audio::{self, Sound};

static SFX_COLLECTION: LazyLock<Mutex<HashMap<&str, Sound>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub struct SoundHandle {
    sound: Option<Sound>,
    volume: f32,
    has_started: bool
}

impl SoundHandle {
    pub fn new(sound: &str, volume: f32) -> SoundHandle
    {
        SoundHandle {
            sound: {
                let collection = SFX_COLLECTION.lock().unwrap();
                let sound = collection.get(sound);
                if sound.is_some() {
                    Some(sound.unwrap().clone())
                } else {
                    None
                }
            },
            volume: volume,
            has_started: false
        }
    }

    pub fn play(&self) {
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        audio::play_sound(sound, audio::PlaySoundParams { looped: false, volume: self.volume });
    }

    pub fn start(&mut self) {
        if self.has_started {
            return
        }
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        audio::play_sound(sound, audio::PlaySoundParams { looped: true, volume: self.volume });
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
        audio::set_sound_volume(sound, volume);
    }

    pub fn get_volume(&self) -> f32 {
        self.volume
    }
}

impl Drop for SoundHandle {
    fn drop(&mut self) {
        self.stop()
    }
}

pub async fn load_sfx() -> Result<(), Box<dyn std::error::Error>> {
    let mut collection = SFX_COLLECTION.lock()?;
    collection.insert("THRUST", audio::load_sound("res/thrust.wav").await?);
    collection.insert("SHOOT", audio::load_sound("res/shoot.wav").await?);
    collection.insert("BREAK", audio::load_sound("res/break.wav").await?);
    Ok(())
}

pub fn play_sound(name: &str, params: audio::PlaySoundParams)
    -> Result<(), Box<dyn std::error::Error>>
{
    let collection = SFX_COLLECTION.lock()?;
    let sound = collection.get(name).ok_or_else(|| "Could not find sound")?;
    audio::play_sound(sound, params);
    Ok(())
}

pub fn stop_sound(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let collection = SFX_COLLECTION.lock()?;
    let sound = collection.get(name).ok_or_else(|| "Could not find sound")?;
    audio::stop_sound(sound);
    Ok(())
}
