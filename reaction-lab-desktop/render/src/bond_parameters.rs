use crate::BondKind;

#[derive(Clone, Copy, Debug)]
pub(crate) struct BondParameters {
    pub(crate) dissociation_kilojoules_per_mole: f64,
    pub(crate) stretch_wavenumber: f64,
}

impl BondParameters {
    const MEASURED: [(&'static str, &'static str, u32, f64, f64); 26] = [
        ("H", "H", 10, 436.0, 4401.0),
        ("H", "O", 10, 463.0, 3700.0),
        ("C", "H", 10, 413.0, 2950.0),
        ("H", "N", 10, 391.0, 3350.0),
        ("Cl", "H", 10, 431.0, 2990.0),
        ("H", "S", 10, 363.0, 2600.0),
        ("Br", "H", 10, 366.0, 2650.0),
        ("F", "H", 10, 567.0, 4138.0),
        ("H", "I", 10, 299.0, 2310.0),
        ("O", "O", 10, 146.0, 880.0),
        ("O", "O", 20, 498.0, 1580.0),
        ("C", "O", 10, 358.0, 1100.0),
        ("C", "O", 20, 745.0, 1900.0),
        ("C", "O", 30, 1072.0, 2143.0),
        ("C", "C", 10, 348.0, 1000.0),
        ("C", "C", 20, 614.0, 1650.0),
        ("C", "C", 30, 839.0, 2050.0),
        ("C", "N", 10, 293.0, 1100.0),
        ("C", "N", 30, 891.0, 2100.0),
        ("N", "N", 10, 163.0, 1000.0),
        ("N", "N", 20, 418.0, 1550.0),
        ("N", "N", 30, 945.0, 2330.0),
        ("N", "O", 10, 201.0, 1000.0),
        ("N", "O", 20, 607.0, 1600.0),
        ("Cl", "Cl", 10, 242.0, 560.0),
        ("O", "S", 20, 523.0, 1150.0),
    ];

    pub(crate) fn of(first_symbol: &str, second_symbol: &str, kind: BondKind) -> Self {
        let (lower, upper) =
            if first_symbol < second_symbol { (first_symbol, second_symbol) } else { (second_symbol, first_symbol) };
        let order_tenths = Self::order_tenths_of(kind);

        Self::MEASURED
            .iter()
            .find(|(first, second, order, _, _)| *first == lower && *second == upper && *order == order_tenths)
            .map(|&(_, _, _, dissociation, wavenumber)| Self {
                dissociation_kilojoules_per_mole: dissociation,
                stretch_wavenumber: wavenumber,
            })
            .unwrap_or_else(|| Self::typical_of(kind))
    }

    fn order_tenths_of(kind: BondKind) -> u32 {
        match kind {
            BondKind::Single | BondKind::Ionic | BondKind::Metallic => 10,
            BondKind::Double => 20,
            BondKind::Triple => 30,
            BondKind::Aromatic => 15,
            BondKind::Hydrogen => 1,
        }
    }

    fn typical_of(kind: BondKind) -> Self {
        let (dissociation, wavenumber) = match kind {
            BondKind::Single | BondKind::Ionic | BondKind::Metallic => (350.0, 1100.0),
            BondKind::Double => (600.0, 1600.0),
            BondKind::Triple => (900.0, 2100.0),
            BondKind::Aromatic => (480.0, 1400.0),
            BondKind::Hydrogen => (20.0, 200.0),
        };

        Self { dissociation_kilojoules_per_mole: dissociation, stretch_wavenumber: wavenumber }
    }
}
