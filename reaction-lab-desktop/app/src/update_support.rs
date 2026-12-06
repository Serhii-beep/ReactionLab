use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

use uuid::Uuid;
use velopack::locator::{self, LocationContext, VelopackLocator};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UpdateSupport {
    Updatable,
    Managed,
    NotInstalled,
}

impl UpdateSupport {
    pub(crate) fn of_install() -> Self {
        let Ok(locator) = locator::auto_locate_app_manifest(LocationContext::FromCurrentExe) else {
            return Self::NotInstalled;
        };

        match Self::install_folder(&locator) {
            Some(folder) if Self::writable(&folder) => Self::Updatable,
            _ => Self::Managed,
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn install_folder(locator: &VelopackLocator) -> Option<PathBuf> {
        Some(locator.get_root_dir())
    }

    #[cfg(target_os = "linux")]
    fn install_folder(locator: &VelopackLocator) -> Option<PathBuf> {
        locator.get_appimage_path().parent().map(Path::to_path_buf)
    }

    fn writable(folder: &Path) -> bool {
        let probe = folder.join(format!("{}.tmp", Uuid::new_v4()));
        let created = OpenOptions::new().write(true).create_new(true).open(&probe).is_ok();

        if created {
            drop(fs::remove_file(&probe));
        }

        created
    }
}
