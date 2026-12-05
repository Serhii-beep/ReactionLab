use crate::color_matching_lobe::ColorMatchingLobe;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Blackbody {
    pub(crate) color: [f64; 3],
    pub(crate) log_luminance: f64,
}

impl Blackbody {
    const FIRST_NANOMETERS: u32 = 380;
    const LAST_NANOMETERS: u32 = 780;
    const STEP_NANOMETERS: u32 = 5;
    const SECOND_RADIATION_CONSTANT_NANOMETER_KELVIN: f64 = 1.4388e7;
    const XYZ_TO_LINEAR_SRGB: [[f64; 3]; 3] =
        [[3.2406, -1.5372, -0.4986], [-0.9689, 1.8758, 0.0415], [0.0557, -0.2040, 1.0570]];

    pub(crate) fn at(temperature_kelvin: f64) -> Self {
        let mut tristimulus = [0.0; 3];

        for nanometers in (Self::FIRST_NANOMETERS..=Self::LAST_NANOMETERS).step_by(Self::STEP_NANOMETERS as usize) {
            let nanometers = f64::from(nanometers);
            let radiance = 1.0
                / (nanometers.powi(5)
                    * ((Self::SECOND_RADIATION_CONSTANT_NANOMETER_KELVIN / (nanometers * temperature_kelvin)).exp()
                        - 1.0));

            tristimulus[0] += radiance * ColorMatchingLobe::sum_at(&ColorMatchingLobe::X, nanometers);
            tristimulus[1] += radiance * ColorMatchingLobe::sum_at(&ColorMatchingLobe::Y, nanometers);
            tristimulus[2] += radiance * ColorMatchingLobe::sum_at(&ColorMatchingLobe::Z, nanometers);
        }

        let linear = Self::XYZ_TO_LINEAR_SRGB
            .map(|row| (row[0] * tristimulus[0] + row[1] * tristimulus[1] + row[2] * tristimulus[2]).max(0.0));
        let luminance = 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2];

        Self { color: linear.map(|channel| channel / luminance), log_luminance: tristimulus[1].ln() }
    }
}
