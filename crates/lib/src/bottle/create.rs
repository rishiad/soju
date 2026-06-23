use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::id::BottleId;
use super::model::{
    Bottle, BottleSettings, RuntimeKind, RuntimeSelection, SyncMode, WindowsVersion,
};
use super::repository::save_bottle;
use super::state::{load_state, save_state, BottleEntry};
use super::time_format;
use crate::command::{capture, run, CommandSpec};
use crate::compatibility::{check_compatibility, CompatibilityReport, ComponentKind};
use crate::error::{Error, Result};
use crate::paths::AppPaths;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateBottleOptions {
    pub name: String,
    pub windows_version: WindowsVersion,
    pub sync: SyncMode,
    pub runtime_path: Option<PathBuf>,
    pub bottle_root: Option<PathBuf>,
    pub environment: BTreeMap<String, String>,
}

impl CreateBottleOptions {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            windows_version: WindowsVersion::Win10,
            sync: SyncMode::Msync,
            runtime_path: None,
            bottle_root: None,
            environment: BTreeMap::new(),
        }
    }
}

pub async fn create_bottle(options: CreateBottleOptions) -> Result<Bottle> {
    let paths = AppPaths::resolve()?;
    let compatibility = check_compatibility().await?;
    ensure_compatibility_ready(&compatibility)?;

    let wine_path = resolve_wine_path(&compatibility, options.runtime_path.as_deref())?;
    let wine_version = wine_version(&wine_path).await.ok();

    let id = BottleId::new(&options.name);
    let bottle_root = options
        .bottle_root
        .clone()
        .unwrap_or(paths.bottles_dir.clone());
    let bottle_path = bottle_root.join(id.as_str());
    let prefix_path = bottle_path.join("prefix");
    let logs_path = bottle_path.join("logs");

    std::fs::create_dir_all(&prefix_path)?;
    std::fs::create_dir_all(&logs_path)?;

    let default_settings = BottleSettings::default();
    let mut environment = default_settings.environment;
    environment.extend(options.environment);
    let settings = BottleSettings {
        windows_version: options.windows_version,
        sync: options.sync,
        architecture: default_settings.architecture,
        environment,
    };

    if let Err(error) = initialize_prefix(&wine_path, &prefix_path, &settings).await {
        cleanup_failed_bottle(&bottle_path);
        return Err(error);
    }

    if let Err(error) =
        set_windows_version(&wine_path, &prefix_path, settings.windows_version).await
    {
        cleanup_failed_bottle(&bottle_path);
        return Err(error);
    }

    let now = time_format::now();
    let bottle = Bottle {
        id: id.clone(),
        name: options.name,
        path: bottle_path,
        prefix_path,
        created_at: now,
        updated_at: now,
        runtime: RuntimeSelection {
            kind: RuntimeKind::System,
            path: Some(wine_path),
            version: wine_version,
        },
        settings,
    };

    save_bottle(&bottle)?;

    let mut state = load_state(&paths)?;
    state.bottles.push(BottleEntry {
        id: bottle.id.clone(),
        name: bottle.name.clone(),
        path: bottle.path.clone(),
        created_at: bottle.created_at,
        updated_at: bottle.updated_at,
    });
    save_state(&paths, &state)?;

    Ok(bottle)
}

fn ensure_compatibility_ready(report: &CompatibilityReport) -> Result<()> {
    if report.ready {
        return Ok(());
    }

    let missing = report
        .missing_components()
        .map(|component| component.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    Err(Error::CompatibilityNotReady(missing))
}

fn resolve_wine_path(report: &CompatibilityReport, runtime_path: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = runtime_path {
        if !path.exists() {
            return Err(Error::MissingPath(path.to_path_buf()));
        }
        return Ok(path.to_path_buf());
    }

    component_path(report, ComponentKind::Wine)
}

fn component_path(report: &CompatibilityReport, kind: ComponentKind) -> Result<PathBuf> {
    report
        .components
        .iter()
        .find(|component| component.kind == kind)
        .and_then(|component| component.detected_path.clone())
        .ok_or_else(|| Error::MissingComponentPath(kind.display_name().to_owned()))
}

async fn wine_version(wine_path: &Path) -> Result<String> {
    let output = capture(&CommandSpec::new(
        wine_path.to_string_lossy(),
        ["--version"],
    ))
    .await?;
    Ok(output.stdout)
}

async fn initialize_prefix(
    wine_path: &Path,
    prefix_path: &Path,
    settings: &BottleSettings,
) -> Result<()> {
    let command = wine_command(wine_path, prefix_path, settings, ["wineboot", "--init"]);
    run(&command).await?;
    Ok(())
}

async fn set_windows_version(
    wine_path: &Path,
    prefix_path: &Path,
    windows_version: WindowsVersion,
) -> Result<()> {
    let settings = BottleSettings::default();
    let command = wine_command(
        wine_path,
        prefix_path,
        &settings,
        ["winecfg", "-v", windows_version.as_str()],
    );
    run(&command).await?;
    Ok(())
}

fn wine_command<const N: usize>(
    wine_path: &Path,
    prefix_path: &Path,
    settings: &BottleSettings,
    args: [&str; N],
) -> CommandSpec {
    let mut command = CommandSpec::new(wine_path.to_string_lossy(), args);
    for (key, value) in &settings.environment {
        command = command.env(key.as_str(), value.as_str());
    }
    command
        .env("WINEPREFIX", prefix_path.to_string_lossy())
        .env("WINEARCH", "win64")
}

fn cleanup_failed_bottle(path: &Path) {
    if let Err(error) = std::fs::remove_dir_all(path) {
        tracing::warn!(path = %path.display(), %error, "failed to clean up incomplete bottle");
    }
}
