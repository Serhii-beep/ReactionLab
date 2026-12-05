use crate::incandescence::Incandescence;
use crate::matter::FLAME_CEILING_KELVIN;

pub(crate) struct IncandescenceTable {
    texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
}

impl IncandescenceTable {
    const ENTRIES: u32 = 256;

    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, emissivity: f64) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("incandescence"),
            size: wgpu::Extent3d { width: Self::ENTRIES, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let table = Self { view: texture.create_view(&wgpu::TextureViewDescriptor::default()), texture };

        table.write(queue, emissivity);

        table
    }

    pub(crate) fn write(&self, queue: &wgpu::Queue, emissivity: f64) {
        let incandescence = Incandescence::get();
        let last = f64::from(Self::ENTRIES - 1);
        let texels: Vec<f32> = (0..Self::ENTRIES)
            .flat_map(|entry| {
                let kelvin = Incandescence::DRAPER_POINT_KELVIN
                    + ((FLAME_CEILING_KELVIN - Incandescence::DRAPER_POINT_KELVIN) * f64::from(entry)) / last;
                let [red, green, blue] = incandescence.color_of(kelvin, emissivity);

                [red as f32, green as f32, blue as f32, 1.0]
            })
            .collect();

        queue.write_texture(
            self.texture.as_image_copy(),
            bytemuck::cast_slice(&texels),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(Self::ENTRIES * 16), rows_per_image: None },
            self.texture.size(),
        );
    }
}
