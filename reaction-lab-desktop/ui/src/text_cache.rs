use std::collections::HashMap;

use cosmic_text::Buffer;

use crate::font_library::FontLibrary;
use crate::text_block::TextBlock;
use crate::text_layouter::TextLayouter;

#[derive(Default)]
pub(crate) struct TextCache {
    buffers: HashMap<(u64, u32), (Buffer, u64)>,
    generation: u64,
}

impl TextCache {
    const KEPT_GENERATIONS: u64 = 4;

    pub(crate) fn begin_generation(&mut self) {
        self.generation += 1;

        let oldest = self.generation.saturating_sub(Self::KEPT_GENERATIONS);

        self.buffers.retain(|_, (_, used)| *used >= oldest);
    }

    pub(crate) fn measure(
        &mut self,
        fonts: &mut FontLibrary,
        block: &TextBlock,
        hash: u64,
        width: Option<f32>,
    ) -> (f32, f32, Option<f32>) {
        let buffer = self.buffer(fonts, block, hash, width);
        let (measured_width, measured_height) = TextLayouter::extent_of(buffer);

        (measured_width, measured_height, TextLayouter::first_baseline_of(buffer))
    }

    pub(crate) fn buffer(
        &mut self,
        fonts: &mut FontLibrary,
        block: &TextBlock,
        hash: u64,
        width: Option<f32>,
    ) -> &Buffer {
        let key = (hash, width.map_or(u32::MAX, f32::to_bits));
        let generation = self.generation;
        let entry =
            self.buffers.entry(key).or_insert_with(|| (TextLayouter::buffer_of(fonts, block, width), generation));

        entry.1 = generation;

        &entry.0
    }

    pub(crate) fn get(&self, hash: u64, width: Option<f32>) -> Option<&Buffer> {
        self.buffers.get(&(hash, width.map_or(u32::MAX, f32::to_bits))).map(|(buffer, _)| buffer)
    }
}
