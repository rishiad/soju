use super::component::{ComponentState, ComponentStatus};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompatibilityReport {
    pub components: Vec<ComponentStatus>,
    pub ready: bool,
}

impl CompatibilityReport {
    pub fn new(components: Vec<ComponentStatus>) -> Self {
        let ready = components
            .iter()
            .all(|component| component.state == ComponentState::Installed);

        Self { components, ready }
    }

    pub fn missing_components(&self) -> impl Iterator<Item = &ComponentStatus> {
        self.components
            .iter()
            .filter(|component| component.state == ComponentState::Missing)
    }
}
