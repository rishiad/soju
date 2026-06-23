use super::component::{ComponentKind, InstallStep};
use super::report::CompatibilityReport;
use crate::command::CommandSpec;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InstallPlan {
    pub steps: Vec<InstallStep>,
}

impl InstallPlan {
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

pub fn build_install_plan(report: &CompatibilityReport) -> InstallPlan {
    let steps = report
        .missing_components()
        .filter_map(|component| install_step(component.kind))
        .collect();

    InstallPlan { steps }
}

fn install_step(component: ComponentKind) -> Option<InstallStep> {
    match component {
        ComponentKind::Rosetta => Some(InstallStep {
            component,
            description: "Install Rosetta 2 for x86_64 Wine support".to_owned(),
            command: Some(CommandSpec::new(
                "/usr/sbin/softwareupdate",
                ["--install-rosetta", "--agree-to-license"],
            )),
            requires_homebrew: false,
        }),
        ComponentKind::Homebrew => Some(InstallStep {
            component,
            description: "Install Homebrew from https://brew.sh, then rerun Soju".to_owned(),
            command: None,
            requires_homebrew: false,
        }),
        ComponentKind::Wine => Some(InstallStep {
            component,
            description: "Install Wine Stable using Homebrew".to_owned(),
            command: Some(CommandSpec::new(
                "brew",
                ["install", "--cask", "wine-stable"],
            )),
            requires_homebrew: true,
        }),
        ComponentKind::Winetricks => Some(InstallStep {
            component,
            description: "Install winetricks using Homebrew".to_owned(),
            command: Some(CommandSpec::new("brew", ["install", "winetricks"])),
            requires_homebrew: true,
        }),
        ComponentKind::Cabextract => Some(InstallStep {
            component,
            description: "Install cabextract using Homebrew".to_owned(),
            command: Some(CommandSpec::new("brew", ["install", "cabextract"])),
            requires_homebrew: true,
        }),
        ComponentKind::GStreamer => Some(InstallStep {
            component,
            description: "Install GStreamer runtime using Homebrew".to_owned(),
            command: Some(CommandSpec::new(
                "brew",
                ["install", "--cask", "gstreamer-runtime"],
            )),
            requires_homebrew: true,
        }),
    }
}
