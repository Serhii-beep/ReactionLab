use std::hash::{Hash, Hasher};

use cosmic_text::{Align, Ellipsize, EllipsizeHeightLimit, FeatureTag, FontFeatures, LetterSpacing};
use cosmic_text::{Attrs, Buffer, Color, Family, Metrics, Shaping, Weight, Wrap};

use crate::font_family::FontFamily;
use crate::font_library::FontLibrary;
use crate::text_alignment::TextAlignment;
use crate::text_block::TextBlock;
use crate::text_style::TextStyle;

pub(crate) struct TextLayouter;

impl TextLayouter {
    pub(crate) fn buffer_of(fonts: &mut FontLibrary, block: &TextBlock, width: Option<f32>) -> Buffer {
        let Some(first) = block.first_style() else {
            return Buffer::new_empty(Metrics::new(1.0, 1.0));
        };
        let mut buffer = Buffer::new(&mut fonts.system, Metrics::new(first.size, block.line_height()));
        let alignment = match block.alignment {
            TextAlignment::Start => None,
            TextAlignment::Center => Some(Align::Center),
            TextAlignment::End => Some(Align::End),
        };

        buffer.set_wrap(if block.wraps { Wrap::WordOrGlyph } else { Wrap::None });

        if block.ellipsis {
            buffer.set_ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1)));
        }

        buffer.set_size(width, None);
        buffer.set_rich_text(
            block.spans.iter().map(|span| (span.text.as_str(), Self::attrs_of(&span.style))),
            &Self::attrs_of(first),
            Shaping::Advanced,
            alignment,
        );
        buffer.shape_until_scroll(&mut fonts.system, false);

        buffer
    }

    pub(crate) fn attrs_of(style: &TextStyle) -> Attrs<'static> {
        let family = match style.family {
            FontFamily::Sans => FontLibrary::SANS_FAMILY,
            FontFamily::Mono => FontLibrary::MONO_FAMILY,
        };
        let mut attrs = Attrs::new()
            .family(Family::Name(family))
            .weight(Weight(style.weight))
            .metrics(Metrics::new(style.size, style.line_height));

        if let Some(color) = style.color {
            let [red, green, blue, alpha] = color.to_bytes();

            attrs = attrs.color(Color::rgba(red, green, blue, alpha));
        }

        if style.letter_spacing != 0.0 {
            attrs.letter_spacing_opt = Some(LetterSpacing(style.letter_spacing));
        }

        if style.tabular_numbers {
            let mut features = FontFeatures::new();

            features.enable(FeatureTag::new(b"tnum"));
            attrs = attrs.font_features(features);
        }

        attrs
    }

    pub(crate) fn extent_of(buffer: &Buffer) -> (f32, f32) {
        buffer.layout_runs().fold((0.0, 0.0), |(width, height): (f32, f32), run| {
            (width.max(run.line_w), height.max(run.line_top + run.line_height))
        })
    }

    pub(crate) fn first_baseline_of(buffer: &Buffer) -> Option<f32> {
        buffer.layout_runs().next().map(|run| run.line_y)
    }

    pub(crate) fn hash_of(block: &TextBlock) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();

        for span in &block.spans {
            span.text.hash(&mut hasher);
            Self::hash_style(&span.style, &mut hasher);
        }

        block.alignment.hash(&mut hasher);
        block.wraps.hash(&mut hasher);
        block.ellipsis.hash(&mut hasher);

        hasher.finish()
    }

    fn hash_style(style: &TextStyle, hasher: &mut impl Hasher) {
        style.family.hash(hasher);
        style.size.to_bits().hash(hasher);
        style.weight.hash(hasher);
        style.line_height.to_bits().hash(hasher);
        style.color.map(|color| color.to_bytes()).hash(hasher);
        style.letter_spacing.to_bits().hash(hasher);
        style.tabular_numbers.hash(hasher);
        style.baseline.hash(hasher);
    }
}
