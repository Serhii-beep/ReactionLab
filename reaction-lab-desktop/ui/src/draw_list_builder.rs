use std::collections::HashMap;

use cosmic_text::Buffer;

use crate::draw_list::DrawList;
use crate::drawing_draw::DrawingDraw;
use crate::element_key::ElementKey;
use crate::field_display::FieldDisplay;
use crate::field_state::FieldState;
use crate::frame_node::FrameNode;
use crate::icon_instance::IconInstance;
use crate::laid_out_content::LaidOutContent;
use crate::laid_out_node::LaidOutNode;
use crate::placed_text::PlacedText;
use crate::rect_instance::RectInstance;
use crate::rgba::Rgba;
use crate::scrollbar_geometry::ScrollbarGeometry;
use crate::shadow_instance::ShadowInstance;
use crate::text_cache::TextCache;
use crate::text_layouter::TextLayouter;
use crate::text_masks::TextMasks;
use crate::ui_rect::UiRect;

pub(crate) struct DrawListBuilder<'a> {
    pub(crate) text: &'a TextCache,
    pub(crate) fields: &'a HashMap<ElementKey, FieldState>,
    pub(crate) scroll_offsets: &'a HashMap<ElementKey, f32>,
    pub(crate) scale: f32,
    pub(crate) viewport: UiRect,
}

