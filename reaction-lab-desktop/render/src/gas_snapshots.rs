use crate::gas_fields::GasFields;

#[derive(Default)]
pub(crate) struct GasSnapshots {
    taken: Vec<[wgpu::Texture; 3]>,
}

impl GasSnapshots {
    pub(crate) fn take(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, fields: &GasFields) {
        self.taken.push([
            fields.velocity.read().copied(device, encoder),
            fields.scalars.read().copied(device, encoder),
            fields.pressure.read().copied(device, encoder),
        ]);
    }

    pub(crate) fn restore(&self, encoder: &mut wgpu::CommandEncoder, index: usize, fields: &mut GasFields) {
        let Some(snapshot) = self.taken.get(index) else {
            return;
        };

        for (texture, pair) in snapshot.iter().zip(fields.persistent_mut()) {
            pair.write().copy_from(encoder, texture);
            pair.swap();
        }
    }

    pub(crate) fn release(&mut self) {
        self.taken.clear();
    }
}
