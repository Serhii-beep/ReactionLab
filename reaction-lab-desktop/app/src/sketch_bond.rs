use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub(crate) struct SketchBond {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) order: u8,
}
