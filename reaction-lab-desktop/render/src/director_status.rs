#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectorStatus {
    Idle,
    Playing,
    Paused,
    Finished,
}
