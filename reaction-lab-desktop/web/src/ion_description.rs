use reaction_lab_render::IonMembership;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct IonDescription {
    index: usize,
    charge: i32,
}

impl From<IonDescription> for IonMembership {
    fn from(ion: IonDescription) -> Self {
        Self { index: ion.index, charge: ion.charge }
    }
}
