use crate::gas_field::GasField;

pub(crate) struct FieldPair {
    fields: [GasField; 2],
    read_index: usize,
}

impl FieldPair {
    pub(crate) fn new(device: &wgpu::Device, label: &str, side: u32, format: wgpu::TextureFormat) -> Self {
        Self {
            fields: [GasField::new(device, label, side, format), GasField::new(device, label, side, format)],
            read_index: 0,
        }
    }

    pub(crate) fn read(&self) -> &GasField {
        &self.fields[self.read_index]
    }

    pub(crate) fn write(&self) -> &GasField {
        &self.fields[1 - self.read_index]
    }

    pub(crate) fn both(&self) -> &[GasField; 2] {
        &self.fields
    }

    pub(crate) fn read_index(&self) -> usize {
        self.read_index
    }

    pub(crate) fn swap(&mut self) {
        self.read_index = 1 - self.read_index;
    }
}
