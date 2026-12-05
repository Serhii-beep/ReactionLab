use crate::decimal_format::DecimalFormat;
use crate::lab_conditions::LabConditions;
use crate::language::Language;

pub(crate) struct ConditionsFormat;

impl ConditionsFormat {
    pub(crate) const PRESSURE_STOPS_ATMOSPHERES: [f64; 19] = [
        0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 150.0, 200.0, 250.0, 300.0, 500.0,
        1000.0,
    ];
    const PLAIN_POWERS: f64 = 4.0;
    const SUPERSCRIPT_DIGITS: [char; 10] = [
        '\u{2070}', '\u{b9}', '\u{b2}', '\u{b3}', '\u{2074}', '\u{2075}', '\u{2076}', '\u{2077}', '\u{2078}',
        '\u{2079}',
    ];
    const SUPERSCRIPT_MINUS: char = '\u{207b}';

    pub(crate) fn pressure_stop_of(kilopascals: f64) -> usize {
        let atmospheres = kilopascals / LabConditions::STANDARD_KILOPASCALS;
        let mut nearest = 0;

        for (index, stop) in Self::PRESSURE_STOPS_ATMOSPHERES.iter().enumerate() {
            if (stop / atmospheres).ln().abs() < (Self::PRESSURE_STOPS_ATMOSPHERES[nearest] / atmospheres).ln().abs() {
                nearest = index;
            }
        }

        nearest
    }

    pub(crate) fn atmospheres(kilopascals: f64, language: Language) -> String {
        DecimalFormat::significant(kilopascals / LabConditions::STANDARD_KILOPASCALS, 3, language)
    }

    pub(crate) fn power_of_ten(log10: f64, language: Language) -> String {
        if log10.abs() < Self::PLAIN_POWERS {
            return DecimalFormat::significant(10_f64.powf(log10), 2, language);
        }

        let exponent = log10.floor();
        let mantissa = (10_f64.powf(log10 - exponent) * 10.0).round() / 10.0;
        let (shown_mantissa, shown_exponent) =
            if mantissa >= 10.0 { (1.0, exponent + 1.0) } else { (mantissa, exponent) };

        format!(
            "{} \u{d7} 10{}",
            DecimalFormat::format(shown_mantissa, 0, 1, language),
            Self::superscript_of(shown_exponent)
        )
    }

    pub(crate) fn superscript_of(value: f64) -> String {
        let digits: String = format!("{}", value.round().abs() as i64)
            .chars()
            .filter_map(|digit| digit.to_digit(10).map(|digit| Self::SUPERSCRIPT_DIGITS[digit as usize]))
            .collect();

        if value < 0.0 { format!("{}{digits}", Self::SUPERSCRIPT_MINUS) } else { digits }
    }
}
