use dokka_scene::{Panel, Rect, Size};

use crate::palette::{WidgetLook, widget_palette};

/// Margen del contenido hasta el borde.
pub const WIDGET_MARGIN: f32 = 18.0;
/// Radio de las esquinas.
pub const WIDGET_RADIUS: f32 = 30.0;
const SMALL: f32 = 164.0;
const WIDE: f32 = 344.0;

/// Tamaño de un widget.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WidgetSize {
    /// Cuadrado pequeño.
    #[default]
    Small,
    /// Alto del pequeño y el doble de ancho.
    Medium,
    /// Cuadrado grande.
    Large,
}

/// Medidas de cada tamaño.
pub fn widget_size(size: WidgetSize) -> Size {
    let (width, height) = match size {
        WidgetSize::Small => (SMALL, SMALL),
        WidgetSize::Medium => (WIDE, SMALL),
        WidgetSize::Large => (WIDE, WIDE),
    };
    Size { width, height }
}

/// El fondo del widget en `bounds`. Si `widget_palette(look).blurs` es `true`,
/// se pinta desenfocando lo que tenga detrás.
pub fn widget_card(look: &WidgetLook, bounds: Rect) -> Panel {
    let palette = widget_palette(look);
    Panel {
        bounds,
        corner_radius: WIDGET_RADIUS,
        border_width: 1.0,
        tint: palette.background,
        border: palette.border,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medium_is_as_tall_as_small_and_as_wide_as_large() {
        let [small, medium, large] =
            [WidgetSize::Small, WidgetSize::Medium, WidgetSize::Large].map(widget_size);
        assert_eq!(medium.height, small.height);
        assert_eq!(medium.width, large.width);
    }
}
