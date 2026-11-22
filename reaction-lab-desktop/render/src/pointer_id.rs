#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PointerId {
    Mouse,
    Finger(u64),
}
