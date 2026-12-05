use ferrocat_icu::{IcuNode, IcuOption};
use icu_locale_core::locale;
use icu_plurals::PluralRules;

use crate::language::Language;
use crate::message_argument::MessageArgument;
use crate::message_table::MessageTable;

pub(crate) struct Messages {
    language: Language,
    english: MessageTable,
    ukrainian: MessageTable,
}

impl Messages {
    pub(crate) fn new(language: Language) -> Self {
        Self {
            language,
            english: MessageTable::parse(
                include_str!("../../../reaction-lab-client/public/locales/en/common.json"),
                PluralRules::try_new_cardinal(locale!("en").into()).ok(),
            ),
            ukrainian: MessageTable::parse(
                include_str!("../../../reaction-lab-client/public/locales/uk/common.json"),
                PluralRules::try_new_cardinal(locale!("uk").into()).ok(),
            ),
        }
    }

    pub(crate) fn language(&self) -> Language {
        self.language
    }

    pub(crate) fn set_language(&mut self, language: Language) {
        self.language = language;
    }

    pub(crate) fn text(&self, key: &str) -> String {
        self.format(key, &[])
    }

    pub(crate) fn format(&self, key: &str, arguments: &[(&str, MessageArgument)]) -> String {
        let chosen = match self.language {
            Language::English => &self.english,
            Language::Ukrainian => &self.ukrainian,
        };
        let (message, table) = match (chosen.get(key), self.english.get(key)) {
            (Some(message), _) => (message, chosen),
            (None, Some(message)) => (message, &self.english),
            (None, None) => return key.to_string(),
        };
        let mut output = String::new();

        Self::render(&message.nodes, arguments, table, None, &mut output);

        output
    }

    fn render(
        nodes: &[IcuNode],
        arguments: &[(&str, MessageArgument)],
        table: &MessageTable,
        pound: Option<f64>,
        output: &mut String,
    ) {
        for node in nodes {
            match node {
                IcuNode::Literal(text) => output.push_str(text),
                IcuNode::Pound => match pound {
                    Some(number) => output.push_str(&MessageArgument::shown_number(number)),
                    None => output.push('#'),
                },
                IcuNode::Argument { name }
                | IcuNode::Number { name, .. }
                | IcuNode::Date { name, .. }
                | IcuNode::Time { name, .. }
                | IcuNode::List { name, .. }
                | IcuNode::Duration { name, .. }
                | IcuNode::Ago { name, .. }
                | IcuNode::Name { name, .. } => {
                    if let Some(argument) = Self::argument(arguments, name) {
                        output.push_str(&argument.shown());
                    }
                }
                IcuNode::Plural { name, offset, options, .. } => {
                    let number = Self::argument(arguments, name).and_then(MessageArgument::number).unwrap_or(0.0);
                    let shown = number - f64::from(*offset);
                    let exact = format!("={}", MessageArgument::shown_number(number));
                    let category = table.category_name(shown);

                    if let Some(option) = Self::option(options, &exact).or_else(|| Self::option(options, category)) {
                        Self::render(&option.value, arguments, table, Some(shown), output);
                    }
                }
                IcuNode::Select { name, options } => {
                    let chosen = Self::argument(arguments, name).map(MessageArgument::shown).unwrap_or_default();

                    if let Some(option) = Self::option(options, &chosen) {
                        Self::render(&option.value, arguments, table, pound, output);
                    }
                }
                IcuNode::Tag { children, .. } => Self::render(children, arguments, table, pound, output),
                _ => {}
            }
        }
    }

    fn argument<'a>(arguments: &'a [(&str, MessageArgument)], name: &str) -> Option<&'a MessageArgument> {
        arguments.iter().find(|(argument_name, _)| *argument_name == name).map(|(_, argument)| argument)
    }

    fn option<'a>(options: &'a [IcuOption], selector: &str) -> Option<&'a IcuOption> {
        options
            .iter()
            .find(|option| option.selector == selector)
            .or_else(|| options.iter().find(|option| option.selector == "other"))
    }
}
