use dokka_scene::{Color, Icon, Panel, Rect, Shadow, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};
use dokka_window_controls::{TrafficButton, TrafficButtons, traffic_at, traffic_icons};

use crate::{WindowCorner, WindowHit, WindowProps, WindowStyle};

const GOLDEN_GATE: f32 = 20.0;
/// Esquina de Tahoe sin barra de herramientas (estimada: Apple no la publica).
const TAHOE_TITLE: f32 = 16.0;
const TOOLBAR_BAR: f32 = 62.0;
const TITLE_BAR: f32 = 44.0;
/// Lado de la zona para agrandar, en la esquina inferior derecha.
const GRIP: f32 = 22.0;

/// Lo que hay que pintar, de atrás hacia delante: la sombra, el cuadro, tu
/// contenido y, encima, los semáforos y el título.
#[derive(Debug, Clone)]
pub struct WindowParts {
    pub frame: Panel,
    pub shadow: Shadow,
    pub controls: Vec<Icon>,
    pub title: Text,
    /// La franja de arriba.
    pub bar: Rect,
    /// El sitio que queda bajo la franja. El contenido puede pasar por debajo
    /// de ella si quieres.
    pub content: Rect,
}

/// Radio de las esquinas.
pub fn window_radius(style: WindowStyle, corner: WindowCorner) -> f32 {
    match (corner, style) {
        (WindowCorner::GoldenGate, _) => GOLDEN_GATE,
        (WindowCorner::Tahoe, WindowStyle::Toolbar) => measures::CORNER_RADIUS,
        (WindowCorner::Tahoe, _) => TAHOE_TITLE,
    }
}

fn bar_height(style: WindowStyle) -> f32 {
    match style {
        WindowStyle::Toolbar => TOOLBAR_BAR,
        WindowStyle::Title | WindowStyle::Panel => TITLE_BAR,
    }
}

/// Cuánto se corren los semáforos respecto a su sitio en la barra alta.
fn controls_offset(style: WindowStyle) -> (f32, f32) {
    let line = measures::TRAFFIC_TOP + measures::TRAFFIC_DIAMETER / 2.0;
    match style {
        WindowStyle::Toolbar => (0.0, 0.0),
        WindowStyle::Title | WindowStyle::Panel => (-8.0, TITLE_BAR / 2.0 - line),
    }
}

/// La ventana en `bounds`.
pub fn window(
    theme: &Theme,
    drawings: &TrafficButtons,
    bounds: Rect,
    props: &WindowProps,
) -> WindowParts {
    let colors = &theme.settings;
    let height = bar_height(props.style).min(bounds.height);
    let (dx, dy) = controls_offset(props.style);

    let mut controls = traffic_icons(theme, drawings, props.active, props.over_controls);
    if props.style == WindowStyle::Panel
        && let Some(grey) = traffic_icons(theme, drawings, false, false)
            .into_iter()
            .nth(1)
        && let Some(minimize) = controls.get_mut(1)
    {
        *minimize = grey;
    }
    for icon in &mut controls {
        icon.x += bounds.x + dx;
        icon.y += bounds.y + dy;
    }

    let large = props.style == WindowStyle::Toolbar;
    let ink = Color {
        alpha: if props.active { 235 } else { 105 },
        ..colors.row_text
    };
    let title = Text {
        x: if large {
            bounds.x + 108.0
        } else {
            bounds.x + bounds.width / 2.0
        },
        center_y: bounds.y + height / 2.0,
        content: props.title.to_owned(),
        size: if large { 15.0 } else { 13.0 },
        is_bold: true,
        color: ink,
        align: if large {
            TextAlign::Left
        } else {
            TextAlign::Center
        },
    };

    WindowParts {
        frame: Panel {
            bounds,
            corner_radius: window_radius(props.style, props.corner),
            border_width: 1.0,
            tint: colors.window,
            border: colors.window_border,
        },
        // La activa se separa más del fondo.
        shadow: if props.active {
            Shadow {
                color: Color::rgba(0, 0, 0, 95),
                blur: 44.0,
                offset: (0.0, 20.0),
            }
        } else {
            Shadow {
                color: Color::rgba(0, 0, 0, 50),
                blur: 22.0,
                offset: (0.0, 8.0),
            }
        },
        controls,
        title,
        bar: Rect { height, ..bounds },
        content: Rect {
            y: bounds.y + height,
            height: bounds.height - height,
            ..bounds
        },
    }
}

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Qué hay bajo el punto en una ventana de ese estilo.
pub fn window_hit(bounds: Rect, style: WindowStyle, x: f32, y: f32) -> Option<WindowHit> {
    if !inside(bounds, x, y) {
        return None;
    }
    let (dx, dy) = controls_offset(style);
    if let Some(button) = traffic_at(x - bounds.x - dx, y - bounds.y - dy)
        && !(style == WindowStyle::Panel && button == TrafficButton::Minimize)
    {
        return Some(WindowHit::Control(button));
    }
    if x >= bounds.x + bounds.width - GRIP && y >= bounds.y + bounds.height - GRIP {
        return Some(WindowHit::Resize);
    }
    (y < bounds.y + bar_height(style)).then_some(WindowHit::Drag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_controls_move_with_the_window() {
        let bounds = Rect {
            x: 100.0,
            y: 50.0,
            width: 300.0,
            height: 200.0,
        };
        for style in [WindowStyle::Toolbar, WindowStyle::Title] {
            let theme = dokka_theme::light();
            let drawings = TrafficButtons::new(&theme);
            let props = WindowProps {
                style,
                ..WindowProps::default()
            };
            let parts = window(&theme, &drawings, bounds, &props);
            let close = parts.controls[0].clone();
            let half = close.side / 2.0;
            assert_eq!(
                window_hit(bounds, style, close.x + half, close.y + half),
                Some(WindowHit::Control(TrafficButton::Close))
            );
            assert_eq!(close.y + half, parts.title.center_y);
        }
    }
}
