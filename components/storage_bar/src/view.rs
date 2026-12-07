use dokka_scene::{Color, Panel, Rect};
use dokka_theme::{Theme, settings as measures};

/// Ancho de la raya clara que separa un tramo del siguiente.
const SEPARATOR: f32 = 1.5;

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

/// Dónde cae cada tramo, de izquierda a derecha. Lo que pasa del final se
/// recorta; una categoría sin tamaño mide cero.
pub(crate) fn segment_bounds(bounds: Rect, segments: &[StorageSegment]) -> Vec<Rect> {
    let end = bounds.x + bounds.width;
    let mut x = bounds.x;
    segments
        .iter()
        .map(|segment| {
            let width = (segment.fraction * bounds.width).min(end - x).max(0.0);
            let area = Rect { x, width, ..bounds };
            x += width;
            area
        })
        .collect()
}

/// La pista y los tramos seguidos, separados por una raya clara. Solo se
/// redondean las puntas de la barra, como en macOS.
pub fn storage_bar(theme: &Theme, bounds: Rect, segments: &[StorageSegment]) -> Vec<Panel> {
    let radius = measures::STORAGE_BAR_RADIUS.min(bounds.height / 2.0);
    let panel = |area: Rect, corner_radius: f32, color: Color| Panel {
        bounds: area,
        corner_radius,
        border_width: 0.0,
        tint: color,
        border: color,
    };
    let mut panels = vec![panel(bounds, radius, theme.settings.slider_track)];
    let mut separators = Vec::new();
    let end = bounds.x + bounds.width;
    for (segment, area) in segments.iter().zip(segment_bounds(bounds, segments)) {
        if area.width <= 0.0 {
            continue;
        }
        let first = area.x <= bounds.x;
        let last = area.x + area.width >= end - 0.01;
        if first || last {
            panels.push(panel(area, radius.min(area.width / 2.0), segment.color));
            // El lado que toca a otro tramo (o al hueco libre) queda recto.
            let trim = radius.min(area.width / 2.0);
            let straight = Rect {
                x: if first { area.x + trim } else { area.x },
                width: area.width - trim,
                ..area
            };
            if !(first && last) {
                panels.push(panel(straight, 0.0, segment.color));
            }
        } else {
            panels.push(panel(area, 0.0, segment.color));
        }
        if !last {
            let line = Rect {
                x: area.x + area.width - SEPARATOR / 2.0,
                width: SEPARATOR,
                ..area
            };
            separators.push(panel(line, 0.0, theme.menu.highlighted_text));
        }
    }
    panels.extend(separators);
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
        let areas = segment_bounds(bounds, &[segment, segment, segment]);
        assert_eq!(areas[1].x + areas[1].width, 110.0);
        assert_eq!(areas[2].width, 0.0);
        let panels = storage_bar(&theme, bounds, &[segment, segment]);
        assert!(
            panels
                .iter()
                .all(|p| p.bounds.x >= 10.0 && p.bounds.x + p.bounds.width <= 110.01)
        );
    }
}
