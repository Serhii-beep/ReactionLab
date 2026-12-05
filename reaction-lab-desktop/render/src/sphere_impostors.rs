use crate::QualityTier;
use crate::bench_layout::BenchLayout;
use crate::bond_piece::BondPiece;
use crate::bond_stroke::BondStroke;
use crate::incandescence::Incandescence;
use crate::instance_buffer::InstanceBuffer;
use crate::scene_pipeline::ScenePipeline;
use crate::shader_preludes::LIT_SHADER_PRELUDE;
use crate::sphere_instance::SphereInstance;
use crate::tier_pipelines::TierPipelines;

pub(crate) struct SphereImpostors {
    pipelines: TierPipelines,
    instances: InstanceBuffer,
}

impl SphereImpostors {
    pub(crate) fn new(device: &wgpu::Device, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("atoms"),
            source: wgpu::ShaderSource::Wgsl(
                [LIT_SHADER_PRELUDE, include_str!("shaders/impostor.wgsl"), include_str!("shaders/atom.wgsl")]
                    .concat()
                    .into(),
            ),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("atoms"),
            bind_group_layouts: &[Some(frame_layout)],
            immediate_size: 0,
        });
        let pipeline = ScenePipeline {
            label: "atoms",
            layout: &layout,
            shader: &shader,
            buffers: &[Some(SphereInstance::LAYOUT)],
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_write: true,
            blend: None,
        };

        Self {
            pipelines: TierPipelines::new(|tier| pipeline.create(device, tier)),
            instances: InstanceBuffer::new(device, "atom instances"),
        }
    }

    pub(crate) fn write(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &BenchLayout,
        pieces: &[BondPiece],
    ) {
        let incandescence = Incandescence::get();
        let atoms = layout.atoms.iter().map(|atom| {
            SphereInstance::new(
                atom.position,
                atom.radius,
                atom.color,
                atom.phase,
                incandescence.color_of(atom.temperature_kelvin, 1.0),
            )
        });
        let dots = pieces.iter().filter(|piece| piece.stroke == BondStroke::Dotted).map(|piece| {
            let atom = &layout.atoms[piece.atom];

            SphereInstance::new(
                piece.start,
                piece.radius,
                atom.color,
                atom.phase,
                incandescence.color_of(atom.temperature_kelvin, 1.0),
            )
        });
        let instances: Vec<SphereInstance> = atoms.chain(dots).collect();

        self.instances.write(device, queue, &instances);
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, frame_bind_group: &wgpu::BindGroup, tier: QualityTier) {
        if self.instances.count() == 0 {
            return;
        }

        pass.set_pipeline(self.pipelines.for_tier(tier));
        pass.set_bind_group(0, frame_bind_group, &[]);
        self.draw_instances(pass);
    }

    pub(crate) fn draw_instances(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.instances.count() == 0 {
            return;
        }

        pass.set_vertex_buffer(0, self.instances.buffer().slice(..));
        pass.draw(0..4, 0..self.instances.count());
    }
}
