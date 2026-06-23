use std::path::{Path, PathBuf};

use crate::command::{capture, find_command, CommandSpec};
use crate::error::Result;
use crate::paths::AppPaths;

const ROSETTA_RUNTIME: &str = "/Library/Apple/usr/libexec/oah/libRosettaRuntime";

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DoctorReport {
    pub host: HostReport,
    pub paths: AppPaths,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HostReport {
    pub os: String,
    pub macos_version: Option<String>,
    pub architecture: String,
    pub is_apple_silicon: bool,
    pub rosetta_installed: bool,
    pub homebrew: Option<PathBuf>,
}

impl HostReport {
    pub async fn detect() -> Result<Self> {
        let architecture = detect_architecture()
            .await
            .unwrap_or_else(|| std::env::consts::ARCH.to_owned());
        let macos_version = detect_macos_version().await;
        let homebrew = find_command("brew");

        Ok(Self {
            os: std::env::consts::OS.to_owned(),
            macos_version,
            is_apple_silicon: architecture == "arm64" || architecture == "aarch64",
            architecture,
            rosetta_installed: rosetta_installed(),
            homebrew,
        })
    }
}

pub async fn doctor() -> Result<DoctorReport> {
    Ok(DoctorReport {
        host: HostReport::detect().await?,
        paths: AppPaths::resolve()?,
    })
}

pub fn rosetta_installed() -> bool {
    Path::new(ROSETTA_RUNTIME).exists()
}

pub fn homebrew_path() -> Option<PathBuf> {
    find_command("brew")
}

async fn detect_macos_version() -> Option<String> {
    if std::env::consts::OS != "macos" {
        return None;
    }

    capture(&CommandSpec::new("sw_vers", ["-productVersion"]))
        .await
        .ok()
        .map(|output| output.stdout)
        .filter(|value| !value.is_empty())
}

async fn detect_architecture() -> Option<String> {
    capture(&CommandSpec::new("uname", ["-m"]))
        .await
        .ok()
        .map(|output| output.stdout)
        .filter(|value| !value.is_empty())
}
