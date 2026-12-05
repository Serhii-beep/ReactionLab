use std::collections::HashMap;

use reaction_lab_render::{EnergyLedger, GasLook, GasPlan, ParticlePlan, PrecipitatePlan};

use crate::hill_formula::HillFormula;
use crate::matter_state::MatterState;
use crate::participant_role::ParticipantRole;
use crate::reaction_energetics_of::ReactionEnergeticsOf;
use crate::reaction_participant::ReactionParticipant;
use crate::reaction_summary::ReactionSummary;
use crate::solid_colors::SolidColors;
use crate::substance_detail::SubstanceDetail;
use crate::substance_kind::SubstanceKind;

pub(crate) struct GasPlans;

impl GasPlans {
    const OXYGEN: &str = "O2";
    const WATER: &str = "H2O";
    const CARBON: &str = "C";
    const CARBON_DIOXIDE: &str = "CO2";
    const STEAM_REACTANTS: [&str; 3] = ["H2", "O2", "O3"];
    const SOOT_LOADING_BY_PRODUCT_FORMULA: [(&str, f64); 2] = [("C", 0.4), ("CO", 0.15)];
    const SMOKE_LOADING: f64 = 0.3;
    const VAPORIZATION_BY_METAL: [(&str, f64, f64); 11] = [
        ("Li", 1615.0, 147.1),
        ("Na", 1156.0, 97.4),
        ("K", 1032.0, 76.9),
        ("Mg", 1363.0, 128.0),
        ("Ca", 1757.0, 154.7),
        ("Al", 2792.0, 294.0),
        ("Zn", 1180.0, 115.3),
        ("Pb", 2022.0, 179.5),
        ("Fe", 3134.0, 340.0),
        ("Cu", 2835.0, 300.4),
        ("Ag", 2435.0, 250.6),
    ];

    pub(crate) fn of(
        reaction: &ReactionSummary,
        details: &HashMap<String, SubstanceDetail>,
        precipitate: Option<&PrecipitatePlan>,
        ambient_kelvin: f64,
    ) -> Option<GasPlan> {
        let reactants: Vec<&ReactionParticipant> = reaction.participants_in(ParticipantRole::Reactant).collect();
        let products: Vec<&ReactionParticipant> = reaction.participants_in(ParticipantRole::Product).collect();

        if reactants.iter().any(|reactant| ReactionEnergeticsOf::is_water_borne(reactant)) {
            return precipitate.map(|precipitate| Self::precipitate_cloud_of(precipitate, details));
        }

        reaction.enthalpy_kilojoules_per_mole?;

        Self::heated_plan_of(reaction, &reactants, &products, details, ambient_kelvin)
    }

    fn heated_plan_of(
        reaction: &ReactionSummary,
        reactants: &[&ReactionParticipant],
        products: &[&ReactionParticipant],
        details: &HashMap<String, SubstanceDetail>,
        ambient_kelvin: f64,
    ) -> Option<GasPlan> {
        if products.iter().all(|product| product.formula == Self::WATER)
            && reactants.iter().all(|reactant| Self::STEAM_REACTANTS.contains(&reactant.formula.as_str()))
        {
            return Some(Self::steam());
        }

        Self::burns(reactants)
            .then(|| Self::combustion_plan_of(products))
            .flatten()
            .or_else(|| Self::ionic_smoke_of(reaction, reactants, products, details, ambient_kelvin))
            .or_else(|| {
                products
                    .iter()
                    .any(|product| product.formula == Self::WATER && product.state == Some(MatterState::Gas))
                    .then(Self::steam)
            })
    }

    fn steam() -> GasPlan {
        GasPlan { look: GasLook::Steam, particles: None }
    }

    fn precipitate_cloud_of(precipitate: &PrecipitatePlan, details: &HashMap<String, SubstanceDetail>) -> GasPlan {
        let formula = details.get(&precipitate.substance_id).map_or("", |detail| detail.formula.as_str());

        GasPlan {
            look: GasLook::Precipitate,
            particles: Some(ParticlePlan {
                substance_ids: vec![precipitate.substance_id.clone()],
                seed_symbol: None,
                albedo: SolidColors::of(formula),
                loading: 1.0,
            }),
        }
    }

