use dokka_scene::{Color, Panel, Rect};
use dokka_theme::{Theme, settings as measures};

/// Una categoría dentro de la barra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StorageSegment {
    /// Parte del total que ocupa, de 0 a 1.
    pub fraction: f32,
    /// Color del tramo.
    pub color: Color,
}

/// Alto habitual de la barra.
pub fn storage_bar_height() -> f32 {
    measures::STORAGE_BAR_HEIGHT
}

/// Color sugerido para la categoría número `index`.
pub fn storage_color(theme: &Theme, index: usize) -> Color {
    theme.settings.badge[index % theme.settings.badge.len()]
}

/// La pista y un tramo por categoría, de izquierda a derecha. Lo que sobra del
/// final de la pista se recorta; una categoría sin tamaño mide cero.
pub fn storage_bar(theme: &Theme, bounds: Rect, segments: &[StorageSegment]) -> Vec<Panel> {
    let panel = |x, width, color| Panel {
        bounds: Rect { x, width, ..bounds },
        corner_radius: measures::STORAGE_BAR_RADIUS,
        border_width: 0.0,
        tint: color,
        border: color,
    };
    let mut panels = vec![panel(bounds.x, bounds.width, theme.settings.slider_track)];
    let end = bounds.x + bounds.width;
    let mut cursor = bounds.x;
    for segment in segments {
        let width = (segment.fraction * bounds.width).min(end - cursor).max(0.0);
        panels.push(panel(cursor, width, segment.color));
        cursor += width;
    }
    panels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_never_leave_the_track() {
        let theme = dokka_theme::light();
        let bounds = Rect {
            x: 10.0,
            y: 0.0,
            width: 100.0,
            height: 14.0,
        };
        let segment = StorageSegment {
            fraction: 0.8,
            color: storage_color(&theme, 0),
        };
        let panels = storage_bar(&theme, bounds, &[segment, segment]);
        assert_eq!(panels.len(), 3);
        assert_eq!(panels[2].bounds.x + panels[2].bounds.width, 110.0);
    }
}
