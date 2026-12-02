use macroquad::audio;

pub struct SoundCollection {
    pub thrust: audio::Sound
}

impl SoundCollection {
    pub async fn new() -> Result<SoundCollection, Box<dyn std::error::Error>> {
        Ok(SoundCollection {
            thrust: audio::load_sound("res/thrust.wav").await?
        })
    }
}
