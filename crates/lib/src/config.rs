#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct InstallOptions {
    pub dry_run: bool,
    pub install_rosetta: bool,
    pub install_homebrew_components: bool,
}

impl Default for InstallOptions {
    fn default() -> Self {
        Self {
            dry_run: false,
            install_rosetta: true,
            install_homebrew_components: true,
        }
    }
}
