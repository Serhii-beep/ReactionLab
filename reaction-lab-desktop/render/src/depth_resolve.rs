use crate::fullscreen_pass::{cleared, draw_fullscreen, fullscreen_pipeline};

pub(crate) struct DepthResolve {
    first_sample: wgpu::RenderPipeline,
    only_sample: wgpu::RenderPipeline,
    multisampled_layout: wgpu::BindGroupLayout,
    single_layout: wgpu::BindGroupLayout,
    bind_group: Option<(wgpu::BindGroup, bool)>,
}

impl DepthResolve {
    pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("depth resolve"),
            source: wgpu::ShaderSource::Wgsl(
                [include_str!("shaders/fullscreen.wgsl"), include_str!("shaders/depth_resolve.wgsl")].concat().into(),
            ),
        });
        let depth_layout = |binding, multisampled| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("depth resolve"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled,
                    },
                    count: None,
                }],
            })
        };
        let multisampled_layout = depth_layout(0, true);
        let single_layout = depth_layout(1, false);
        let target = [Some(Self::FORMAT.into())];

        Self {
            first_sample: fullscreen_pipeline(device, &shader, "first_sample", &multisampled_layout, &target, &[]),
            only_sample: fullscreen_pipeline(device, &shader, "only_sample", &single_layout, &target, &[]),
            multisampled_layout,
            single_layout,
            bind_group: None,
        }
    }

    pub(crate) fn fit(&mut self, device: &wgpu::Device, depth: &wgpu::TextureView, multisampled: bool) {
        let (layout, binding) = if multisampled { (&self.multisampled_layout, 0) } else { (&self.single_layout, 1) };
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("depth resolve"),
            layout,
            entries: &[wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(depth) }],
        });

        self.bind_group = Some((bind_group, multisampled));
    }

    pub(crate) fn release(&mut self) {
        self.bind_group = None;
    }

    pub(crate) fn draw(&self, encoder: &mut wgpu::CommandEncoder, resolved: &wgpu::TextureView) {
        let Some((bind_group, multisampled)) = &self.bind_group else {
            return;
        };
        let pipeline = if *multisampled { &self.first_sample } else { &self.only_sample };

        draw_fullscreen(encoder, "depth resolve", &[cleared(resolved, wgpu::Color::WHITE)], pipeline, bind_group, None);
    }
}
