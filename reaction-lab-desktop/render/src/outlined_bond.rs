use crate::bench_layout::BenchLayout;
use crate::bond_piece::BondPiece;

pub(crate) struct OutlinedBond {
    pub(crate) unit_index: usize,
    pub(crate) pieces: Vec<BondPiece>,
}

impl OutlinedBond {
    pub(crate) fn all_of(layout: &BenchLayout) -> Vec<Self> {
        layout
            .bonds
            .iter()
            .filter(|bond| layout.atoms[bond.from].unit_index == layout.atoms[bond.to].unit_index)
            .map(|bond| Self {
                unit_index: layout.atoms[bond.from].unit_index,
                pieces: BondPiece::outlined_of(bond, &layout.atoms),
            })
            .collect()
    }
}
