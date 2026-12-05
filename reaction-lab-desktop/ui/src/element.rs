use std::rc::Rc;

use accesskit::Role;
use taffy::prelude::{
    AlignItems, AlignSelf, Dimension, Display, FlexDirection, FlexWrap, JustifyContent, LengthPercentage,
    LengthPercentageAuto, Position, Rect, Size, Style,
};
use taffy::prelude::{GridPlacement, Line, TaffyGridLine, TaffyGridSpan, TrackSizingFunction};
use taffy::{Overflow, Point};
use winit::window::CursorIcon;

use crate::access::Access;
use crate::behavior::Behavior;
use crate::border::Border;
use crate::box_shadow::BoxShadow;
use crate::content::Content;
use crate::drawing::Drawing;
use crate::element_key::ElementKey;
use crate::icon_mark::IconMark;
use crate::key_press::KeyPress;
use crate::live_region::LiveRegion;
use crate::numeric_value::NumericValue;
use crate::paint::Paint;
use crate::rgba::Rgba;
use crate::slide_phase::SlidePhase;
use crate::text_block::TextBlock;
use crate::text_field::TextField;
use crate::transition::Transition;

#[derive(Clone)]
pub struct Element<Message> {
    pub(crate) key: Option<ElementKey>,
    pub(crate) style: Style,
    pub(crate) paint: Paint,
    pub(crate) hover_paint: Option<Paint>,
    pub(crate) pressed_paint: Option<Paint>,
    pub(crate) focus_paint: Option<Paint>,
    pub(crate) color: Option<Rgba>,
    pub(crate) hover_color: Option<Rgba>,
    pub(crate) content: Content<Message>,
    pub(crate) children: Vec<Element<Message>>,
    pub(crate) behavior: Behavior<Message>,
    pub(crate) access: Access,
    pub(crate) transition: Option<Transition>,
    pub(crate) enter: Option<(Paint, Transition)>,
    pub(crate) layer: bool,
    pub(crate) hidden: bool,
    pub(crate) clips: bool,
    pub(crate) shift_share: (f32, f32),
    pub(crate) focus_from_parent: bool,
    pub(crate) scroll_gutter: f32,
}

impl<Message> Element<Message> {
    pub fn container() -> Self {
        Self {
            key: None,
            style: Style { flex_direction: FlexDirection::Column, position: Position::Relative, ..Style::DEFAULT },
            paint: Paint::default(),
            hover_paint: None,
            pressed_paint: None,
            focus_paint: None,
            color: None,
            hover_color: None,
            content: Content::Empty,
            children: Vec::new(),
            behavior: Behavior::default(),
            access: Access::default(),
            transition: None,
            enter: None,
            layer: false,
            hidden: false,
            clips: false,
            shift_share: (0.0, 0.0),
            focus_from_parent: false,
            scroll_gutter: 0.0,
        }
    }

    pub fn text(block: TextBlock) -> Self {
        Self { content: Content::Text(block), ..Self::container() }
    }

    pub fn icon(mark: IconMark) -> Self {
        let mut element = Self { content: Content::Icon(mark), ..Self::container() };

        element.style.size = Size { width: Dimension::length(mark.size), height: Dimension::length(mark.size) };
        element.style.flex_shrink = 0.0;
        element.access.hidden = true;

        element
    }

    pub fn drawing(drawing: Drawing) -> Self {
        Self { content: Content::Drawing(drawing), ..Self::container() }
    }

    pub fn field(field: TextField<Message>) -> Self {
        let mut element = Self { content: Content::Field(field), ..Self::container() };

        element.behavior.focusable = true;
        element.behavior.cursor = Some(CursorIcon::Text);
        element.access.role = Some(Role::TextInput);

        element
    }

    pub fn key(mut self, key: ElementKey) -> Self {
        self.key = Some(key);

        self
    }

    pub fn child(mut self, child: Element<Message>) -> Self {
        self.children.push(child);

        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = Element<Message>>) -> Self {
        self.children.extend(children);

        self
    }

    pub fn maybe(self, child: Option<Element<Message>>) -> Self {
        match child {
            Some(child) => self.child(child),
            None => self,
        }
    }

    pub fn row(mut self) -> Self {
        self.style.flex_direction = FlexDirection::Row;

        self
    }

    pub fn column(mut self) -> Self {
        self.style.flex_direction = FlexDirection::Column;

        self
    }

