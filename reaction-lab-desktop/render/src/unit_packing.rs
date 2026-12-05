use glam::DVec3;

pub(crate) struct UnitPacking {
    pub(crate) centers: Vec<DVec3>,
    pub(crate) width: f64,
}

impl UnitPacking {
    const ROW_LIMIT: usize = 8;

    pub(crate) fn of(radii: &[f64], gap: f64) -> Self {
        let rows: Vec<&[f64]> = radii.chunks(Self::ROW_LIMIT).collect();
        let row_widths: Vec<f64> = rows
            .iter()
            .map(|row| row.iter().fold(0.0, |sum, radius| sum + radius * 2.0) + gap * (row.len() - 1) as f64)
            .collect();
        let row_depths: Vec<f64> =
            rows.iter().map(|row| row.iter().fold(f64::NEG_INFINITY, |most, radius| most.max(*radius)) * 2.0).collect();
        let depth =
            row_depths.iter().fold(0.0, |sum, row_depth| sum + row_depth) + gap * rows.len().saturating_sub(1) as f64;
        let mut centers = Vec::with_capacity(radii.len());
        let mut row_start = -depth / 2.0;

        for ((row, row_width), row_depth) in rows.iter().zip(&row_widths).zip(&row_depths) {
            let mut cursor = -row_width / 2.0;

            for radius in *row {
                centers.push(DVec3::new(cursor + radius, 0.0, row_start + row_depth / 2.0));
                cursor += radius * 2.0 + gap;
            }

            row_start += row_depth + gap;
        }

        Self { centers, width: row_widths.iter().fold(0.0, |widest: f64, row_width| widest.max(*row_width)) }
    }
}
