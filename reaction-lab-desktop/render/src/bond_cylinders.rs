use crate::bench_layout::BenchLayout;
use crate::bond_piece::BondPiece;
use crate::bond_stroke::BondStroke;
use crate::cylinder_instance::CylinderInstance;
use crate::cylinder_transform::cylinder_between;
use crate::incandescence::Incandescence;
use crate::instance_buffer::InstanceBuffer;
use crate::mesh_buffers::MeshBuffers;
use crate::mesh_geometry::MeshGeometry;
use crate::scene_pipeline::ScenePipeline;
use crate::shader_preludes::LIT_SHADER_PRELUDE;
use crate::tier_pipelines::TierPipelines;
use crate::{LevelOfDetail, QualityTier};

pub(crate) struct BondCylinders {
    pipelines: TierPipelines,
    open_meshes: [MeshBuffers; 3],
    capped_meshes: [MeshBuffers; 3],
    instances: InstanceBuffer,
    line_count: u32,
}

impl BondCylinders {
    pub(crate) fn new(device: &wgpu::Device, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bonds"),
            source: wgpu::ShaderSource::Wgsl([LIT_SHADER_PRELUDE, include_str!("shaders/bond.wgsl")].concat().into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("bonds"),
            bind_group_layouts: &[Some(frame_layout)],
            immediate_size: 0,
        });
        let pipeline = ScenePipeline {
            label: "bonds",
            layout: &layout,
            shader: &shader,
            buffers: &[Some(MeshBuffers::VERTEX_LAYOUT), Some(CylinderInstance::LAYOUT)],
            primitive: wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Back), ..Default::default() },
            depth_write: true,
            blend: None,
        };
        let mesh = |detail: LevelOfDetail, open_ended| {
            MeshBuffers::new(device, "bond cylinder", &MeshGeometry::cylinder(detail.cylinder_segments(), open_ended))
        };

        Self {
            pipelines: TierPipelines::new(|tier| pipeline.create(device, tier)),
            open_meshes: LevelOfDetail::ALL.map(|detail| mesh(detail, true)),
            capped_meshes: LevelOfDetail::ALL.map(|detail| mesh(detail, false)),
            instances: InstanceBuffer::new(device, "bond instances"),
            line_count: 0,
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
        let instance_of = |piece: &BondPiece| {
            let atom = &layout.atoms[piece.atom];

            CylinderInstance::new(
                cylinder_between(piece.start, piece.end, piece.radius),
                atom.color,
                atom.phase,
                incandescence.color_of(atom.temperature_kelvin, 1.0),
            )
        };
        let lines = pieces.iter().filter(|piece| piece.stroke == BondStroke::Solid).map(instance_of);
        let dashes = pieces.iter().filter(|piece| piece.stroke == BondStroke::Dashed).map(instance_of);
        let instances: Vec<CylinderInstance> = lines.chain(dashes).collect();

        self.line_count = pieces.iter().filter(|piece| piece.stroke == BondStroke::Solid).count() as u32;
        self.instances.write(device, queue, &instances);
    }

    pub(crate) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        frame_bind_group: &wgpu::BindGroup,
        tier: QualityTier,
        detail: LevelOfDetail,
    ) {
        if self.instances.count() == 0 {
            return;
        }

        pass.set_pipeline(self.pipelines.for_tier(tier));
        pass.set_bind_group(0, frame_bind_group, &[]);
        self.draw_instances(pass, detail);
    }

    pub(crate) fn draw_instances(&self, pass: &mut wgpu::RenderPass<'_>, detail: LevelOfDetail) {
        if self.instances.count() == 0 {
            return;
        }

        pass.set_vertex_buffer(1, self.instances.buffer().slice(..));
        self.open_meshes[detail as usize].draw(pass, 0..self.line_count);
        self.capped_meshes[detail as usize].draw(pass, self.line_count..self.instances.count());
    }
}
