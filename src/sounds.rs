use std::{collections::HashMap, sync::{LazyLock, Mutex}};
use macroquad::audio::{self, Sound};

static SFX_COLLECTION: LazyLock<Mutex<HashMap<&str, Sound>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub async fn load_sfx() -> Result<(), Box<dyn std::error::Error>> {
    let mut collection = SFX_COLLECTION.lock()?;
    collection.insert("THRUST", audio::load_sound("res/thrust.wav").await?);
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
