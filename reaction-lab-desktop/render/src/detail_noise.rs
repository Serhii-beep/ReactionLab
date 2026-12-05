use crate::compute_entries::{compute_pipeline, storage_volume_entry};

pub(crate) struct DetailNoise {
    pub(crate) view: wgpu::TextureView,
}

impl DetailNoise {
    const SIDE: u32 = 64;

    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("detail noise"),
            size: wgpu::Extent3d { width: Self::SIDE, height: Self::SIDE, depth_or_array_layers: Self::SIDE },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("detail noise"),
            entries: &[storage_volume_entry(0, wgpu::TextureFormat::Rgba8Unorm)],
        });
        let pipeline =
            compute_pipeline(device, "detail noise", include_str!("shaders/detail_noise.wgsl"), &layout, &[]);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("detail noise"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }],
        });
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("detail noise") });

        {
            let mut compute = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("detail noise"),
                timestamp_writes: None,
            });
            let groups = Self::SIDE / 4;

            compute.set_pipeline(&pipeline);
            compute.set_bind_group(0, &bind_group, &[]);
            compute.dispatch_workgroups(groups, groups, groups);
        }

        queue.submit([encoder.finish()]);

        Self { view }
    }
}
