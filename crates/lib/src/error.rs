use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("failed to parse TOML: {0}")]
    TomlDeserialize(#[from] toml::de::Error),

    #[error("failed to serialize TOML: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("failed to format timestamp: {0}")]
    TimeFormat(#[from] time::error::Format),

    #[error("failed to parse timestamp: {0}")]
    TimeParse(#[from] time::error::Parse),

    #[error("command `{program}` failed with exit code {code:?}: {stderr}")]
    CommandFailed {
        program: String,
        code: Option<i32>,
        stderr: String,
    },

    #[error("required command `{0}` was not found")]
    CommandNotFound(String),

    #[error("unsupported operating system: {0}")]
    UnsupportedOperatingSystem(String),

    #[error("Homebrew is required before installing `{component}`. Install Homebrew first: https://brew.sh")]
    HomebrewRequired { component: String },

    #[error("component `{0}` does not have an automatic installer")]
    NoAutomaticInstaller(String),

    #[error("could not resolve application directories")]
    MissingApplicationDirectories,

    #[error("expected path does not exist: {0}")]
    MissingPath(PathBuf),

    #[error("compatibility layer is not ready; missing components: {0}")]
    CompatibilityNotReady(String),

    #[error("component `{0}` is missing a detected path")]
    MissingComponentPath(String),

    #[error("bottle `{0}` was not found")]
    BottleNotFound(String),
}

pub type Result<T> = std::result::Result<T, Error>;
