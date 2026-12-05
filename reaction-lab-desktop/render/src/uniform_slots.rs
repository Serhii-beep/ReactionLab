use std::marker::PhantomData;
use std::num::NonZeroU64;

pub(crate) struct UniformSlots<Slot> {
    label: &'static str,
    buffer: wgpu::Buffer,
    capacity: usize,
    staged: Vec<u8>,
    slot: PhantomData<Slot>,
}

impl<Slot: bytemuck::Pod> UniformSlots<Slot> {
    const STRIDE: usize = size_of::<Slot>().div_ceil(256) * 256;

    pub(crate) fn new(device: &wgpu::Device, label: &'static str, capacity: usize) -> Self {
        Self {
            label,
            buffer: Self::buffer_of(device, label, capacity),
            capacity,
            staged: Vec::new(),
            slot: PhantomData,
        }
    }

    pub(crate) fn reserve(&mut self, device: &wgpu::Device, slots: usize) -> bool {
        if slots <= self.capacity {
            return false;
        }

        self.capacity = slots.next_power_of_two();
        self.buffer = Self::buffer_of(device, self.label, self.capacity);

        true
    }

    pub(crate) fn push(&mut self, slot: &Slot) -> u32 {
        let offset = self.staged.len();

        self.staged.extend_from_slice(bytemuck::bytes_of(slot));
        self.staged.resize(offset + Self::STRIDE, 0);

        offset as u32
    }

    pub(crate) fn upload(&mut self, queue: &wgpu::Queue) {
        if !self.staged.is_empty() {
            queue.write_buffer(&self.buffer, 0, &self.staged);
            self.staged.clear();
        }
    }

    pub(crate) fn binding(&self) -> wgpu::BindingResource<'_> {
        wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: &self.buffer,
            offset: 0,
            size: NonZeroU64::new(size_of::<Slot>() as u64),
        })
    }

    fn buffer_of(device: &wgpu::Device, label: &str, capacity: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (capacity.max(1) * Self::STRIDE) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
}
