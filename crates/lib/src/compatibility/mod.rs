mod check;
mod component;
mod install;
mod plan;
mod report;

pub use check::check_compatibility;
pub use component::{ComponentKind, ComponentState, ComponentStatus, InstallStep};
pub use install::{install_compatibility, InstallOutcome, InstallReport, InstallStepResult};
pub use plan::{build_install_plan, InstallPlan};
pub use report::CompatibilityReport;
