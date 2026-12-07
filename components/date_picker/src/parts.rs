use dokka_scene::{Color, Icon, Panel, Text};
use dokka_wheel_picker::WheelParts;

/// Lo que se dibuja, en este orden: formas, textos e iconos.
#[derive(Debug, Clone, Default)]
pub struct Parts {
    pub panels: Vec<Panel>,
    pub texts: Vec<Text>,
    pub icons: Vec<Icon>,
    /// Ruedas, si las hay: van antes que lo demás y sus textos se aplastan.
    pub wheel: Option<WheelParts>,
}

/// `color` con su opacidad multiplicada por `amount`.
pub(crate) fn faded(color: Color, amount: f32) -> Color {
    Color {
        alpha: (f32::from(color.alpha) * amount.clamp(0.0, 1.0)) as u8,
        ..color
    }
}
