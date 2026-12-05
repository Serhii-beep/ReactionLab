use std::env;
use std::path::PathBuf;

pub(crate) struct AppDirectories;

impl AppDirectories {
    const APP_FOLDER: &str = "ReactionLab";
    const CACHE_FOLDER: &str = "Cache";

    pub(crate) fn settings() -> Option<PathBuf> {
        let base = if cfg!(target_os = "windows") {
            env::var_os("APPDATA").map(PathBuf::from)
        } else if cfg!(target_os = "macos") {
            env::var_os("HOME").map(|home| PathBuf::from(home).join("Library").join("Application Support"))
        } else {
            env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        };

        base.map(|base| base.join(Self::APP_FOLDER))
    }

    pub(crate) fn cache() -> Option<PathBuf> {
        if cfg!(target_os = "windows") {
            return env::var_os("LOCALAPPDATA")
                .map(|local| PathBuf::from(local).join(Self::APP_FOLDER).join(Self::CACHE_FOLDER));
        }

        let base = if cfg!(target_os = "macos") {
            env::var_os("HOME").map(|home| PathBuf::from(home).join("Library").join("Caches"))
        } else {
            env::var_os("XDG_CACHE_HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        };

        base.map(|base| base.join(Self::APP_FOLDER))
    }
}
