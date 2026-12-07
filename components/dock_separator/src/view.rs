use dokka_scene::{Divider, Rect, Size};
use dokka_theme::{Theme, dock as measures};

/// Medida de la línea en un dock horizontal de tamaño `scale`.
pub fn dock_separator_size(scale: f32) -> Size {
    Size {
        width: measures::DIVIDER_WIDTH,
        height: (measures::HEIGHT - measures::DIVIDER_INSET * 2.0) * scale,
    }
}

/// La línea en su zona.
pub fn dock_separator(theme: &Theme, bounds: Rect) -> Divider {
    Divider {
        bounds,
        color: theme.dock.divider,
    }
}
