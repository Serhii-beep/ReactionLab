#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgba {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

impl Rgba {
    pub const TRANSPARENT: Self = Self { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 };
    pub const BLACK: Self = Self { red: 0.0, green: 0.0, blue: 0.0, alpha: 1.0 };
    pub const WHITE: Self = Self { red: 1.0, green: 1.0, blue: 1.0, alpha: 1.0 };

    pub fn from_linear(color: wgpu::Color) -> Self {
        Self {
            red: Self::encoded_byte(color.r),
            green: Self::encoded_byte(color.g),
            blue: Self::encoded_byte(color.b),
            alpha: ((color.a * 255.0).round() / 255.0) as f32,
        }
    }

    pub fn with_alpha(self, alpha: f32) -> Self {
        Self { alpha, ..self }
    }

    pub fn faded(self, opacity: f32) -> Self {
        Self { alpha: self.alpha * opacity, ..self }
    }

    pub fn mixed(self, other: Self, amount: f32) -> Self {
        let blend = |from: f32, to: f32| from + (to - from) * amount;

        Self {
            red: blend(self.red, other.red),
            green: blend(self.green, other.green),
            blue: blend(self.blue, other.blue),
            alpha: blend(self.alpha, other.alpha),
        }
    }

    pub fn over(self, below: Self) -> Self {
        let alpha = self.alpha + below.alpha * (1.0 - self.alpha);

        if alpha <= 0.0 {
            return Self::TRANSPARENT;
        }

        let channel = |above: f32, under: f32| (above * self.alpha + under * below.alpha * (1.0 - self.alpha)) / alpha;

        Self {
            red: channel(self.red, below.red),
            green: channel(self.green, below.green),
            blue: channel(self.blue, below.blue),
            alpha,
        }
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.red, self.green, self.blue, self.alpha]
    }

    pub fn from_bytes([red, green, blue, alpha]: [u8; 4]) -> Self {
        Self {
            red: f32::from(red) / 255.0,
            green: f32::from(green) / 255.0,
            blue: f32::from(blue) / 255.0,
            alpha: f32::from(alpha) / 255.0,
        }
    }

    pub fn to_bytes(self) -> [u8; 4] {
        [self.red, self.green, self.blue, self.alpha].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)
    }

    fn encoded_byte(linear: f64) -> f32 {
        let encoded = if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 };

        ((encoded.clamp(0.0, 1.0) * 255.0).round() / 255.0) as f32
    }
}
