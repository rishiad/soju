use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use time::OffsetDateTime;

use super::id::BottleId;
use super::time_format;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Bottle {
    pub id: BottleId,
    pub name: String,
    pub path: PathBuf,
    pub prefix_path: PathBuf,
    #[serde(with = "time_format")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time_format")]
    pub updated_at: OffsetDateTime,
    pub runtime: RuntimeSelection,
    pub settings: BottleSettings,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RuntimeSelection {
    pub kind: RuntimeKind,
    pub path: Option<PathBuf>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeKind {
    System,
    Managed,
    CrossOver,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BottleSettings {
    pub windows_version: WindowsVersion,
    pub sync: SyncMode,
    pub architecture: BottleArchitecture,
    pub environment: BTreeMap<String, String>,
}

impl Default for BottleSettings {
    fn default() -> Self {
        let mut environment = BTreeMap::new();
        environment.insert("WINEDEBUG".to_owned(), "-all".to_owned());

        Self {
            windows_version: WindowsVersion::Win10,
            sync: SyncMode::Msync,
            architecture: BottleArchitecture::Win64,
            environment,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowsVersion {
    Win10,
    Win11,
}

impl WindowsVersion {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Win10 => "win10",
            Self::Win11 => "win11",
        }
    }
}

impl fmt::Display for WindowsVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for WindowsVersion {
    type Err = ParseEnumError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "win10" | "windows10" | "windows_10" => Ok(Self::Win10),
            "win11" | "windows11" | "windows_11" => Ok(Self::Win11),
            _ => Err(ParseEnumError::new("WindowsVersion", value)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SyncMode {
    None,
    Esync,
    Msync,
}

impl SyncMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Esync => "esync",
            Self::Msync => "msync",
        }
    }
}

impl fmt::Display for SyncMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for SyncMode {
    type Err = ParseEnumError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "none" | "off" => Ok(Self::None),
            "esync" => Ok(Self::Esync),
            "msync" => Ok(Self::Msync),
            _ => Err(ParseEnumError::new("SyncMode", value)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParseEnumError {
    type_name: &'static str,
    value: String,
}

impl ParseEnumError {
    fn new(type_name: &'static str, value: &str) -> Self {
        Self {
            type_name,
            value: value.to_owned(),
        }
    }
}

impl fmt::Display for ParseEnumError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid {} value `{}`",
            self.type_name, self.value
        )
    }
}

impl std::error::Error for ParseEnumError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BottleArchitecture {
    Win64,
}
