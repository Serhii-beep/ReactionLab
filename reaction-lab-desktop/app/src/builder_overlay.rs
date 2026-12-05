use crate::charge_badge::ChargeBadge;
use crate::ring_placement::RingPlacement;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BuilderOverlay {
    pub(crate) selection: Option<RingPlacement>,
    pub(crate) anchor: Option<RingPlacement>,
    pub(crate) hover: Option<RingPlacement>,
    pub(crate) charges: Vec<ChargeBadge>,
}
