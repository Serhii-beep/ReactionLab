use glam::DVec3;

pub(crate) struct PosedPoints {
    pub(crate) reactants: Vec<Option<DVec3>>,
    pub(crate) products: Vec<Option<DVec3>>,
}

impl PosedPoints {
    pub(crate) fn reactant(&self, atom: usize) -> DVec3 {
        self.reactants[atom].unwrap_or(DVec3::ZERO)
    }

    pub(crate) fn product(&self, atom: usize) -> DVec3 {
        self.products[atom].unwrap_or(DVec3::ZERO)
    }
}
