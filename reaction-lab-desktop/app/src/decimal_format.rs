use crate::language::Language;

pub(crate) struct DecimalFormat;

impl DecimalFormat {
    pub(crate) fn significant(number: f64, maximum_significant: i32, language: Language) -> String {
        if !number.is_finite() {
            return String::new();
        }

        if number == 0.0 {
            return Self::format(0.0, 0, 0, language);
        }

        let magnitude = number.abs().log10().floor() as i32;
        let fraction = (maximum_significant - 1 - magnitude).max(0) as usize;
        let whole_step = 10_f64.powi((magnitude + 1 - maximum_significant).max(0));
        let rounded = if whole_step > 1.0 { (number / whole_step).round() * whole_step } else { number };

        Self::format(rounded, 0, fraction, language)
    }

    pub(crate) fn format(number: f64, minimum_fraction: usize, maximum_fraction: usize, language: Language) -> String {
        if !number.is_finite() {
            return String::new();
        }

        let written = format!("{}", number.abs());
        let (whole, fraction) = written.split_once('.').unwrap_or((written.as_str(), ""));
        let mut digits: Vec<u8> = whole.bytes().chain(fraction.bytes()).map(|digit| digit - b'0').collect();
        let mut whole_length = whole.len();
        let kept = whole_length + maximum_fraction;

        if digits.len() > kept {
            let round_up = digits[kept] >= 5;

            digits.truncate(kept);

            if round_up {
                let mut index = kept;

                loop {
                    if index == 0 {
                        digits.insert(0, 1);
                        whole_length += 1;
                        break;
                    }

                    index -= 1;

                    if digits[index] == 9 {
                        digits[index] = 0;
                    } else {
                        digits[index] += 1;
                        break;
                    }
                }
            }
        }

        while digits.len() < whole_length + minimum_fraction {
            digits.push(0);
        }

        while digits.len() > whole_length + minimum_fraction && digits.last() == Some(&0) {
            digits.pop();
        }

        let (group, decimal) = match language {
            Language::English => (",", "."),
            Language::Ukrainian => ("\u{a0}", ","),
        };
        let whole_digits: String = digits[..whole_length].iter().map(|digit| char::from(b'0' + digit)).collect();
        let fraction_digits: String = digits[whole_length..].iter().map(|digit| char::from(b'0' + digit)).collect();
        let mut grouped = String::new();

        for (index, digit) in whole_digits.chars().enumerate() {
            if index > 0 && (whole_digits.len() - index).is_multiple_of(3) {
                grouped.push_str(group);
            }

            grouped.push(digit);
        }

        let sign = if number < 0.0 && digits.iter().any(|digit| *digit != 0) { "-" } else { "" };

        if fraction_digits.is_empty() {
            format!("{sign}{grouped}")
        } else {
            format!("{sign}{grouped}{decimal}{fraction_digits}")
        }
    }
}
