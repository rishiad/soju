use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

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
}

pub type Result<T> = std::result::Result<T, Error>;
