use std::collections::HashMap;

use cosmic_text::{CacheKey, SwashContent};
use kurbo::{BezPath, PathEl};
use tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

use crate::font_library::FontLibrary;
use crate::icon_name::IconName;
use crate::mask_key::MaskKey;
use crate::mask_region::MaskRegion;

pub(crate) struct MaskAtlas {
    texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    regions: HashMap<MaskKey, Option<MaskRegion>>,
    cursor: (u32, u32),
    row_height: u32,
}

impl MaskAtlas {
    const SIDE: u32 = 1024;
    const PADDING: u32 = 1;
    const VIEW_BOX: f32 = 24.0;
    const STROKE_WIDTH: f32 = 2.0;

    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ui masks"),
            size: wgpu::Extent3d { width: Self::SIDE, height: Self::SIDE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        Self {
            view: texture.create_view(&wgpu::TextureViewDescriptor::default()),
            texture,
            regions: HashMap::new(),
            cursor: (0, 0),
            row_height: 0,
        }
    }

    pub(crate) fn icon(&mut self, queue: &wgpu::Queue, name: IconName, size: u32) -> Option<MaskRegion> {
        let key = MaskKey::Icon(name, size);

        if let Some(region) = self.regions.get(&key) {
            return *region;
        }

        let coverage = Self::rasterized_icon(name, size);

        self.place(queue, key, size, size, &coverage, (0, 0))
    }

    pub(crate) fn glyph(&mut self, queue: &wgpu::Queue, fonts: &mut FontLibrary, key: CacheKey) -> Option<MaskRegion> {
        let mask_key = MaskKey::Glyph(key);

        if let Some(region) = self.regions.get(&mask_key) {
            return *region;
        }

        let image = fonts.swash.get_image_uncached(&mut fonts.system, key);
        let Some(image) = image.filter(|image| image.content == SwashContent::Mask) else {
            self.regions.insert(mask_key, None);

            return None;
        };
        let placement = image.placement;

        self.place(queue, mask_key, placement.width, placement.height, &image.data, (placement.left, placement.top))
    }

    fn place(
        &mut self,
        queue: &wgpu::Queue,
        key: MaskKey,
        width: u32,
        height: u32,
        coverage: &[u8],
        (placement_left, placement_top): (i32, i32),
    ) -> Option<MaskRegion> {
        if width == 0 || height == 0 || coverage.len() < (width * height) as usize {
            self.regions.insert(key, None);

            return None;
        }

        if width + Self::PADDING > Self::SIDE || height + Self::PADDING > Self::SIDE {
            return None;
        }

        if self.cursor.0 + width + Self::PADDING > Self::SIDE {
            self.cursor = (0, self.cursor.1 + self.row_height + Self::PADDING);
            self.row_height = 0;
        }

        if self.cursor.1 + height + Self::PADDING > Self::SIDE {
            self.regions.clear();
            self.cursor = (0, 0);
            self.row_height = 0;
        }

        let (left, top) = self.cursor;

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x: left, y: top, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            coverage,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width), rows_per_image: Some(height) },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        self.cursor.0 += width + Self::PADDING;
        self.row_height = self.row_height.max(height);

        let region = MaskRegion { left, top, width, height, placement_left, placement_top };

        self.regions.insert(key, Some(region));

        Some(region)
    }

    fn rasterized_icon(name: IconName, size: u32) -> Vec<u8> {
        let Some(mut pixmap) = Pixmap::new(size.max(1), size.max(1)) else {
            return vec![0; (size * size) as usize];
        };
        let scale = size as f32 / Self::VIEW_BOX;
        let mut paint = Paint::default();
        let stroke = Stroke {
            width: Self::STROKE_WIDTH,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };

        paint.set_color_rgba8(255, 255, 255, 255);
        paint.anti_alias = true;

        for data in name.paths() {
            let Ok(path) = BezPath::from_svg(data) else {
                continue;
            };
            let mut builder = PathBuilder::new();

            for element in path.elements() {
                match *element {
                    PathEl::MoveTo(point) => builder.move_to(point.x as f32, point.y as f32),
                    PathEl::LineTo(point) => builder.line_to(point.x as f32, point.y as f32),
                    PathEl::QuadTo(control, point) => {
                        builder.quad_to(control.x as f32, control.y as f32, point.x as f32, point.y as f32);
                    }
                    PathEl::CurveTo(first, second, point) => builder.cubic_to(
                        first.x as f32,
                        first.y as f32,
                        second.x as f32,
                        second.y as f32,
                        point.x as f32,
                        point.y as f32,
                    ),
                    PathEl::ClosePath => builder.close(),
                }
            }

            if let Some(path) = builder.finish() {
                pixmap.stroke_path(&path, &paint, &stroke, Transform::from_scale(scale, scale), None);
            }
        }

        pixmap.pixels().iter().map(|pixel| pixel.alpha()).collect()
    }
}
