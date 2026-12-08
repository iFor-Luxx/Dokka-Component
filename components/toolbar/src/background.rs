//! Lo que hay detrás de los grupos.

use dokka_gradual_blur::{GradualBlurProps, gradual_blur};
use dokka_scene::{BlurEdge, Color, GradualBlur, Panel, Rect};

/// Cuánto baja el difuminado más allá de la barra.
const BELOW: f32 = 12.0;

/// Cómo se separa la barra del contenido.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ToolbarBackground {
    /// Sin fondo, como en Tahoe: el contenido se difumina al pasar por debajo.
    #[default]
    Floating,
    /// Con fondo, como en Golden Gate: una franja con su línea.
    Solid,
}

/// Lo que hay que pintar sobre el contenido y antes de los grupos.
#[derive(Debug, Clone, Copy)]
pub enum ToolbarBackdrop {
    /// Desenfoque progresivo.
    Fade(GradualBlur),
    /// La franja y la línea que la cierra.
    Solid {
        /// Franja.
        panel: Panel,
        /// Línea de abajo.
        line: Panel,
    },
}

fn flat(bounds: Rect, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: 0.0,
        border_width: 0.0,
        tint: color,
        border: color,
    }
}

/// El fondo de la barra en `bounds` sobre una ventana de color `window`.
pub fn toolbar_backdrop(
    bounds: Rect,
    background: ToolbarBackground,
    window: Color,
) -> ToolbarBackdrop {
    match background {
        ToolbarBackground::Floating => ToolbarBackdrop::Fade(gradual_blur(GradualBlurProps {
            bounds: Rect {
                height: bounds.height + BELOW,
                ..bounds
            },
            edge: BlurEdge::Top,
            tint: window,
            strength: 1.0,
            radius: None,
        })),
        ToolbarBackground::Solid => {
            // La línea contrasta con la ventana, sea clara u oscura.
            let shade = if window.red > 128 { 0 } else { 255 };
            ToolbarBackdrop::Solid {
                panel: flat(
                    bounds,
                    Color {
                        alpha: 242,
                        ..window
                    },
                ),
                line: flat(
                    Rect {
                        y: bounds.y + bounds.height - 1.0,
                        height: 1.0,
                        ..bounds
                    },
                    Color::rgba(shade, shade, shade, 30),
                ),
            }
        }
    }
}
