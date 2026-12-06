use std::env;
use std::path::PathBuf;

pub(crate) struct ThirdPartyNotices;

impl ThirdPartyNotices {
    const FILE_NAME: &str = "THIRD-PARTY-NOTICES.txt";

    pub(crate) fn path() -> Option<PathBuf> {
        env::current_exe().ok()?.parent().map(|folder| folder.join(Self::FILE_NAME)).filter(|notices| notices.is_file())
    }
}
