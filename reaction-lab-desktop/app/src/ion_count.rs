use crate::ion_species::IonSpecies;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct IonCount {
    pub(crate) species: &'static IonSpecies,
    pub(crate) charge: i32,
    pub(crate) count: u32,
}

impl IonCount {
    pub(crate) fn radius_angstrom(&self) -> f64 {
        self.species.radius_for(self.charge).unwrap_or(0.0)
    }

    pub(crate) fn total_count(ions: &[Self]) -> u32 {
        ions.iter().map(|ion| ion.count).sum()
    }

    pub(crate) fn mean_radius(ions: &[Self]) -> f64 {
        ions.iter().fold(0.0, |sum, ion| sum + ion.radius_angstrom() * f64::from(ion.count))
            / f64::from(Self::total_count(ions))
    }
}
