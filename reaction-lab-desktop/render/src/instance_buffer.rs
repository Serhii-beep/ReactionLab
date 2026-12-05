pub(crate) struct InstanceBuffer {
    label: &'static str,
    buffer: wgpu::Buffer,
    count: u32,
}

impl InstanceBuffer {
    const SMALLEST_SIZE: u64 = 256;

    pub(crate) fn new(device: &wgpu::Device, label: &'static str) -> Self {
        Self { label, buffer: Self::allocate(device, label, Self::SMALLEST_SIZE), count: 0 }
    }

    pub(crate) fn count(&self) -> u32 {
        self.count
    }

    pub(crate) fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }

    pub(crate) fn write<T: bytemuck::Pod>(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, instances: &[T]) {
        let bytes: &[u8] = bytemuck::cast_slice(instances);
        let size = bytes.len() as u64;

        if size > self.buffer.size() {
            self.buffer = Self::allocate(device, self.label, size.next_power_of_two());
        }

        if size > 0 {
            queue.write_buffer(&self.buffer, 0, bytes);
        }

        self.count = instances.len() as u32;
    }

    fn allocate(device: &wgpu::Device, label: &'static str, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
}
