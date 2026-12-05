pub(crate) struct BorderDash;

impl BorderDash {
    pub(crate) fn pattern(length: f32, width: f32, dotted: bool) -> [f32; 2] {
        let dash = if dotted { width } else { 2.0 * width };
        let first_gap = if dotted { width } else { 2.0 * width };
        let dashes = ((length + first_gap) / (dash + first_gap)).round().max(2.0);

        [dash, ((length - dashes * dash) / (dashes - 1.0)).max(0.0)]
    }
}
