use velopack::locator::VelopackLocatorConfig;

pub(crate) struct UpdateLocator;

impl UpdateLocator {
    #[cfg(target_os = "linux")]
    const PACKAGES_FOLDER: &str = "packages";
    #[cfg(target_os = "linux")]
    const MANIFEST_FILE: &str = "sq.version";
    #[cfg(target_os = "linux")]
    const PRIVATE_MODE: u32 = 0o700;

    #[cfg(target_os = "linux")]
    pub(crate) fn config() -> Option<VelopackLocatorConfig> {
        use std::fs::DirBuilder;
        use std::os::unix::fs::DirBuilderExt;

        use velopack::locator::{self, LocationContext};

        use crate::app_directories::AppDirectories;

        let located = locator::auto_locate_app_manifest(LocationContext::FromCurrentExe).ok()?;
        let packages = AppDirectories::cache()?.join(Self::PACKAGES_FOLDER);

        DirBuilder::new().recursive(true).mode(Self::PRIVATE_MODE).create(&packages).ok()?;

        Some(VelopackLocatorConfig {
            RootAppDir: located.get_appimage_path(),
            UpdateExePath: located.get_update_path(),
            PackagesDir: packages,
            ManifestPath: located.get_current_bin_dir().join(Self::MANIFEST_FILE),
            CurrentBinaryDir: located.get_current_bin_dir(),
            IsPortable: true,
        })
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn config() -> Option<VelopackLocatorConfig> {
        None
    }
}
