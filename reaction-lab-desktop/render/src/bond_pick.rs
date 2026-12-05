#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BondPick {
    pub unit_id: String,
    pub from_index: usize,
    pub to_index: usize,
}
