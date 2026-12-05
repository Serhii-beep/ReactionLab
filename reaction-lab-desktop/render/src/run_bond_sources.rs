use crate::atom_pair::AtomPair;
use crate::bench_layout::BenchLayout;
use crate::bond_changes::BondChanges;

#[derive(Clone, Copy)]
pub(crate) struct RunBondSources<'a> {
    pub(crate) bond_changes: &'a BondChanges,
    pub(crate) atom_pairs: &'a [AtomPair],
    pub(crate) reactant_index_by_atom: &'a [Option<usize>],
    pub(crate) product_index_by_atom: &'a [Option<usize>],
    pub(crate) before: &'a BenchLayout,
    pub(crate) after: &'a BenchLayout,
}
