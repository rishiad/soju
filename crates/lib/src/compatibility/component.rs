use std::path::PathBuf;

use crate::command::CommandSpec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentKind {
    Rosetta,
    Homebrew,
    Wine,
    Winetricks,
    Cabextract,
    #[serde(rename = "gstreamer")]
    GStreamer,
}

impl ComponentKind {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Rosetta => "Rosetta 2",
            Self::Homebrew => "Homebrew",
            Self::Wine => "Wine Stable",
            Self::Winetricks => "winetricks",
            Self::Cabextract => "cabextract",
            Self::GStreamer => "GStreamer runtime",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentState {
    Installed,
    Missing,
    Unsupported,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ComponentStatus {
    pub kind: ComponentKind,
    pub name: String,
    pub state: ComponentState,
    pub detected_path: Option<PathBuf>,
    pub message: Option<String>,
}

impl ComponentStatus {
    pub fn installed(kind: ComponentKind, detected_path: impl Into<Option<PathBuf>>) -> Self {
        Self {
            kind,
            name: kind.display_name().to_owned(),
            state: ComponentState::Installed,
            detected_path: detected_path.into(),
            message: None,
        }
    }

    pub fn missing(kind: ComponentKind, message: impl Into<Option<String>>) -> Self {
        Self {
            kind,
            name: kind.display_name().to_owned(),
            state: ComponentState::Missing,
            detected_path: None,
            message: message.into(),
        }
    }

    pub fn unsupported(kind: ComponentKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            name: kind.display_name().to_owned(),
            state: ComponentState::Unsupported,
            detected_path: None,
            message: Some(message.into()),
        }
    }

    pub fn is_installed(&self) -> bool {
        self.state == ComponentState::Installed
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InstallStep {
    pub component: ComponentKind,
    pub description: String,
    pub command: Option<CommandSpec>,
    pub requires_homebrew: bool,
}
