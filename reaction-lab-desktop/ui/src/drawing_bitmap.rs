use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct DrawingBitmap {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) premultiplied: Arc<[u8]>,
    pub(crate) content_hash: u64,
}

impl DrawingBitmap {
    pub fn from_straight_rgba(width: u32, height: u32, rgba: &[u8]) -> Option<Self> {
        if rgba.len() != width as usize * height as usize * 4 {
            return None;
        }

        let premultiplied: Arc<[u8]> = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|pixel| {
                let scale = |channel: u8| ((u16::from(channel) * u16::from(pixel[3]) + 127) / 255) as u8;

                [scale(pixel[0]), scale(pixel[1]), scale(pixel[2]), pixel[3]]
            })
            .collect();
        let mut hasher = DefaultHasher::new();

        (width, height).hash(&mut hasher);
        premultiplied.hash(&mut hasher);

        Some(Self { width, height, premultiplied, content_hash: hasher.finish() })
    }
}
