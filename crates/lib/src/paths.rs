use std::path::PathBuf;

use directories::ProjectDirs;

use crate::error::{Error, Result};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub config_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub state_file: PathBuf,
    pub bottles_dir: PathBuf,
    pub runtimes_dir: PathBuf,
    pub downloads_dir: PathBuf,
    pub logs_dir: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> Result<Self> {
        let dirs =
            ProjectDirs::from("app", "Soju", "Soju").ok_or(Error::MissingApplicationDirectories)?;

        let data_dir = dirs.data_dir().to_path_buf();
        let config_dir = dirs.config_dir().to_path_buf();
        let cache_dir = dirs.cache_dir().to_path_buf();

        Ok(Self {
            state_file: data_dir.join("state.toml"),
            bottles_dir: data_dir.join("bottles"),
            runtimes_dir: data_dir.join("runtimes"),
            downloads_dir: cache_dir.join("downloads"),
            logs_dir: data_dir.join("logs"),
            data_dir,
            config_dir,
            cache_dir,
        })
    }
}
