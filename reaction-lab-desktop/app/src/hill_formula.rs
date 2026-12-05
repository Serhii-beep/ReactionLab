use crate::hill_term::HillTerm;

pub(crate) struct HillFormula;

impl HillFormula {
    pub(crate) fn terms(formula: &str) -> Vec<HillTerm> {
        let characters: Vec<char> = formula.chars().collect();
        let mut terms = Vec::new();
        let mut index = 0;

        while index < characters.len() {
            if !characters[index].is_ascii_uppercase() {
                index += 1;
                continue;
            }

            let mut symbol = characters[index].to_string();

            index += 1;

            if index < characters.len() && characters[index].is_ascii_lowercase() {
                symbol.push(characters[index]);
                index += 1;
            }

            let digits_start = index;

            while index < characters.len() && characters[index].is_ascii_digit() {
                index += 1;
            }

            let digits: String = characters[digits_start..index].iter().collect();

            terms.push(HillTerm { symbol, count: if digits.is_empty() { 1 } else { digits.parse().unwrap_or(1) } });
        }

        terms
    }
}
