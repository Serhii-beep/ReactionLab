use crate::drawing_draw::DrawingDraw;
use crate::icon_instance::IconInstance;
use crate::rect_instance::RectInstance;
use crate::shadow_instance::ShadowInstance;

#[derive(Default)]
pub(crate) struct DrawList {
    pub(crate) shadows: Vec<Vec<ShadowInstance>>,
    pub(crate) rects: Vec<Vec<RectInstance>>,
    pub(crate) icons: Vec<Vec<IconInstance>>,
    pub(crate) drawings: Vec<Vec<DrawingDraw>>,
    pub(crate) glass: bool,
}

impl DrawList {
    pub(crate) fn ensure_layer(&mut self, layer: usize) {
        while self.rects.len() <= layer {
            self.shadows.push(Vec::new());
            self.rects.push(Vec::new());
            self.icons.push(Vec::new());
            self.drawings.push(Vec::new());
        }
    }
}
