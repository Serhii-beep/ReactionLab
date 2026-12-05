#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneUpdate {
    pub camera_moved: bool,
    pub present: bool,
    pub animating: bool,
}
