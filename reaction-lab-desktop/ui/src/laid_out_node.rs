use crate::access::Access;
use crate::behavior::Behavior;
use crate::element_key::ElementKey;
use crate::laid_out_content::LaidOutContent;
use crate::paint::Paint;
use crate::rgba::Rgba;
use crate::transition::Transition;
use crate::ui_rect::UiRect;

pub(crate) struct LaidOutNode<Message> {
    pub(crate) identity: ElementKey,
    pub(crate) parent: Option<usize>,
    pub(crate) rect: UiRect,
    pub(crate) content_rect: UiRect,
    pub(crate) clip: UiRect,
    pub(crate) layer: usize,
    pub(crate) paint: Paint,
    pub(crate) hover_paint: Option<Paint>,
    pub(crate) pressed_paint: Option<Paint>,
    pub(crate) focus_paint: Option<Paint>,
    pub(crate) color: Option<Rgba>,
    pub(crate) hover_color: Option<Rgba>,
    pub(crate) content: LaidOutContent<Message>,
    pub(crate) behavior: Behavior<Message>,
    pub(crate) access: Access,
    pub(crate) transition: Option<Transition>,
    pub(crate) enter: Option<(Paint, Transition)>,
    pub(crate) hidden: bool,
    pub(crate) scroll_extent: Option<f32>,
    pub(crate) focus_from_parent: bool,
    pub(crate) scroll_gutter: f32,
}
