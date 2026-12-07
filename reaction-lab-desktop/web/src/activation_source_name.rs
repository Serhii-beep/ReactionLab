use reaction_lab_render::ActivationSource;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ActivationSourceName {
    Heat,
    Current,
    Light,
}

impl From<ActivationSourceName> for ActivationSource {
    fn from(name: ActivationSourceName) -> Self {
        match name {
            ActivationSourceName::Heat => Self::Heat,
            ActivationSourceName::Current => Self::Current,
            ActivationSourceName::Light => Self::Light,
        }
    }
}