impl DrawListBuilder<'_> {
    const SCROLLBAR_COLOR: Rgba = Rgba { red: 0.5, green: 0.5, blue: 0.5, alpha: 0.45 };
    const DARK_TEXT_EXPONENT: f32 = 1.2;
    const LIGHT_TEXT_EXPONENT: f32 = 0.55;
    const DARK_TEXT_LUMINANCE: f32 = 0.25;
    const LIGHT_TEXT_LUMINANCE: f32 = 0.6;

    pub(crate) fn build<Message>(
        &self,
        nodes: &[LaidOutNode<Message>],
        frames: &[FrameNode],
        masks: &mut TextMasks<'_>,
    ) -> DrawList {
        let mut list = DrawList::default();
        let scale = self.scale;

        for (node, frame) in nodes.iter().zip(frames) {
            let clip = frame.clip.scaled(scale).intersection(&self.viewport);

            if !frame.visible || clip.is_empty() {
                continue;
            }

            list.ensure_layer(node.layer);

            let rect = frame.rect.scaled(scale);
            let unit = scale * frame.scale;
            let opacity = frame.opacity;
            let paint = &frame.paint;
            let radii =
                paint.radii.clamped_to(frame.rect.width / frame.scale, frame.rect.height / frame.scale).scaled(unit);
            let clip_array = [clip.left, clip.top, clip.width, clip.height];

            for shadow in paint.shadows.iter().rev() {
                let spread = shadow.spread * unit;
                let shadow_rect = rect.moved(shadow.offset_left * unit, shadow.offset_top * unit).expanded(spread);

                list.shadows[node.layer].push(ShadowInstance {
                    shadow_rect: [shadow_rect.left, shadow_rect.top, shadow_rect.width, shadow_rect.height],
                    shadow_radii: radii
                        .to_array()
                        .map(|radius| if radius > 0.0 { radius + spread } else { spread.max(0.0) }),
                    color: shadow.color.faded(opacity).to_array(),
                    clip: clip_array,
                    hole_rect: [rect.left, rect.top, rect.width, rect.height],
                    hole_radii: radii.to_array(),
                    blur: [shadow.blur * unit / 2.0, 0.0, 0.0, 0.0],
                });
            }

            if paint.background.is_some() || paint.border.is_some() || paint.glass {
                list.glass |= paint.glass;
                list.rects[node.layer].push(RectInstance {
                    rect: [rect.left, rect.top, rect.width, rect.height],
                    radii: radii.to_array(),
                    border_widths: paint.border.map_or([0.0; 4], |border| border.widths().map(|width| width * unit)),
                    fill: paint.background.unwrap_or(Rgba::TRANSPARENT).faded(opacity).to_array(),
                    border_color: paint
                        .border
                        .map_or(Rgba::TRANSPARENT, |border| border.color)
                        .faded(opacity)
                        .to_array(),
                    clip: clip_array,
                    flags: [if paint.glass { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0],
                });
            }

            match &node.content {
                LaidOutContent::Empty => {}
                LaidOutContent::Drawing(drawing) => {
                    let bleed = drawing.bleed * frame.scale;
                    let content = frame.content_rect.expanded(bleed).scaled(scale);
                    let left = content.left.round();
                    let top = content.top.round();

                    list.drawings[node.layer].push(DrawingDraw {
                        drawing: drawing.clone(),
                        rect: UiRect::new(
                            left,
                            top,
                            (content.right() - left).round().max(1.0),
                            (content.bottom() - top).round().max(1.0),
                        ),
                        clip,
                        opacity,
                        unit,
                    });
                }
                LaidOutContent::Icon(mark) => {
                    let size = (mark.size * unit).round().max(1.0);
                    let left = (rect.left + (rect.width - size) / 2.0).round();
                    let top = (rect.top + (rect.height - size) / 2.0).round();

                    if let Some(region) = masks.atlas.icon(masks.queue, mark.name, size as u32) {
                        list.icons[node.layer].push(IconInstance {
                            rect: [left, top, size, size],
                            atlas_origin: [region.left as f32, region.top as f32, 1.0, 0.0],
                            color: mark.color.unwrap_or(frame.color).faded(opacity).to_array(),
                            clip: clip_array,
                        });
                    }
                }
                LaidOutContent::Text { hash, width, .. } => {
                    if let Some(buffer) = self.text.get(*hash, *width) {
                        let content = frame.content_rect.scaled(scale);
                        let placed = PlacedText {
                            left: content.left,
                            top: content.top,
                            unit,
                            color: frame.color.faded(opacity),
                            opacity,
                            clip,
                        };

                        Self::push_glyphs(&mut list.icons[node.layer], buffer, placed, masks);
                    }
                }
                LaidOutContent::Field(field) => {
                    let state = self.fields.get(&node.identity);
                    let (block, _) = FieldDisplay::block_of(field, state);
                    let hash = TextLayouter::hash_of(&block);
                    let content = frame.content_rect.scaled(scale);
                    let field_clip = clip.intersection(&content.expanded(unit));

                    if let Some(buffer) = self.text.get(hash, None) {
                        let scroll = state.map_or(0.0, |state| state.scroll) * unit;
                        let line_top = content.top + (content.height - field.style.line_height * unit) / 2.0;

                        if frame.focused
                            && let Some(state) = state
                        {
                            let (start, end) = state.selection();
                            let start_left = content.left - scroll + FieldDisplay::caret_left(buffer, start) * unit;
                            let end_left = content.left - scroll + FieldDisplay::caret_left(buffer, end) * unit;
                            let line_height = field.style.line_height * unit;

                            if start != end {
                                list.rects[node.layer].push(Self::plain_rect(
                                    UiRect::new(start_left, line_top, end_left - start_left, line_height),
                                    field.selection_color.faded(opacity),
                                    field_clip,
                                ));
                            }

                            let caret_left =
                                content.left - scroll + FieldDisplay::caret_left(buffer, state.caret) * unit;

                            list.rects[node.layer].push(Self::plain_rect(
                                UiRect::new(caret_left.round(), line_top, unit.round().max(1.0), line_height),
                                field.caret_color.faded(opacity),
                                field_clip,
                            ));
                        }

                        let placed = PlacedText {
                            left: content.left - scroll,
                            top: line_top,
                            unit,
                            color: frame.color.faded(opacity),
                            opacity,
                            clip: field_clip,
                        };

                        Self::push_glyphs(&mut list.icons[node.layer], buffer, placed, masks);
                    }
                }
            }

            if let Some(extent) = node.scroll_extent.filter(|extent| *extent > 0.5) {
                let offset = self.scroll_offsets.get(&node.identity).copied().unwrap_or(0.0).clamp(0.0, extent);
                let thumb = ScrollbarGeometry::thumb(frame.rect, frame.scale, extent, offset).scaled(scale);
                let mut instance = Self::plain_rect(thumb, Self::SCROLLBAR_COLOR.faded(opacity), clip);

                instance.radii = [ScrollbarGeometry::WIDTH * unit / 2.0; 4];
                list.rects[node.layer].push(instance);
            }
        }

        list
    }

    fn plain_rect(rect: UiRect, color: Rgba, clip: UiRect) -> RectInstance {
        RectInstance {
            rect: [rect.left, rect.top, rect.width, rect.height],
            fill: color.to_array(),
            clip: [clip.left, clip.top, clip.width, clip.height],
            ..RectInstance::default()
        }
    }

    fn push_glyphs(instances: &mut Vec<IconInstance>, buffer: &Buffer, placed: PlacedText, masks: &mut TextMasks<'_>) {
        let clip = [placed.clip.left, placed.clip.top, placed.clip.width, placed.clip.height];

        for run in buffer.layout_runs() {
            let line_top = (run.line_y * placed.unit).round() as i32;

            for glyph in run.glyphs {
                let physical = glyph.physical((placed.left, placed.top), placed.unit);
                let Some(region) = masks.atlas.glyph(masks.queue, masks.fonts, physical.cache_key) else {
                    continue;
                };
                let color = glyph.color_opt.map_or(placed.color, |color| {
                    Rgba::from_bytes([color.r(), color.g(), color.b(), color.a()]).faded(placed.opacity)
                });
                let left = physical.x + region.placement_left;
                let top = line_top + physical.y - region.placement_top;

                instances.push(IconInstance {
                    rect: [left as f32, top as f32, region.width as f32, region.height as f32],
                    atlas_origin: [region.left as f32, region.top as f32, Self::coverage_exponent(color), 0.0],
                    color: color.to_array(),
                    clip,
                });
            }
        }
    }

    fn coverage_exponent(color: Rgba) -> f32 {
        let luminance = 0.2126 * color.red + 0.7152 * color.green + 0.0722 * color.blue;
        let lightness = ((luminance - Self::DARK_TEXT_LUMINANCE)
            / (Self::LIGHT_TEXT_LUMINANCE - Self::DARK_TEXT_LUMINANCE))
            .clamp(0.0, 1.0);
        let blend = lightness * lightness * (3.0 - 2.0 * lightness);

        Self::DARK_TEXT_EXPONENT + (Self::LIGHT_TEXT_EXPONENT - Self::DARK_TEXT_EXPONENT) * blend
    }
}
