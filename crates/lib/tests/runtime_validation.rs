use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use soju::{check_compatibility, CompatibilityReport, ComponentKind};
use tokio::process::Command;
use tokio::time::timeout;

const COMMAND_TIMEOUT: Duration = Duration::from_secs(120);

#[tokio::test]
#[ignore = "requires installed macOS compatibility tools and initializes a temporary Wine prefix"]
async fn validates_installed_compatibility_runtime() {
    if std::env::consts::OS != "macos" {
        eprintln!("skipping runtime validation on non-macOS host");
        return;
    }

    let report = check_compatibility()
        .await
        .expect("compatibility check should run");
    assert_ready(&report);

    let wine = component_path(&report, ComponentKind::Wine);
    let winetricks = component_path(&report, ComponentKind::Winetricks);
    let cabextract = component_path(&report, ComponentKind::Cabextract);

    run(&wine, ["--version"], []).await;
    run(&winetricks, ["--version"], []).await;
    run(&cabextract, ["--version"], []).await;

    let prefix = TempPrefix::create();
    run(
        &wine,
        ["wineboot", "--init"],
        [
            ("WINEPREFIX", prefix.path()),
            ("WINEDEBUG", Path::new("-all")),
        ],
    )
    .await;

    assert!(
        prefix.path().join("system.reg").is_file(),
        "wineboot should create system.reg in the prefix"
    );
    assert!(
        prefix.path().join("user.reg").is_file(),
        "wineboot should create user.reg in the prefix"
    );
    assert!(
        prefix.path().join("drive_c/windows").is_dir(),
        "wineboot should create a drive_c/windows directory"
    );

    if let Some(wineserver) = sibling_wineserver(&wine) {
        run_best_effort(&wineserver, ["-k"], [("WINEPREFIX", prefix.path())]).await;
    }
}

fn assert_ready(report: &CompatibilityReport) {
    assert!(
        report.ready,
        "compatibility layer is not ready: {:#?}",
        report.components
    );
}

fn component_path(report: &CompatibilityReport, kind: ComponentKind) -> PathBuf {
    report
        .components
        .iter()
        .find(|component| component.kind == kind)
        .and_then(|component| component.detected_path.clone())
        .unwrap_or_else(|| panic!("missing detected path for {kind:?}"))
}

async fn run<const N: usize, const M: usize>(
    program: &Path,
    args: [&str; N],
    env: [(&str, &Path); M],
) {
    let mut command = Command::new(program);
    command.args(args);
    for (key, value) in env {
        command.env(key, value);
    }

    let output = timeout(COMMAND_TIMEOUT, command.output())
        .await
        .unwrap_or_else(|_| panic!("command timed out: {}", program.display()))
        .unwrap_or_else(|error| panic!("failed to spawn {}: {error}", program.display()));

    assert!(
        output.status.success(),
        "command failed: {}\nstatus: {:?}\nstdout:\n{}\nstderr:\n{}",
        program.display(),
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

async fn run_best_effort<const N: usize, const M: usize>(
    program: &Path,
    args: [&str; N],
    env: [(&str, &Path); M],
) {
    let mut command = Command::new(program);
    command.args(args);
    for (key, value) in env {
        command.env(key, value);
    }

    let Ok(Ok(output)) = timeout(COMMAND_TIMEOUT, command.output()).await else {
        return;
    };

    if !output.status.success() {
        eprintln!(
            "best-effort command failed: {}\nstatus: {:?}\nstderr:\n{}",
            program.display(),
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn sibling_wineserver(wine: &Path) -> Option<PathBuf> {
    wine.parent()
        .map(|parent| parent.join("wineserver"))
        .filter(|path| path.is_file())
}

struct TempPrefix {
    path: PathBuf,
}

impl TempPrefix {
    fn create() -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "soju-runtime-validation-{}-{timestamp}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path)
            .unwrap_or_else(|error| panic!("failed to create {}: {error}", path.display()));
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempPrefix {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.path) {
            eprintln!(
                "failed to remove temporary Wine prefix {}: {error}",
                self.path.display()
            );
        }
    }
}
