use reaction_lab_ui::{DesignTokens, Element, TextBlock};

use crate::element_category::ElementCategory;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;

pub(crate) struct ElementTileView;

impl ElementTileView {
    pub(crate) fn small(style: &ShellStyle, symbol: &str, category: ElementCategory) -> Element<LabMessage> {
        Self::build(style, symbol, category, 20.0, DesignTokens::RADIUS_XS, DesignTokens::TEXT_2XS)
    }

    pub(crate) fn large(style: &ShellStyle, symbol: &str, category: ElementCategory) -> Element<LabMessage> {
        Self::build(style, symbol, category, 48.0, DesignTokens::RADIUS_MD, DesignTokens::TEXT_2XL)
    }

    fn build(
        style: &ShellStyle,
        symbol: &str,
        category: ElementCategory,
        side: f32,
        radius: f32,
        font_size: f32,
    ) -> Element<LabMessage> {
        Element::container()
            .size(side, side)
            .shrink(0.0)
            .center_items()
            .centered()
            .background(style.colors.category(category))
            .radius(radius)
            .color(style.colors.cat_ink)
            .maybe(
                (!symbol.is_empty()).then(|| {
                    Element::text(TextBlock::plain(symbol, style.sans(font_size, 1.0).weight(600)).single_line())
                }),
            )
    }
}