    pub fn wrapping(mut self) -> Self {
        self.style.flex_wrap = FlexWrap::Wrap;

        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.style.gap = Size { width: LengthPercentage::length(gap), height: LengthPercentage::length(gap) };

        self
    }

    pub fn gaps(mut self, row_gap: f32, column_gap: f32) -> Self {
        self.style.gap =
            Size { width: LengthPercentage::length(column_gap), height: LengthPercentage::length(row_gap) };

        self
    }

    pub fn padding(self, padding: f32) -> Self {
        self.padding_sides(padding, padding, padding, padding)
    }

    pub fn padding_axes(self, vertical: f32, horizontal: f32) -> Self {
        self.padding_sides(vertical, horizontal, vertical, horizontal)
    }

    pub fn padding_sides(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.style.padding = Rect {
            top: LengthPercentage::length(top),
            right: LengthPercentage::length(right),
            bottom: LengthPercentage::length(bottom),
            left: LengthPercentage::length(left),
        };

        self
    }

    pub fn margin_sides(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.style.margin = Rect {
            top: LengthPercentageAuto::length(top),
            right: LengthPercentageAuto::length(right),
            bottom: LengthPercentageAuto::length(bottom),
            left: LengthPercentageAuto::length(left),
        };

        self
    }

    pub fn margin_top_auto(mut self) -> Self {
        self.style.margin.top = LengthPercentageAuto::auto();

        self
    }

    pub fn margin_left_auto(mut self) -> Self {
        self.style.margin.left = LengthPercentageAuto::auto();

        self
    }

    pub fn border_width(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.style.border = Rect {
            top: LengthPercentage::length(top),
            right: LengthPercentage::length(right),
            bottom: LengthPercentage::length(bottom),
            left: LengthPercentage::length(left),
        };

        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.style.size.width = Dimension::length(width);

        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.style.size.height = Dimension::length(height);

        self
    }

    pub fn size(self, width: f32, height: f32) -> Self {
        self.width(width).height(height)
    }

    pub fn width_percent(mut self, share: f32) -> Self {
        self.style.size.width = Dimension::percent(share);

        self
    }

    pub fn height_percent(mut self, share: f32) -> Self {
        self.style.size.height = Dimension::percent(share);

        self
    }

    pub fn fill_width(self) -> Self {
        self.width_percent(1.0)
    }

    pub fn fill_height(self) -> Self {
        self.height_percent(1.0)
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.style.min_size.width = LengthPercentageAuto::length(width);

        self
    }

    pub fn min_height(mut self, height: f32) -> Self {
        self.style.min_size.height = LengthPercentageAuto::length(height);

        self
    }

    pub fn max_width(mut self, width: f32) -> Self {
        self.style.max_size.width = LengthPercentageAuto::length(width);

        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.style.max_size.height = LengthPercentageAuto::length(height);

        self
    }

    pub fn max_width_percent(mut self, share: f32) -> Self {
        self.style.max_size.width = LengthPercentageAuto::percent(share);

        self
    }

    pub fn min_height_percent(mut self, share: f32) -> Self {
        self.style.min_size.height = LengthPercentageAuto::percent(share);

        self
    }

    pub fn max_height_percent(mut self, share: f32) -> Self {
        self.style.max_size.height = LengthPercentageAuto::percent(share);

        self
    }

    pub fn min_width_zero(mut self) -> Self {
        self.style.min_size.width = LengthPercentageAuto::length(0.0);

        self
    }

    pub fn min_height_zero(mut self) -> Self {
        self.style.min_size.height = LengthPercentageAuto::length(0.0);

        self
    }

    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        self.style.aspect_ratio = Some(ratio);

