use crate::QualityTier;
use crate::frame_targets::FrameTargets;

pub(crate) struct ScenePipeline<'a> {
    pub(crate) label: &'a str,
    pub(crate) layout: &'a wgpu::PipelineLayout,
    pub(crate) shader: &'a wgpu::ShaderModule,
    pub(crate) buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    pub(crate) primitive: wgpu::PrimitiveState,
    pub(crate) depth_write: bool,
    pub(crate) blend: Option<wgpu::BlendState>,
}

impl ScenePipeline<'_> {
    pub(crate) fn create(&self, device: &wgpu::Device, tier: QualityTier) -> wgpu::RenderPipeline {
        let display_referred = if tier == QualityTier::Low { 1.0 } else { 0.0 };
        let samples = FrameTargets::scene_samples(tier);

        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(self.label),
            layout: Some(self.layout),
            vertex: wgpu::VertexState {
                module: self.shader,
                entry_point: Some("vertex_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: self.buffers,
            },
            primitive: self.primitive,
            depth_stencil: Some(wgpu::DepthStencilState {
                format: FrameTargets::DEPTH_FORMAT,
                depth_write_enabled: Some(self.depth_write),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState { count: samples, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: self.shader,
                entry_point: Some("fragment_main"),
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &[("DISPLAY_REFERRED", display_referred), ("SAMPLE_COUNT", f64::from(samples))],
                    ..Default::default()
                },
                targets: &[Some(wgpu::ColorTargetState {
                    format: FrameTargets::scene_format(tier),
                    blend: self.blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }
}