    fn burns(reactants: &[&ReactionParticipant]) -> bool {
        reactants.iter().any(|reactant| reactant.formula == Self::OXYGEN)
            && reactants.iter().all(|reactant| {
                reactant.formula == Self::OXYGEN
                    || (reactant.formula != Self::CARBON && Self::has_carbon_atom(&reactant.formula))
            })
    }

    fn has_carbon_atom(formula: &str) -> bool {
        let characters: Vec<char> = formula.chars().collect();

        characters.iter().enumerate().any(|(index, character)| {
            *character == 'C' && !characters.get(index + 1).is_some_and(char::is_ascii_lowercase)
        })
    }

    fn combustion_plan_of(products: &[&ReactionParticipant]) -> Option<GasPlan> {
        let soot: Vec<(&ReactionParticipant, f64)> = products
            .iter()
            .filter_map(|product| {
                Self::SOOT_LOADING_BY_PRODUCT_FORMULA
                    .iter()
                    .find(|(formula, _)| *formula == product.formula)
                    .map(|(_, loading)| (*product, *loading))
            })
            .collect();

        if products.iter().any(|product| product.formula == Self::CARBON_DIOXIDE)
            && products.iter().all(|product| product.formula == Self::CARBON_DIOXIDE || product.formula == Self::WATER)
        {
            return Some(GasPlan { look: GasLook::CleanFlame, particles: None });
        }

        if soot.is_empty() {
            return None;
        }

        Some(GasPlan {
            look: GasLook::SootyFlame,
            particles: Some(ParticlePlan {
                substance_ids: soot.iter().map(|(product, _)| product.substance_id.clone()).collect(),
                seed_symbol: Some(Self::CARBON.to_string()),
                albedo: SolidColors::of(Self::CARBON),
                loading: soot.iter().map(|(_, loading)| *loading).fold(f64::NEG_INFINITY, f64::max),
            }),
        })
    }

    fn ionic_smoke_of(
        reaction: &ReactionSummary,
        reactants: &[&ReactionParticipant],
        products: &[&ReactionParticipant],
        details: &HashMap<String, SubstanceDetail>,
        ambient_kelvin: f64,
    ) -> Option<GasPlan> {
        let solids: Vec<&&ReactionParticipant> = products
            .iter()
            .filter(|product| {
                product.state == Some(MatterState::Solid)
                    && details.get(&product.substance_id).is_some_and(|detail| detail.kind == SubstanceKind::Ionic)
            })
            .collect();
        let from_gases = reactants.iter().all(|reactant| reactant.state == Some(MatterState::Gas));
        let first = solids.first()?;

        if reaction.enthalpy_kilojoules_per_mole.unwrap_or(0.0) >= 0.0
            || !(from_gases || Self::burns_as_vapor(reaction, reactants, products, details, ambient_kelvin))
        {
            return None;
        }

        Some(GasPlan {
            look: GasLook::IonicSmoke,
            particles: Some(ParticlePlan {
                substance_ids: solids.iter().map(|product| product.substance_id.clone()).collect(),
                seed_symbol: None,
                albedo: SolidColors::of(&first.formula),
                loading: Self::SMOKE_LOADING,
            }),
        })
    }

    fn burns_as_vapor(
        reaction: &ReactionSummary,
        reactants: &[&ReactionParticipant],
        products: &[&ReactionParticipant],
        details: &HashMap<String, SubstanceDetail>,
        ambient_kelvin: f64,
    ) -> bool {
        let Some((metal, boiling_kelvin, vaporization_kilojoules_per_mole)) = reactants.iter().find_map(|reactant| {
            Self::VAPORIZATION_BY_METAL
                .iter()
                .find(|(symbol, _, _)| *symbol == reactant.formula)
                .map(|(_, boiling, vaporization)| (*reactant, *boiling, *vaporization))
        }) else {
            return false;
        };
        let heat_kilojoules = -reaction.enthalpy_kilojoules_per_mole.unwrap_or(0.0);
        let left_kilojoules = heat_kilojoules - f64::from(metal.coefficient) * vaporization_kilojoules_per_mole;
        let product_atoms: u32 = products
            .iter()
            .map(|product| {
                product.coefficient
                    * details.get(&product.substance_id).map_or(0, |detail| {
                        HillFormula::terms(&detail.hill_formula).iter().map(|term| term.count).sum::<u32>()
                    })
            })
            .sum();

        EnergyLedger::kelvin_heated_by(left_kilojoules, product_atoms as usize, ambient_kelvin) >= boiling_kelvin
    }
}