        self
    }

    pub fn grow(mut self, grow: f32) -> Self {
        self.style.flex_grow = grow;

        self
    }

    pub fn shrink(mut self, shrink: f32) -> Self {
        self.style.flex_shrink = shrink;

        self
    }

    pub fn basis(mut self, basis: f32) -> Self {
        self.style.flex_basis = Dimension::length(basis);

        self
    }

    pub fn align_items(mut self, alignment: AlignItems) -> Self {
        self.style.align_items = alignment;

        self
    }

    pub fn center_items(self) -> Self {
        self.align_items(AlignItems::CENTER)
    }

    pub fn align_self(mut self, alignment: AlignSelf) -> Self {
        self.style.align_self = Some(alignment);

        self
    }

    pub fn justify(mut self, justification: JustifyContent) -> Self {
        self.style.justify_content = justification;

        self
    }

    pub fn centered(self) -> Self {
        self.center_items().justify(JustifyContent::CENTER)
    }

    pub fn space_between(self) -> Self {
        self.justify(JustifyContent::SPACE_BETWEEN)
    }

    pub fn absolute(mut self) -> Self {
        self.style.position = Position::Absolute;

        self
    }

    pub fn inset(mut self, top: Option<f32>, right: Option<f32>, bottom: Option<f32>, left: Option<f32>) -> Self {
        let length = |side: Option<f32>| side.map_or(LengthPercentageAuto::auto(), LengthPercentageAuto::length);

        self.style.inset = Rect { top: length(top), right: length(right), bottom: length(bottom), left: length(left) };

        self
    }

    pub fn inset_percent(
        mut self,
        top: Option<f32>,
        right: Option<f32>,
        bottom: Option<f32>,
        left: Option<f32>,
    ) -> Self {
        let side = |share: Option<f32>| share.map_or(LengthPercentageAuto::auto(), LengthPercentageAuto::percent);

        self.style.inset = Rect { top: side(top), right: side(right), bottom: side(bottom), left: side(left) };

        self
    }

    pub fn left_percent(mut self, share: f32) -> Self {
        self.style.inset.left = LengthPercentageAuto::percent(share);

        self
    }

    pub fn top_percent(mut self, share: f32) -> Self {
        self.style.inset.top = LengthPercentageAuto::percent(share);

        self
    }

    pub fn shift_by_own_size(mut self, horizontal_share: f32, vertical_share: f32) -> Self {
        self.shift_share = (horizontal_share, vertical_share);

        self
    }

    pub fn cover(self) -> Self {
        self.absolute().inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    }

    pub fn grid(mut self, columns: Vec<TrackSizingFunction>, rows: Vec<TrackSizingFunction>) -> Self {
        self.style.display = Display::Grid;
        self.style.grid_template_columns = columns.into_iter().map(Into::into).collect();
        self.style.grid_template_rows = rows.into_iter().map(Into::into).collect();

        self
    }

    pub fn auto_fill_columns(mut self, minimum_width: f32) -> Self {
        self.style.display = Display::Grid;
        self.style.grid_template_columns = vec![taffy::style_helpers::repeat(
            taffy::RepetitionCount::AutoFill,
            vec![taffy::style_helpers::minmax(
                taffy::style_helpers::length(minimum_width),
                taffy::style_helpers::fr(1.0),
            )],
        )];

        self
    }

    pub fn auto_rows(mut self, rows: Vec<TrackSizingFunction>) -> Self {
        self.style.grid_auto_rows = rows;

        self
    }

    pub fn grid_cell(mut self, column: i16, row: i16) -> Self {
        self.style.grid_column = Line { start: GridPlacement::from_line_index(column), end: GridPlacement::Auto };
        self.style.grid_row = Line { start: GridPlacement::from_line_index(row), end: GridPlacement::Auto };

        self
    }

    pub fn grid_column_span(mut self, start: i16, span: u16) -> Self {
        self.style.grid_column =
            Line { start: GridPlacement::from_line_index(start), end: GridPlacement::from_span(span) };

        self
    }

    pub fn display_none(mut self) -> Self {
        self.style.display = Display::None;

        self
    }

    pub fn paint(mut self, paint: Paint) -> Self {
        self.paint = paint;

        self
    }

    pub fn background(mut self, color: Rgba) -> Self {
        self.paint.background = Some(color);

        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.paint = self.paint.radius(radius);

        self
    }

    pub fn border(mut self, border: Border) -> Self {
        self.style.border = Rect {
            top: LengthPercentage::length(border.top),
            right: LengthPercentage::length(border.right),
            bottom: LengthPercentage::length(border.bottom),
            left: LengthPercentage::length(border.left),
        };
        self.paint.border = Some(border);

        self
    }

    pub fn shadows(mut self, shadows: &[BoxShadow]) -> Self {
        self.paint.shadows.extend_from_slice(shadows);

        self
    }

    pub fn glass(mut self) -> Self {
        self.paint.glass = true;

        self
    }

    pub fn opacity(mut self, opacity: f32) -> Self {
        self.paint.opacity = opacity;

        self
    }

    pub fn hover(mut self, paint: Paint) -> Self {
        self.hover_paint = Some(paint);

        self
    }

    pub fn pressed(mut self, paint: Paint) -> Self {
        self.pressed_paint = Some(paint);

        self
    }

    pub fn parent_focus_ring(mut self, paint: Paint) -> Self {
        self.focus_paint = Some(paint);
        self.focus_from_parent = true;

        self
    }

    pub fn focus_ring(mut self, paint: Paint) -> Self {
        self.focus_paint = Some(paint);

        self
    }

    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);

        self
    }

    pub fn hover_color(mut self, color: Rgba) -> Self {
        self.hover_color = Some(color);

        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = Some(transition);

        self
    }

    pub fn enter_from(mut self, paint: Paint, transition: Transition) -> Self {
        self.enter = Some((paint, transition));

        self
    }

    pub fn layer(mut self) -> Self {
        self.layer = true;

        self
    }

    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;

        self
    }

    pub fn clip(mut self) -> Self {
        self.clips = true;
        self.style.overflow = Point { x: Overflow::Hidden, y: Overflow::Hidden };

        self
    }

    pub fn scroll_gutter(mut self, width: f32) -> Self {
        self.scroll_gutter = width;

        self
    }

    pub fn scroll_vertically(mut self) -> Self {
        self.clips = true;
        self.behavior.scrolls = true;
        self.style.overflow = Point { x: Overflow::Hidden, y: Overflow::Scroll };
        self.style.scrollbar_width = 0.0;

        self
    }

    pub fn on_click(mut self, message: Message) -> Self {
        self.behavior.on_click = Some(message);
        self.behavior.cursor.get_or_insert(CursorIcon::Pointer);

        self
    }

    pub fn on_hover(mut self, handler: impl Fn(bool) -> Message + 'static) -> Self {
        self.behavior.on_hover = Some(Rc::new(handler));

        self
    }

    pub fn on_key(mut self, handler: impl Fn(&KeyPress) -> Option<Message> + 'static) -> Self {
        self.behavior.on_key = Some(Rc::new(handler));

        self
    }

    pub fn on_slide(mut self, inset: f32, handler: impl Fn(f32, SlidePhase) -> Message + 'static) -> Self {
        self.behavior.on_slide = Some(Rc::new(handler));
        self.behavior.slide_inset = inset;

        self
    }

    pub fn on_track(mut self, handler: impl Fn(Option<f32>) -> Message + 'static) -> Self {
        self.behavior.on_track = Some(Rc::new(handler));

        self
    }

    pub fn numeric(mut self, value: f64, minimum: f64, maximum: f64, step: f64) -> Self {
        self.access.numeric = Some(NumericValue { value, minimum, maximum, step });

        self
    }

    pub fn on_dismiss(mut self, message: Message) -> Self {
        self.behavior.on_dismiss = Some(message);

        self
    }

    pub fn focusable(mut self) -> Self {
        self.behavior.focusable = true;

        self
    }

    pub fn autofocus(mut self) -> Self {
        self.behavior.autofocus = true;

        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.behavior.disabled = disabled;

        if disabled {
            self.behavior.cursor = None;
        }

        self
    }

    pub fn modal(mut self) -> Self {
        self.behavior.modal = true;
        self.access.modal = true;

        self
    }

    pub fn pointer_through(mut self) -> Self {
        self.behavior.pointer_through = true;

        self
    }

    pub fn cursor(mut self, cursor: CursorIcon) -> Self {
        self.behavior.cursor = Some(cursor);

        self
    }

    pub fn role(mut self, role: Role) -> Self {
        self.access.role = Some(role);

        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.access.label = Some(label.into());

        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.access.description = Some(description.into());

        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.access.value = Some(value.into());

        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.access.expanded = Some(expanded);

        self
    }

    pub fn toggled(mut self, toggled: bool) -> Self {
        self.access.toggled = Some(toggled);

        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.access.selected = Some(selected);

        self
    }

    pub fn live(mut self, live: LiveRegion) -> Self {
        self.access.live = Some(live);

        self
    }

    pub fn access_hidden(mut self) -> Self {
        self.access.hidden = true;

        self
    }

    pub fn active_descendant(mut self, key: Option<ElementKey>) -> Self {
        self.access.active_descendant = key;

        self
    }

    pub fn controls(mut self, key: ElementKey) -> Self {
        self.access.controls = Some(key);

        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.access.keyboard_shortcut = Some(shortcut.into());

        self
    }
}
