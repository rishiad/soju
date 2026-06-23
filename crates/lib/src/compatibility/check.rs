use std::path::{Path, PathBuf};

use crate::command::find_command;
use crate::system::{homebrew_path, rosetta_installed};

use super::component::{ComponentKind, ComponentStatus};
use super::report::CompatibilityReport;

const GSTREAMER_FRAMEWORK: &str = "/Library/Frameworks/GStreamer.framework";

pub async fn check_compatibility() -> crate::error::Result<CompatibilityReport> {
    let components = vec![
        check_rosetta(),
        check_homebrew(),
        check_wine(),
        check_winetricks(),
        check_cabextract(),
        check_gstreamer(),
    ];

    Ok(CompatibilityReport::new(components))
}

fn check_rosetta() -> ComponentStatus {
    if std::env::consts::OS != "macos" {
        return ComponentStatus::unsupported(
            ComponentKind::Rosetta,
            "Rosetta 2 is only available on macOS",
        );
    }

    if rosetta_installed() {
        ComponentStatus::installed(
            ComponentKind::Rosetta,
            Some(PathBuf::from(
                "/Library/Apple/usr/libexec/oah/libRosettaRuntime",
            )),
        )
    } else {
        ComponentStatus::missing(
            ComponentKind::Rosetta,
            Some("required for x86_64 Wine on Apple Silicon".to_owned()),
        )
    }
}

fn check_homebrew() -> ComponentStatus {
    match homebrew_path() {
        Some(path) => ComponentStatus::installed(ComponentKind::Homebrew, Some(path)),
        None => ComponentStatus::missing(
            ComponentKind::Homebrew,
            Some("required to install Wine and helper tools in the MVP".to_owned()),
        ),
    }
}

fn check_wine() -> ComponentStatus {
    if let Some(path) = find_wine_binary() {
        ComponentStatus::installed(ComponentKind::Wine, Some(path))
    } else {
        ComponentStatus::missing(
            ComponentKind::Wine,
            Some("install the Gcenx/Homebrew wine-stable cask".to_owned()),
        )
    }
}

fn check_winetricks() -> ComponentStatus {
    match find_command("winetricks") {
        Some(path) => ComponentStatus::installed(ComponentKind::Winetricks, Some(path)),
        None => ComponentStatus::missing(
            ComponentKind::Winetricks,
            Some("used to install common Windows runtimes/fonts".to_owned()),
        ),
    }
}

fn check_cabextract() -> ComponentStatus {
    match find_command("cabextract") {
        Some(path) => ComponentStatus::installed(ComponentKind::Cabextract, Some(path)),
        None => ComponentStatus::missing(
            ComponentKind::Cabextract,
            Some("needed by winetricks for Microsoft cabinet archives".to_owned()),
        ),
    }
}

fn check_gstreamer() -> ComponentStatus {
    let framework = PathBuf::from(GSTREAMER_FRAMEWORK);
    if framework.exists() {
        ComponentStatus::installed(ComponentKind::GStreamer, Some(framework))
    } else {
        ComponentStatus::missing(
            ComponentKind::GStreamer,
            Some("Wine media support expects the GStreamer runtime framework".to_owned()),
        )
    }
}

fn find_wine_binary() -> Option<PathBuf> {
    find_command("wine64")
        .or_else(|| find_command("wine"))
        .or_else(|| first_existing(WINE_BINARY_CANDIDATES))
}

fn first_existing(candidates: &[&str]) -> Option<PathBuf> {
    candidates
        .iter()
        .map(PathBuf::from)
        .find(|path| Path::new(path).exists())
}

const WINE_BINARY_CANDIDATES: &[&str] = &[
    "/Applications/Wine Stable.app/Contents/Resources/wine/bin/wine64",
    "/Applications/Wine Stable.app/Contents/Resources/wine/bin/wine",
    "/Applications/Wine Devel.app/Contents/Resources/wine/bin/wine64",
    "/Applications/Wine Devel.app/Contents/Resources/wine/bin/wine",
    "/Applications/Wine Staging.app/Contents/Resources/wine/bin/wine64",
    "/Applications/Wine Staging.app/Contents/Resources/wine/bin/wine",
    "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine64",
    "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine",
];
