use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Stdio;

use tokio::process::Command;

use crate::error::{Error, Result};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
}

impl CommandSpec {
    pub fn new(
        program: impl Into<String>,
        args: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            env: BTreeMap::new(),
        }
    }

    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.insert(key.into(), value.into());
        self
    }

    pub fn display(&self) -> String {
        self.env
            .iter()
            .map(|(key, value)| format!("{}={}", shell_escape(key), shell_escape(value)))
            .chain(
                std::iter::once(self.program.as_str())
                    .chain(self.args.iter().map(String::as_str))
                    .map(shell_escape),
            )
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CommandOutput {
    pub status_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub fn find_command(name: &str) -> Option<PathBuf> {
    which::which(name).ok()
}

pub fn command_exists(name: &str) -> bool {
    find_command(name).is_some()
}

pub async fn capture(spec: &CommandSpec) -> Result<CommandOutput> {
    let output = Command::new(&spec.program)
        .args(&spec.args)
        .envs(&spec.env)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await?;

    let result = CommandOutput {
        status_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    };

    if output.status.success() {
        Ok(result)
    } else {
        Err(Error::CommandFailed {
            program: spec.display(),
            code: result.status_code,
            stderr: result.stderr,
        })
    }
}

pub async fn run(spec: &CommandSpec) -> Result<CommandOutput> {
    tracing::info!(command = %spec.display(), "running command");
    capture(spec).await
}

fn shell_escape(value: &str) -> String {
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '.' | '_' | '-' | ':' | '='))
    {
        value.to_owned()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}
