use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::model::{Bottle, BottleArchitecture, SyncMode};
use super::repository::load_bottle;
use crate::command::{run, CommandOutput, CommandSpec};
use crate::error::{Error, Result};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RunBottleOptions {
    pub bottle: String,
    pub program: String,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LaunchEnvironment {
    pub wine_path: PathBuf,
    pub variables: BTreeMap<String, String>,
}

pub fn build_launch_environment(bottle: &Bottle) -> Result<LaunchEnvironment> {
    let wine_path = bottle.runtime.path.clone().ok_or_else(|| {
        Error::MissingComponentPath(format!("Wine runtime for `{}`", bottle.name))
    })?;

    if !wine_path.exists() {
        return Err(Error::MissingPath(wine_path));
    }

    let mut variables = bottle.settings.environment.clone();
    apply_sync_environment(bottle.settings.sync, &mut variables);

    variables.insert(
        "WINEPREFIX".to_owned(),
        bottle.prefix_path.to_string_lossy().into_owned(),
    );
    variables.insert(
        "WINEARCH".to_owned(),
        match bottle.settings.architecture {
            BottleArchitecture::Win64 => "win64".to_owned(),
        },
    );

    Ok(LaunchEnvironment {
        wine_path,
        variables,
    })
}

pub fn build_run_command(bottle: &Bottle, program: &str, args: &[String]) -> Result<CommandSpec> {
    let environment = build_launch_environment(bottle)?;
    let mut wine_args = vec!["start".to_owned()];

    if is_unix_path(program) {
        wine_args.push("/unix".to_owned());
    }

    wine_args.push(program.to_owned());
    wine_args.extend(args.iter().cloned());

    let mut command = CommandSpec::new(environment.wine_path.to_string_lossy(), wine_args);
    for (key, value) in environment.variables {
        command = command.env(key, value);
    }
    Ok(command)
}

pub async fn run_bottle_program(options: RunBottleOptions) -> Result<CommandOutput> {
    let bottle = load_bottle(&options.bottle)?;
    let command = build_run_command(&bottle, &options.program, &options.args)?;
    run(&command).await
}

pub fn bottle_shellenv(id_or_name: &str) -> Result<String> {
    let bottle = load_bottle(id_or_name)?;
    bottle_shellenv_for(&bottle)
}

pub fn bottle_shellenv_for(bottle: &Bottle) -> Result<String> {
    let environment = build_launch_environment(bottle)?;
    let wine = environment.wine_path.to_string_lossy().into_owned();
    let wine_bin = environment
        .wine_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));

    let mut lines = Vec::new();
    lines.push(format!(
        "export PATH={}:\"$PATH\"",
        shell_quote(&wine_bin.to_string_lossy())
    ));
    lines.push(format!("export WINE={}", shell_quote(&wine)));

    for (key, value) in environment.variables {
        lines.push(format!("export {}={}", key, shell_quote(&value)));
    }

    for (alias, command) in wine_aliases(&wine) {
        lines.push(format!("alias {}={}", alias, shell_quote(&command)));
    }

    Ok(lines.join("\n"))
}

fn apply_sync_environment(sync: SyncMode, variables: &mut BTreeMap<String, String>) {
    match sync {
        SyncMode::None => {}
        SyncMode::Esync => {
            variables.insert("WINEESYNC".to_owned(), "1".to_owned());
        }
        SyncMode::Msync => {
            variables.insert("WINEMSYNC".to_owned(), "1".to_owned());
            // Match Whisky/CrossOver-style behavior for components that key off WINEESYNC.
            variables.insert("WINEESYNC".to_owned(), "1".to_owned());
        }
    }
}

fn wine_aliases(wine: &str) -> Vec<(&'static str, String)> {
    [
        ("wine", ""),
        ("wine64", ""),
        ("winecfg", "winecfg"),
        ("msiexec", "msiexec"),
        ("regedit", "regedit"),
        ("regsvr32", "regsvr32"),
        ("wineboot", "wineboot"),
        ("wineconsole", "wineconsole"),
        ("winedbg", "winedbg"),
        ("winefile", "winefile"),
        ("winepath", "winepath"),
    ]
    .into_iter()
    .map(|(alias, subcommand)| {
        if subcommand.is_empty() {
            (alias, wine.to_owned())
        } else {
            (alias, format!("{} {}", wine, subcommand))
        }
    })
    .collect()
}

fn is_unix_path(program: &str) -> bool {
    program.starts_with('/') || program.starts_with("./") || program.starts_with("../")
}

fn shell_quote(value: &str) -> String {
    if value.is_empty() {
        "''".to_owned()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::{is_unix_path, shell_quote};

    #[test]
    fn detects_unix_paths() {
        assert!(is_unix_path("/Users/me/setup.exe"));
        assert!(is_unix_path("./setup.exe"));
        assert!(is_unix_path("../setup.exe"));
        assert!(!is_unix_path("C:/Program Files/App/app.exe"));
    }

    #[test]
    fn quotes_shell_values() {
        assert_eq!(shell_quote("simple"), "'simple'");
        assert_eq!(shell_quote("it's"), "'it'\\''s'");
        assert_eq!(shell_quote(""), "''");
    }
}
