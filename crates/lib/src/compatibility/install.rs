use crate::command::run;
use crate::config::InstallOptions;
use crate::error::Result;
use crate::system::homebrew_path;

use super::check::check_compatibility;
use super::component::{ComponentKind, InstallStep};
use super::plan::{build_install_plan, InstallPlan};
use super::report::CompatibilityReport;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InstallReport {
    pub dry_run: bool,
    pub before: CompatibilityReport,
    pub plan: InstallPlan,
    pub results: Vec<InstallStepResult>,
    pub after: Option<CompatibilityReport>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InstallStepResult {
    pub component: ComponentKind,
    pub command: Option<String>,
    pub outcome: InstallOutcome,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallOutcome {
    Planned,
    Succeeded,
    Failed,
    Skipped,
    ManualActionRequired,
}

pub async fn install_compatibility(options: InstallOptions) -> Result<InstallReport> {
    let before = check_compatibility().await?;
    let plan = build_install_plan(&before);

    let mut results = Vec::new();

    for step in &plan.steps {
        if options.dry_run {
            results.push(planned(step));
            continue;
        }

        if step.component == ComponentKind::Rosetta && !options.install_rosetta {
            results.push(skipped(step, "Rosetta installation disabled by options"));
            continue;
        }

        if step.requires_homebrew && !options.install_homebrew_components {
            results.push(skipped(
                step,
                "Homebrew component installation disabled by options",
            ));
            continue;
        }

        if step.requires_homebrew && homebrew_path().is_none() {
            results.push(skipped(step, "Homebrew is not installed yet"));
            continue;
        }

        let Some(command) = &step.command else {
            results.push(InstallStepResult {
                component: step.component,
                command: None,
                outcome: InstallOutcome::ManualActionRequired,
                stdout: None,
                stderr: Some(step.description.clone()),
            });
            continue;
        };

        match run(command).await {
            Ok(output) => results.push(InstallStepResult {
                component: step.component,
                command: Some(command.display()),
                outcome: InstallOutcome::Succeeded,
                stdout: Some(output.stdout),
                stderr: Some(output.stderr),
            }),
            Err(error) => results.push(InstallStepResult {
                component: step.component,
                command: Some(command.display()),
                outcome: InstallOutcome::Failed,
                stdout: None,
                stderr: Some(error.to_string()),
            }),
        }
    }

    let after = if options.dry_run {
        None
    } else {
        Some(check_compatibility().await?)
    };

    Ok(InstallReport {
        dry_run: options.dry_run,
        before,
        plan,
        results,
        after,
    })
}

fn planned(step: &InstallStep) -> InstallStepResult {
    InstallStepResult {
        component: step.component,
        command: step.command.as_ref().map(|command| command.display()),
        outcome: InstallOutcome::Planned,
        stdout: None,
        stderr: None,
    }
}

fn skipped(step: &InstallStep, reason: impl Into<String>) -> InstallStepResult {
    InstallStepResult {
        component: step.component,
        command: step.command.as_ref().map(|command| command.display()),
        outcome: InstallOutcome::Skipped,
        stdout: None,
        stderr: Some(reason.into()),
    }
}
