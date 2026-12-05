use crate::field_pair::FieldPair;
use crate::gas_field::GasField;
use crate::gas_pass::GasPass;

pub(crate) struct GasFields {
    pub(crate) voxels_per_side: u32,
    pub(crate) velocity: FieldPair,
    pub(crate) scalars: FieldPair,
    pub(crate) pressure: FieldPair,
    pub(crate) coordinates_a: FieldPair,
    pub(crate) coordinates_b: FieldPair,
    pub(crate) estimate: GasField,
    pub(crate) divergence: GasField,
    pub(crate) curl: GasField,
    pub(crate) lighting: GasField,
}

impl GasFields {
    pub(crate) fn new(device: &wgpu::Device, side: u32) -> Self {
        let smooth = wgpu::TextureFormat::Rgba16Float;
        let pressure = wgpu::TextureFormat::R32Float;

        Self {
            voxels_per_side: side,
            velocity: FieldPair::new(device, "gas velocity", side, smooth),
            scalars: FieldPair::new(device, "gas scalars", side, smooth),
            pressure: FieldPair::new(device, "gas pressure", side, pressure),
            coordinates_a: FieldPair::new(device, "gas coordinates a", side, smooth),
            coordinates_b: FieldPair::new(device, "gas coordinates b", side, smooth),
            estimate: GasField::new(device, "gas estimate", side, smooth),
            divergence: GasField::new(device, "gas divergence", side, pressure),
            curl: GasField::new(device, "gas curl", side, smooth),
            lighting: GasField::new(device, "gas lighting", side, smooth),
        }
    }

    pub(crate) fn parity(&self) -> u8 {
        [&self.velocity, &self.scalars, &self.pressure, &self.coordinates_a, &self.coordinates_b]
            .iter()
            .enumerate()
            .fold(0, |bits, (index, pair)| bits | ((pair.read_index() as u8) << index))
    }

    pub(crate) fn bindings_of(&self, pass: GasPass) -> (Vec<&wgpu::TextureView>, &wgpu::TextureView) {
        let (velocity, scalars) = (&self.velocity.read().view, &self.scalars.read().view);

        match pass {
            GasPass::EstimateScalars => (vec![velocity, scalars], &self.estimate.view),
            GasPass::AdvectScalars => (vec![velocity, scalars, &self.estimate.view], &self.scalars.write().view),
            GasPass::AdvectVelocity => (vec![velocity], &self.velocity.write().view),
            GasPass::Curl => (vec![velocity], &self.curl.view),
            GasPass::Forces => (vec![velocity, &self.curl.view, scalars], &self.velocity.write().view),
            GasPass::Divergence => (vec![velocity], &self.divergence.view),
            GasPass::Jacobi => (vec![&self.pressure.read().view, &self.divergence.view], &self.pressure.write().view),
            GasPass::Project => (vec![velocity, &self.pressure.read().view], &self.velocity.write().view),
            GasPass::CarryCoordinatesA => {
                (vec![velocity, &self.coordinates_a.read().view], &self.coordinates_a.write().view)
            }
            GasPass::CarryCoordinatesB => {
                (vec![velocity, &self.coordinates_b.read().view], &self.coordinates_b.write().view)
            }
            GasPass::Lighting => (vec![scalars], &self.lighting.view),
        }
    }

    pub(crate) fn swap_after(&mut self, pass: GasPass) {
        match pass {
            GasPass::AdvectScalars => self.scalars.swap(),
            GasPass::AdvectVelocity | GasPass::Forces | GasPass::Project => self.velocity.swap(),
            GasPass::Jacobi => self.pressure.swap(),
            GasPass::CarryCoordinatesA => self.coordinates_a.swap(),
            GasPass::CarryCoordinatesB => self.coordinates_b.swap(),
            GasPass::EstimateScalars | GasPass::Curl | GasPass::Divergence | GasPass::Lighting => {}
        }
    }

    pub(crate) fn cleared_color_fields(&self) -> Vec<&GasField> {
        let pairs = [&self.velocity, &self.scalars].into_iter().flat_map(FieldPair::both);

        pairs.chain([&self.estimate, &self.curl, &self.lighting]).collect()
    }

    pub(crate) fn cleared_pressure_fields(&self) -> Vec<&GasField> {
        self.pressure.both().iter().chain([&self.divergence]).collect()
    }

    pub(crate) fn persistent_mut(&mut self) -> [&mut FieldPair; 3] {
        [&mut self.velocity, &mut self.scalars, &mut self.pressure]
    }
}
