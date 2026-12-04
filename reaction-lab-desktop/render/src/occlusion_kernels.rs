use glam::Vec4;

pub(crate) fn hemisphere_samples(count: usize) -> Vec<Vec4> {
    (0..count)
        .map(|index| {
            let index = index as f64;
            let theta = 2.399963 * index;
            let radius = (index + 0.5).sqrt() / (count as f64).sqrt();
            let x = radius * theta.cos();
            let y = radius * theta.sin();
            let z = (1.0 - (x * x + y * y)).sqrt();

            Vec4::new(x as f32, y as f32, z as f32, 0.0)
        })
        .collect()
}

pub(crate) fn denoise_disk(count: usize, rings: f64) -> Vec<Vec4> {
    let angle_step = 2.0 * std::f64::consts::PI * rings / count as f64;
    let radius_step = 1.0 / count as f64;
    let mut radius = radius_step;
    let mut angle = 0.0_f64;

    (0..count)
        .map(|_| {
            let scale = radius.powf(0.75);
            let point = Vec4::new((angle.cos() * scale) as f32, (angle.sin() * scale) as f32, 0.0, 0.0);

            radius += radius_step;
            angle += angle_step;

            point
        })
        .collect()
}
