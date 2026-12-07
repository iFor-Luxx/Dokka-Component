use dokka_model::DockPosition;
use dokka_scene::{Panel, Rect};
use dokka_theme::{Theme, dock as measures};

/// Zona de la línea dentro de `screen`, centrada en el borde elegido.
pub fn home_line_bounds(screen: Rect, position: DockPosition) -> Rect {
    let (length, thick) = (measures::HOME_LINE_LENGTH, measures::HOME_LINE_THICKNESS);
    let gap = measures::HOME_LINE_EDGE_GAP;
    let middle_x = screen.x + (screen.width - thick) / 2.0;
    let middle_y = screen.y + (screen.height - length) / 2.0;
    match position {
        DockPosition::Left => Rect {
            x: screen.x + gap,
            y: middle_y,
            width: thick,
            height: length,
        },
        DockPosition::Right => Rect {
            x: screen.x + screen.width - gap - thick,
            y: middle_y,
            width: thick,
            height: length,
        },
        DockPosition::Bottom => Rect {
            x: middle_x - (length - thick) / 2.0,
            y: screen.y + screen.height - gap - thick,
            width: length,
            height: thick,
        },
    }
}

/// La cápsula de la línea.
pub fn home_line(theme: &Theme, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: bounds.width.min(bounds.height) / 2.0,
        border_width: 0.0,
        tint: theme.dock.home_line,
        border: theme.dock.home_line_border,
    }
}
