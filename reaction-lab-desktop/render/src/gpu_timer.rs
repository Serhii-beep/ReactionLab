use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

struct Readback {
    buffer: wgpu::Buffer,
    state: Arc<AtomicU8>,
    frame: u64,
}

pub(crate) struct GpuTimer {
    query_set: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    readbacks: Vec<Readback>,
    tick_milliseconds: f64,
    frames_mapped: u64,
    latest_frame: u64,
    last_milliseconds: Option<f64>,
}

impl GpuTimer {
    const FREE: u8 = 0;
    const MAPPING: u8 = 1;
    const MAPPED: u8 = 2;
    const READBACKS: usize = 3;
    const TIMESTAMPS_SIZE: u64 = 2 * size_of::<u64>() as u64;

    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }

        let readbacks = (0..Self::READBACKS)
            .map(|_| Readback {
                buffer: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("gpu time readback"),
                    size: Self::TIMESTAMPS_SIZE,
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
                state: Arc::new(AtomicU8::new(Self::FREE)),
                frame: 0,
            })
            .collect();

        Some(Self {
            query_set: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("gpu time"),
                ty: wgpu::QueryType::Timestamp,
                count: 2,
            }),
            resolved: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("gpu time resolved"),
                size: Self::TIMESTAMPS_SIZE,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            readbacks,
            tick_milliseconds: f64::from(queue.get_timestamp_period()) / 1_000_000.0,
            frames_mapped: 0,
            latest_frame: 0,
            last_milliseconds: None,
        })
    }

    pub(crate) fn last_milliseconds(&self) -> Option<f64> {
        self.last_milliseconds
    }

    pub(crate) fn collect(&mut self, device: &wgpu::Device) {
        let _ = device.poll(wgpu::PollType::Poll);

        for readback in &self.readbacks {
            if readback.state.load(Ordering::Acquire) != Self::MAPPED {
                continue;
            }

            if let Ok(bytes) = readback.buffer.get_mapped_range(..) {
                let start = u64::from_le_bytes(bytes[0..8].try_into().unwrap_or_default());
                let end = u64::from_le_bytes(bytes[8..16].try_into().unwrap_or_default());

                if end > start && readback.frame > self.latest_frame {
                    self.latest_frame = readback.frame;
                    self.last_milliseconds = Some((end - start) as f64 * self.tick_milliseconds);
                }
            }

            readback.buffer.unmap();
            readback.state.store(Self::FREE, Ordering::Release);
        }
    }

    pub(crate) fn free_readback(&self) -> Option<usize> {
        self.readbacks.iter().position(|readback| readback.state.load(Ordering::Acquire) == Self::FREE)
    }

    pub(crate) fn first_pass(&self) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites {
            query_set: &self.query_set,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: None,
        }
    }

    pub(crate) fn last_pass(&self) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites {
            query_set: &self.query_set,
            beginning_of_pass_write_index: None,
            end_of_pass_write_index: Some(1),
        }
    }

    pub(crate) fn resolve(&self, encoder: &mut wgpu::CommandEncoder, readback: usize) {
        encoder.resolve_query_set(&self.query_set, 0..2, &self.resolved, 0);
        encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.readbacks[readback].buffer, 0, Self::TIMESTAMPS_SIZE);
    }

    pub(crate) fn map(&mut self, readback: usize) {
        let state = Arc::clone(&self.readbacks[readback].state);

        self.frames_mapped += 1;
        self.readbacks[readback].frame = self.frames_mapped;
        state.store(Self::MAPPING, Ordering::Release);
        self.readbacks[readback].buffer.map_async(wgpu::MapMode::Read, .., move |result| {
            state.store(if result.is_ok() { Self::MAPPED } else { Self::FREE }, Ordering::Release);
        });
    }
}
