use glam::DMat4;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct HullInstance {
    columns: [[f32; 3]; 4],
}

impl HullInstance {
    pub(crate) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Self>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![2 => Float32x3, 3 => Float32x3, 4 => Float32x3, 5 => Float32x3],
    };

    pub(crate) fn new(transform: DMat4) -> Self {
        Self {
            columns: [
                transform.x_axis.truncate().as_vec3().to_array(),
                transform.y_axis.truncate().as_vec3().to_array(),
                transform.z_axis.truncate().as_vec3().to_array(),
                transform.w_axis.truncate().as_vec3().to_array(),
            ],
        }
    }
}
