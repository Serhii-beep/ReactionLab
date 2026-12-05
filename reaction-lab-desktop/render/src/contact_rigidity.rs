use crate::molecule_side::MoleculeSide;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ContactRigidity {
    pub(crate) grouping: MoleculeSide,
    pub(crate) whole_molecule_share: f64,
}
