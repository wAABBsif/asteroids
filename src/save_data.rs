use std::{fs::File, io::{BufReader, BufWriter, Read, Write}, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::scenes;

const DATA_DIRECTORY: &str = "asteroids";
const DATA_NAME: &str = "data.sav";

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
        let path = Data::get_path()?;
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        let bytes: Vec<u8> = postcard::to_stdvec(&self)?;
        writer.write_all(&bytes)?;
        writer.flush()?;

        Ok(())
    }

    pub fn load() -> Result<Data, Box<dyn std::error::Error>> {
        let path = Data::get_path()?;
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let mut bytes: Vec<u8> = vec![];
        reader.read_to_end(&mut bytes)?;
        let data: Data = postcard::from_bytes(&bytes)?;

        scenes::menus::set_sound_volume(data.settings.volume);

        Ok(data)
    }

    pub fn get_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
        let mut result = dirs::data_dir().ok_or("Could not find data directory")?;
        result.push(DATA_DIRECTORY);
        std::fs::create_dir_all(&result)?;
        result.push(DATA_NAME);
        Ok(result)
    }
}

impl Default for Data {
    fn default() -> Data {
        return Data::new()
    }
}
