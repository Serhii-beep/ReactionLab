use crate::border::Border;
use crate::box_shadow::BoxShadow;
use crate::corner_radii::CornerRadii;
use crate::rgba::Rgba;

#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    pub background: Option<Rgba>,
    pub border: Option<Border>,
    pub radii: CornerRadii,
    pub shadows: Vec<BoxShadow>,
    pub opacity: f32,
    pub offset_left: f32,
    pub offset_top: f32,
    pub scale: f32,
    pub glass: bool,
}

impl Default for Paint {
    fn default() -> Self {
        Self {
            background: None,
            border: None,
            radii: CornerRadii::default(),
            shadows: Vec::new(),
            opacity: 1.0,
            offset_left: 0.0,
            offset_top: 0.0,
            scale: 1.0,
            glass: false,
        }
    }
}

impl Paint {
    pub fn background(mut self, color: Rgba) -> Self {
        self.background = Some(color);

        self
    }

    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);

        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radii = CornerRadii::all(radius);

        self
    }

    pub fn radii(mut self, radii: CornerRadii) -> Self {
        self.radii = radii;

        self
    }

    pub fn shadow(mut self, shadow: BoxShadow) -> Self {
        self.shadows.push(shadow);

        self
    }

    pub fn shadows(mut self, shadows: &[BoxShadow]) -> Self {
        self.shadows.extend_from_slice(shadows);

        self
    }

    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;

        self
    }

    pub fn offset(mut self, left: f32, top: f32) -> Self {
        self.offset_left = left;
        self.offset_top = top;

        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;

        self
    }

    pub fn glass(mut self) -> Self {
        self.glass = true;

        self
    }
}
