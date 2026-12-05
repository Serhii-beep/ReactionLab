use std::env;
use std::path::PathBuf;

pub(crate) struct EngineLibrary;

impl EngineLibrary {
    const PATH_VARIABLE: &str = "REACTIONLAB_CHEMISTRY_LIBRARY";
    #[cfg(target_os = "windows")]
    const FILE_NAME: &str = "ReactionLab.Chemistry.Native.dll";
    #[cfg(target_os = "macos")]
    const FILE_NAME: &str = "ReactionLab.Chemistry.Native.dylib";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    const FILE_NAME: &str = "ReactionLab.Chemistry.Native.so";

    pub(crate) fn path() -> Option<PathBuf> {
        if let Some(configured) = env::var_os(Self::PATH_VARIABLE).filter(|path| !path.is_empty()) {
            return Some(PathBuf::from(configured));
        }

        env::current_exe().ok()?.parent().map(|folder| folder.join(Self::FILE_NAME))
    }
}
