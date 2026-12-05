use crate::badge_tone::BadgeTone;
use crate::equation_term::EquationTerm;
use crate::lab_conditions::LabConditions;
use crate::participant_role::ParticipantRole;
use crate::predicted_participant::PredictedParticipant;
use crate::predicted_reaction::PredictedReaction;
use crate::reaction_summary::ReactionSummary;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PredictedReactionView {
    pub(crate) signature: String,
    pub(crate) reactants: Vec<EquationTerm>,
    pub(crate) products: Vec<EquationTerm>,
    pub(crate) rule_key: String,
    pub(crate) confidence_percent: f64,
    pub(crate) confidence_tone: BadgeTone,
    pub(crate) minimum_celsius: Option<f64>,
    pub(crate) enthalpy_sign: &'static str,
    pub(crate) enthalpy_magnitude: Option<f64>,
    pub(crate) activation_energy: Option<f64>,
}

impl PredictedReactionView {
    const HIGH_CONFIDENCE: f64 = 0.85;
    const MEDIUM_CONFIDENCE: f64 = 0.5;

    pub(crate) fn all(predicted: &[PredictedReaction], catalog: &[ReactionSummary]) -> Vec<Self> {
        let known: Vec<String> = catalog
            .iter()
            .map(|reaction| {
                let side = |role| {
                    reaction
                        .participants_in(role)
                        .map(|participant| (participant.formula.clone(), participant.coefficient))
                        .collect::<Vec<_>>()
                };

                Self::signature(&side(ParticipantRole::Reactant), &side(ParticipantRole::Product))
            })
            .collect();

        predicted.iter().map(Self::of).filter(|view| !known.contains(&view.signature)).collect()
    }

    fn of(reaction: &PredictedReaction) -> Self {
        let pairs = |participants: &[PredictedParticipant]| {
            participants
                .iter()
                .map(|participant| (participant.formula.clone(), participant.coefficient))
                .collect::<Vec<_>>()
        };
        let terms = |participants: &[PredictedParticipant]| {
            participants
                .iter()
                .map(|participant| EquationTerm {
                    formula: participant.formula.clone(),
                    coefficient: participant.coefficient,
                    state: participant.phase.map(|phase| phase.matter_state()),
                })
                .collect()
        };

        Self {
            signature: Self::signature(&pairs(&reaction.reactants), &pairs(&reaction.products)),
            reactants: terms(&reaction.reactants),
            products: terms(&reaction.products),
            rule_key: reaction.rule.clone(),
            confidence_percent: (100.0 * reaction.confidence).round(),
            confidence_tone: if reaction.confidence >= Self::HIGH_CONFIDENCE {
                BadgeTone::Success
            } else if reaction.confidence >= Self::MEDIUM_CONFIDENCE {
                BadgeTone::Warning
            } else {
                BadgeTone::Neutral
            },
            minimum_celsius: reaction
                .minimum_kelvin
                .map(|kelvin| (kelvin - LabConditions::KELVIN_AT_ZERO_CELSIUS + 0.5).floor()),
            enthalpy_sign: if reaction.enthalpy_kilojoules_per_mole.unwrap_or(0.0) < 0.0 { "-" } else { "+" },
            enthalpy_magnitude: reaction.enthalpy_kilojoules_per_mole.map(|value| (value.abs() + 0.5).floor()),
            activation_energy: reaction.activation_energy_kilojoules_per_mole.map(|value| (value + 0.5).floor()),
        }
    }

    fn signature(reactants: &[(String, u32)], products: &[(String, u32)]) -> String {
        let side = |terms: &[(String, u32)]| {
            let mut written: Vec<String> =
                terms.iter().map(|(formula, coefficient)| format!("{coefficient} {formula}")).collect();

            written.sort();
            written.join(" + ")
        };

        format!("{} -> {}", side(reactants), side(products))
    }
}
