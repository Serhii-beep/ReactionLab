use std::ops::Range;

use crate::unit_extent::UnitExtent;

pub(crate) struct PlacementGroup {
    pub(crate) extent: UnitExtent,
    pub(crate) units: Range<usize>,
}
