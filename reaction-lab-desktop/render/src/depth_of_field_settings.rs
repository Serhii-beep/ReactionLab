use glam::{Mat4, Vec4};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct DepthOfFieldSettings {
    pub(crate) inverse_projection: Mat4,
    pub(crate) sizes: Vec4,
    pub(crate) texel: Vec4,
    pub(crate) focus: Vec4,
    pub(crate) kernel64: [Vec4; 32],
    pub(crate) kernel16: [Vec4; 8],
}

impl DepthOfFieldSettings {
    const GOLDEN_ANGLE: f64 = 2.39996323;
    const KERNEL_POINTS: usize = 80;

    pub(crate) fn kernels() -> ([Vec4; 32], [Vec4; 8]) {
        let mut points64 = Vec::with_capacity(128);
        let mut points16 = Vec::with_capacity(32);
        let sqrt80 = (Self::KERNEL_POINTS as f64).sqrt();

        for index in 0..Self::KERNEL_POINTS {
            let theta = index as f64 * Self::GOLDEN_ANGLE;
            let radius = (index as f64).sqrt() / sqrt80;
            let (u, v) = (radius * theta.cos(), radius * theta.sin());

            if index % 5 == 0 {
                points16.extend([u, v]);
            } else {
                points64.extend([u, v]);
            }
        }

        let packed = |points: &[f64], slot: usize| {
            Vec4::new(
                points[slot * 4] as f32,
                points[slot * 4 + 1] as f32,
                points[slot * 4 + 2] as f32,
                points[slot * 4 + 3] as f32,
            )
        };

        (std::array::from_fn(|slot| packed(&points64, slot)), std::array::from_fn(|slot| packed(&points16, slot)))
    }
}
