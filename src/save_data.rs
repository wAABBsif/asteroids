use std::{fs::File, io::{BufReader, BufWriter, Read, Write}};

use serde::{Deserialize, Serialize};

use crate::scenes;

const SAVE_FILE_NAME: &str = "data.sav";

#[derive(Deserialize, Serialize, Clone, Copy)]
pub struct Data {
    pub highscore: u64,
    pub settings: Settings
}

#[derive(Deserialize, Serialize, Clone, Copy)]
pub struct Settings {
    pub particles: bool,
    pub lighting: bool,
    pub volume: f32
}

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
        let file = File::create(SAVE_FILE_NAME)?;
        let mut writer = BufWriter::new(file);
        let bytes: Vec<u8> = postcard::to_stdvec(&self)?;
        writer.write_all(&bytes)?;
        writer.flush()?;

        Ok(())
    }

    pub fn load() -> Result<Data, Box<dyn std::error::Error>> {
        let file = File::open(SAVE_FILE_NAME)?;
        let mut reader = BufReader::new(file);
        let mut bytes: Vec<u8> = vec![];
        reader.read_to_end(&mut bytes)?;
        let data: Data = postcard::from_bytes(&bytes)?;

        scenes::menus::set_sound_volume(data.settings.volume);

        Ok(data)
    }
}

impl Default for Data {
    fn default() -> Data {
        return Data::new()
    }
}
