use dokka_scene::{Panel, Rect, Size};
use dokka_theme::{Theme, updates as measures};

/// Sin porcentaje: cuánto de la barra ocupa el trozo y lo que tarda en ir y volver.
const BUSY_LENGTH: f32 = 0.3;
const BUSY_TRIP_SECONDS: f32 = 1.8;

/// Medida habitual; puedes pasar cualquier otra zona.
pub fn progress_bar_size() -> Size {
    Size {
        width: measures::BAR_WIDTH,
        height: measures::BAR_HEIGHT,
    }
}

/// Pista y relleno. `fraction` va de 0 (vacía) a 1 (completa); se recorta.
/// El relleno existe siempre: con 0 mide cero.
pub fn progress_bar(theme: &Theme, bounds: Rect, fraction: f32) -> [Panel; 2] {
    let full = (bounds.width * fraction).clamp(0.0, bounds.width.max(0.0));
    // Al menos un círculo: el radio nunca supera el ancho.
    let full = if full > 0.0 {
        full.max(bounds.height).min(bounds.width)
    } else {
        0.0
    };
    let panel = |width, color| Panel {
        bounds: Rect { width, ..bounds },
        corner_radius: bounds.height / 2.0,
        border_width: 0.0,
        tint: color,
        border: color,
    };
    [
        panel(bounds.width, theme.updates.bar_track),
        panel(full, theme.updates.accent),
    ]
}

/// La barra sin porcentaje: un trozo que va y viene. `seconds` es lo que lleva;
/// pide otro fotograma mientras se vea.
pub fn progress_bar_busy(theme: &Theme, bounds: Rect, seconds: f32) -> [Panel; 2] {
    let [track, mut fill] = progress_bar(theme, bounds, BUSY_LENGTH);
    // De 0 a 1 y de vuelta, frenando en los extremos.
    let trip = (seconds / BUSY_TRIP_SECONDS).rem_euclid(1.0);
    let there = 1.0 - (trip * 2.0 - 1.0).abs();
    let eased = there * there * (3.0 - 2.0 * there);
    fill.bounds.x += (bounds.width - fill.bounds.width).max(0.0) * eased;
    [track, fill]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_segment_goes_and_comes_inside_the_track() {
        let theme = dokka_theme::light();
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 6.0,
        };
        let left = |seconds| progress_bar_busy(&theme, bounds, seconds)[1].bounds.x;
        assert_eq!(left(0.0), 0.0);
        assert!((left(BUSY_TRIP_SECONDS / 2.0) - 70.0).abs() < 0.01);
        assert!(left(BUSY_TRIP_SECONDS * 0.999) < 1.0);
    }

    #[test]
    fn fill_stays_inside_the_track() {
        let theme = dokka_theme::light();
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 6.0,
        };
        let width = |fraction| progress_bar(&theme, bounds, fraction)[1].bounds.width;
        assert_eq!(width(-1.0), 0.0);
        assert_eq!(width(0.01), 6.0);
        assert_eq!(width(0.5), 50.0);
        assert_eq!(width(2.0), 100.0);
    }
}
