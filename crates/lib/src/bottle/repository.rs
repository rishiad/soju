use std::path::Path;

use super::model::Bottle;
use super::state::{load_state, BottleEntry};
use crate::error::{Error, Result};
use crate::paths::AppPaths;

pub const BOTTLE_METADATA_FILE: &str = "bottle.toml";

pub fn list_bottles() -> Result<Vec<BottleEntry>> {
    let paths = AppPaths::resolve()?;
    Ok(load_state(&paths)?.bottles)
}

pub fn load_bottle(id_or_name: &str) -> Result<Bottle> {
    let paths = AppPaths::resolve()?;
    let state = load_state(&paths)?;
    let entry = state
        .bottles
        .iter()
        .find(|entry| entry.id.as_str() == id_or_name || entry.name == id_or_name)
        .ok_or_else(|| Error::BottleNotFound(id_or_name.to_owned()))?;

    load_bottle_at(&entry.path)
}

pub fn load_bottle_at(path: &Path) -> Result<Bottle> {
    let metadata_path = path.join(BOTTLE_METADATA_FILE);
    let contents = std::fs::read_to_string(&metadata_path)?;
    Ok(toml::from_str(&contents)?)
}

pub fn save_bottle(bottle: &Bottle) -> Result<()> {
    std::fs::create_dir_all(&bottle.path)?;
    let contents = toml::to_string_pretty(bottle)?;
    std::fs::write(bottle.path.join(BOTTLE_METADATA_FILE), contents)?;
    Ok(())
}
