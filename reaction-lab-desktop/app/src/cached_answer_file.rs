use std::path::PathBuf;
use std::time::SystemTime;

pub(crate) struct CachedAnswerFile {
    pub(crate) path: PathBuf,
    pub(crate) bytes: u64,
    pub(crate) modified: SystemTime,
}
