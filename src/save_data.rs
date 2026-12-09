use std::sync::Mutex;

#[derive(Clone, Copy)]
pub struct Data {
    pub highscore: u64,
    pub settings: Settings
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub particles: bool,
    pub lighting: bool,
    pub volume: f32
}

static TEMP_DATA: Mutex<Data> = Mutex::new(Data::new());

impl Data {
    pub const fn new() -> Data {
        Data {
            highscore: 0,
            settings: Settings {
                particles: true,
                lighting: true,
                volume: 1.0
            }
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut temp_data = TEMP_DATA.lock()?;
        *temp_data = self.clone();
        Ok(())
    }

    pub fn load() -> Result<Data, Box<dyn std::error::Error>> {
        let temp_data = TEMP_DATA.lock()?;
        crate::sounds::set_global_volume(temp_data.settings.volume);
        Ok(temp_data.clone())
    }
}

impl Default for Data {
    fn default() -> Data {
        return Data::new()
    }
}
