use std::collections::HashMap;

use ferrocat_icu::{IcuMessage, IcuNode, parse_icu};
use icu_plurals::{PluralCategory, PluralRules};
use serde_json::Value;

pub(crate) struct MessageTable {
    messages: HashMap<String, IcuMessage>,
    plural_rules: Option<PluralRules>,
}

impl MessageTable {
    pub(crate) fn parse(json: &str, plural_rules: Option<PluralRules>) -> Self {
        let mut messages = HashMap::new();

        if let Ok(root) = serde_json::from_str::<Value>(json) {
            Self::collect(&root, "", &mut messages);
        }

        Self { messages, plural_rules }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&IcuMessage> {
        self.messages.get(key)
    }

    pub(crate) fn category_name(&self, number: f64) -> &'static str {
        let category = match &self.plural_rules {
            Some(rules) if number >= 0.0 && number.fract() == 0.0 => Some(rules.category_for(number as u64)),
            Some(_) => Some(PluralCategory::Other),
            None => None,
        };

        match category {
            Some(PluralCategory::Zero) => "zero",
            Some(PluralCategory::One) => "one",
            Some(PluralCategory::Two) => "two",
            Some(PluralCategory::Few) => "few",
            Some(PluralCategory::Many) => "many",
            Some(PluralCategory::Other) => "other",
            None if number == 1.0 => "one",
            None => "other",
        }
    }

    fn collect(value: &Value, prefix: &str, messages: &mut HashMap<String, IcuMessage>) {
        match value {
            Value::Object(entries) => {
                for (name, child) in entries {
                    let key = if prefix.is_empty() { name.clone() } else { format!("{prefix}.{name}") };

                    Self::collect(child, &key, messages);
                }
            }
            Value::String(text) => {
                let message =
                    parse_icu(text).unwrap_or_else(|_| IcuMessage { nodes: vec![IcuNode::Literal(text.clone())] });

                messages.insert(prefix.to_string(), message);
            }
            _ => {}
        }
    }
}
