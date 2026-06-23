use std::path::PathBuf;

use time::OffsetDateTime;

use super::id::BottleId;
use super::time_format;
use crate::error::Result;
use crate::paths::AppPaths;

pub const STATE_VERSION: u32 = 1;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct State {
    pub version: u32,
    #[serde(default)]
    pub bottles: Vec<BottleEntry>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            version: STATE_VERSION,
            bottles: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BottleEntry {
    pub id: BottleId,
    pub name: String,
    pub path: PathBuf,
    #[serde(with = "time_format")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time_format")]
    pub updated_at: OffsetDateTime,
}

pub fn load_state(paths: &AppPaths) -> Result<State> {
    if !paths.state_file.exists() {
        return Ok(State::default());
    }

    let contents = std::fs::read_to_string(&paths.state_file)?;
    Ok(toml::from_str(&contents)?)
}

pub fn save_state(paths: &AppPaths, state: &State) -> Result<()> {
    std::fs::create_dir_all(&paths.data_dir)?;
    let contents = toml::to_string_pretty(state)?;
    std::fs::write(&paths.state_file, contents)?;
    Ok(())
}
