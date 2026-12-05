pub(crate) struct InstanceList {
    label: &'static str,
    buffer: wgpu::Buffer,
    capacity: u64,
}

impl InstanceList {
    pub(crate) fn new(device: &wgpu::Device, label: &'static str) -> Self {
        Self { label, buffer: Self::buffer_of(device, label, 4096), capacity: 4096 }
    }

    pub(crate) fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }

    pub(crate) fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, bytes: &[u8]) {
        let needed = bytes.len() as u64;

        if needed > self.capacity {
            self.capacity = needed.next_power_of_two();
            self.buffer = Self::buffer_of(device, self.label, self.capacity);
        }

        if !bytes.is_empty() {
            queue.write_buffer(&self.buffer, 0, bytes);
        }
    }

    fn buffer_of(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
}
