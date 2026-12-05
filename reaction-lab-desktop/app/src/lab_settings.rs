use std::fs;

use serde::{Deserialize, Serialize};

use crate::app_directories::AppDirectories;
use crate::language::Language;
use crate::theme_choice::ThemeChoice;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LabSettings {
    #[serde(default)]
    pub(crate) language: Option<String>,
    #[serde(default)]
    pub(crate) theme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) energy_diagram: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) builder_keys: Option<String>,
}

impl LabSettings {
    const FILE_NAME: &str = "settings.json";

    pub(crate) fn load() -> Self {
        AppDirectories::settings()
            .and_then(|folder| fs::read_to_string(folder.join(Self::FILE_NAME)).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub(crate) fn language(&self) -> Option<Language> {
        self.language.as_deref().and_then(Language::from_code)
    }

    pub(crate) fn theme(&self) -> ThemeChoice {
        self.theme.as_deref().and_then(ThemeChoice::from_key).unwrap_or(ThemeChoice::System)
    }

    pub(crate) fn save(&self) {
        let Some(folder) = AppDirectories::settings() else {
            return;
        };
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return;
        };

        if fs::create_dir_all(&folder).is_ok() {
            let written = fs::write(folder.join(Self::FILE_NAME), text);

            drop(written);
        }
    }
}
