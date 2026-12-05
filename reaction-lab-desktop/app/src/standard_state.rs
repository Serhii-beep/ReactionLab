use serde::{Deserialize, Serialize};

use crate::matter_state::MatterState;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub(crate) enum StandardState {
    Solid,
    Liquid,
    Gas,
    Aqueous,
}

impl StandardState {
    pub(crate) fn of(state: MatterState) -> Option<Self> {
        match state {
            MatterState::Solid => Some(Self::Solid),
            MatterState::Liquid => Some(Self::Liquid),
            MatterState::Gas => Some(Self::Gas),
            MatterState::Aqueous => Some(Self::Aqueous),
            MatterState::Plasma => None,
        }
    }

    pub(crate) fn matter_state(self) -> MatterState {
        match self {
            Self::Solid => MatterState::Solid,
            Self::Liquid => MatterState::Liquid,
            Self::Gas => MatterState::Gas,
            Self::Aqueous => MatterState::Aqueous,
        }
    }
}
