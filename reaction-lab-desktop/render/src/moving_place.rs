#[derive(Clone, Copy, Debug)]
pub(crate) enum MovingPlace {
    UnitCenter(usize),
    Atom(usize),
    BondSide(usize),
}
