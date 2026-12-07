//! Insignia de las pantallas finales: círculo verde con un check o naranja con "!".

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Shape};
use dokka_theme::{Theme, installer as measures};

/// Qué comunica la insignia.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum StatusKind {
    /// Verde con un check: todo salió bien.
    #[default]
    Success,
    /// Naranja con "!": algo necesita atención.
    Warning,
}

/// Lado habitual de la insignia.
pub(crate) fn status_badge_side() -> f32 {
    measures::BADGE_SIDE
}

/// La insignia con su esquina superior izquierda en (`x`, `y`).
pub(crate) fn status_badge(theme: &Theme, x: f32, y: f32, side: f32, kind: StatusKind) -> Icon {
    let fill = match kind {
        StatusKind::Success => theme.installer.switch_on,
        StatusKind::Warning => theme.settings.badge[6],
    };
    let scale = measures::BADGE_GLYPH_SIDE / measures::BADGE_SIDE;
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing(
            kind,
            fill,
            theme.menu.highlighted_text,
            scale,
        )))),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    }
}

/// Fondo primero y glifo encima, encogido a `scale` desde el centro.
fn drawing(kind: StatusKind, fill: Color, ink: Color, scale: f32) -> Drawing {
    let at = |x: f32, y: f32| (50.0 + (x - 50.0) * scale, 50.0 + (y - 50.0) * scale);
    let line = |from: (f32, f32), to: (f32, f32), width: f32| Shape::Line {
        from: at(from.0, from.1),
        to: at(to.0, to.1),
        width: width * scale,
        color: ink,
    };
    let mut shapes = vec![Shape::Circle {
        x: 50.0,
        y: 50.0,
        radius: 50.0,
        color: fill,
    }];
    match kind {
        StatusKind::Success => {
            shapes.push(line((28.0, 54.0), (44.0, 70.0), 9.0));
            shapes.push(line((44.0, 70.0), (74.0, 32.0), 9.0));
        }
        StatusKind::Warning => {
            let (x, y) = at(50.0, 74.0);
            shapes.push(line((50.0, 28.0), (50.0, 58.0), 10.0));
            shapes.push(Shape::Circle {
                x,
                y,
                radius: 6.0 * scale,
                color: ink,
            });
        }
    }
    Drawing { shapes }
}
