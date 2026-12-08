//! Un color como tono, saturación, brillo y opacidad: así no se pierde el tono
//! al pasar por el negro o el blanco.

use dokka_scene::Color;

/// Todos de 0 a 1.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ColorValue {
    pub hue: f32,
    pub saturation: f32,
    pub brightness: f32,
    pub alpha: f32,
}

impl ColorValue {
    pub fn from_color(color: Color) -> Self {
        let [r, g, b] = [color.red, color.green, color.blue].map(|c| f32::from(c) / 255.0);
        let high = r.max(g).max(b);
        let spread = high - r.min(g).min(b);
        let sixth = if spread <= 0.0 {
            0.0
        } else if high == r {
            ((g - b) / spread).rem_euclid(6.0)
        } else if high == g {
            (b - r) / spread + 2.0
        } else {
            (r - g) / spread + 4.0
        };
        Self {
            hue: sixth / 6.0,
            saturation: if high <= 0.0 { 0.0 } else { spread / high },
            brightness: high,
            alpha: f32::from(color.alpha) / 255.0,
        }
    }

    pub fn to_color(self) -> Color {
        let channel = |offset: f32| {
            let k = (offset + self.hue.rem_euclid(1.0) * 6.0).rem_euclid(6.0);
            let fall = k.min(4.0 - k).clamp(0.0, 1.0);
            let value = self.brightness * (1.0 - self.saturation * fall);
            (value.clamp(0.0, 1.0) * 255.0).round() as u8
        };
        Color::rgba(
            channel(5.0),
            channel(3.0),
            channel(1.0),
            (self.alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
        )
    }

    /// `RRGGBB`, sin la almohadilla ni la opacidad.
    pub fn hex(self) -> String {
        let color = self.to_color();
        format!("{:02X}{:02X}{:02X}", color.red, color.green, color.blue)
    }

    /// Lee `RGB` o `RRGGBB`, con o sin almohadilla. Conserva la opacidad.
    pub fn with_hex(self, hex: &str) -> Option<Self> {
        let digits = hex.trim().trim_start_matches('#');
        let long: String = match digits.len() {
            3 => digits.chars().flat_map(|c| [c, c]).collect(),
            6 => digits.to_owned(),
            _ => return None,
        };
        let number = u32::from_str_radix(&long, 16).ok()?;
        let [_, red, green, blue] = number.to_be_bytes();
        Some(Self {
            alpha: self.alpha,
            ..Self::from_color(Color::rgba(red, green, blue, 255))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_color_through_hsb_and_hex() {
        let blue = Color::rgba(95, 160, 204, 255);
        let value = ColorValue::from_color(blue);
        assert_eq!(value.to_color(), blue);
        assert_eq!(value.hex(), "5FA0CC");
        assert_eq!(
            value.with_hex("#f00").map(ColorValue::hex).as_deref(),
            Some("FF0000")
        );
        assert_eq!(value.with_hex("ñandú"), None);
    }
}
