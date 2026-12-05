use crate::ion_count::IonCount;
use crate::ion_role::IonRole;
use crate::ion_species::IonSpecies;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IonicFormula {
    pub(crate) cations: Vec<IonCount>,
    pub(crate) anions: Vec<IonCount>,
}

impl IonicFormula {
    pub(crate) fn parse(formula: &str) -> Option<Self> {
        let written = Self::written_ions(formula)?;
        let cations: Vec<(&'static IonSpecies, u32)> =
            written.iter().copied().filter(|(species, _)| species.role == IonRole::Cation).collect();
        let anions: Vec<(&'static IonSpecies, u32)> =
            written.iter().copied().filter(|(species, _)| species.role == IonRole::Anion).collect();

        if cations.is_empty() || anions.is_empty() {
            return None;
        }

        Self::balanced(&cations, &anions)
    }

    fn written_ions(formula: &str) -> Option<Vec<(&'static IonSpecies, u32)>> {
        let mut written = Vec::new();
        let mut rest = formula;

        while !rest.is_empty() {
            let (species, after) =
                if rest.starts_with('(') { Self::bracketed_ion(rest)? } else { Self::plain_ion(rest)? };
            let digits_length = after.bytes().take_while(u8::is_ascii_digit).count();
            let count = if digits_length == 0 { 1 } else { after[..digits_length].parse().ok()? };

            written.push((species, count));
            rest = &after[digits_length..];
        }

        Some(written)
    }

    fn bracketed_ion(text: &str) -> Option<(&'static IonSpecies, &str)> {
        let close = text.find(')')?;
        let species = IonSpecies::table().iter().find(|species| species.token == &text[1..close])?;

        Some((species, &text[close + 1..]))
    }

    fn plain_ion(text: &str) -> Option<(&'static IonSpecies, &str)> {
        let mut longest_first: Vec<&'static IonSpecies> = IonSpecies::table().iter().collect();

        longest_first.sort_by_key(|species| std::cmp::Reverse(species.token.len()));

        let species = longest_first.into_iter().find(|species| text.starts_with(species.token))?;

        Some((species, &text[species.token.len()..]))
    }

    fn balanced(cations: &[(&'static IonSpecies, u32)], anions: &[(&'static IonSpecies, u32)]) -> Option<Self> {
        let charged = |(species, count): &(&'static IonSpecies, u32)| IonCount {
            species,
            charge: species.first_charge(),
            count: *count,
        };
        let anion_counts: Vec<IonCount> = anions.iter().map(charged).collect();
        let negative = Self::total_charge(&anion_counts);
        let fixed: Vec<IonCount> =
            cations.iter().filter(|(species, _)| species.radius_angstrom_by_charge.len() == 1).map(charged).collect();
        let variable_index = cations.iter().position(|(species, _)| species.radius_angstrom_by_charge.len() > 1);
        let variable_count = cations.iter().filter(|(species, _)| species.radius_angstrom_by_charge.len() > 1).count();

        let Some(variable_index) = variable_index else {
            return (Self::total_charge(&fixed) == negative).then_some(Self { cations: fixed, anions: anion_counts });
        };
        let (variable_species, variable_ions) = cations[variable_index];
        let charge = (negative - Self::total_charge(&fixed)) / f64::from(variable_ions);
        let known = variable_species.radius_angstrom_by_charge.iter().any(|(known, _)| f64::from(*known) == charge);

        if variable_count > 1 || !known {
            return None;
        }

        let cations = cations
            .iter()
            .enumerate()
            .map(|(index, ion)| {
                if index == variable_index { IonCount { charge: charge as i32, ..charged(ion) } } else { charged(ion) }
            })
            .collect();

        Some(Self { cations, anions: anion_counts })
    }

    fn total_charge(ions: &[IonCount]) -> f64 {
        ions.iter().fold(0.0, |sum, ion| sum + f64::from(ion.charge) * f64::from(ion.count))
    }
}
