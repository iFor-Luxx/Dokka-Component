//! Lo que va detrás de la barra, en sus dos formas: un difuminado que se
//! desvanece hacia abajo, o un bloque esmerilado del alto de la barra.

use dokka_gradual_blur::{GradualBlurProps, gradual_blur};
use dokka_scene::{BlurEdge, Color, GradualBlur, Panel, Rect};
use dokka_theme::menubar as measures;

/// Hasta dónde llega el difuminado, en altos de barra.
const REACH: f32 = 2.0;
const RADIUS: f32 = 14.0;
/// Cuánto oscurece el difuminado en el borde de arriba.
const SHADE: u8 = 70;
/// El bloque desenfoca mucho: lo de detrás queda en manchas de color.
const BLOCK_RADIUS: f32 = 30.0;
/// El tinte del bloque, parejo en todo su alto.
const BLOCK_TINT: Color = Color::rgba(66, 66, 72, 75);

/// Cómo se separa la barra de lo que hay detrás.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MenubarStyle {
    /// Difuminado progresivo, sin borde.
    #[default]
    Fade,
    /// Bloque difuminado con su borde recto.
    Block,
}

/// El fondo de la barra, según su estilo.
#[derive(Debug, Clone, Copy)]
pub enum MenubarBackdrop {
    /// Para el desenfoque progresivo.
    Fade(GradualBlur),
    /// Para un cristal parejo: desenfoca con `radius` y tiñe con el panel.
    Block {
        /// El hueco de la barra con su tinte.
        panel: Panel,
        /// Fuerza del desenfoque.
        radius: f32,
    },
}

/// Píntalo sobre el fondo de pantalla y antes que la barra.
pub fn menubar_backdrop(width: f32, style: MenubarStyle) -> MenubarBackdrop {
    let bar = Rect {
        x: 0.0,
        y: 0.0,
        width,
        height: measures::HEIGHT,
    };
    match style {
        MenubarStyle::Fade => {
            let shade = Color::rgba(0, 0, 0, SHADE);
            let mut veil = gradual_blur(GradualBlurProps {
                bounds: Rect {
                    height: measures::HEIGHT * REACH,
                    ..bar
                },
                edge: BlurEdge::Top,
                tint: shade,
                strength: 1.0,
                radius: Some(RADIUS),
            });
            veil.tint = shade;
            MenubarBackdrop::Fade(veil)
        }
        MenubarStyle::Block => MenubarBackdrop::Block {
            panel: Panel {
                bounds: bar,
                corner_radius: 0.0,
                border_width: 0.0,
                tint: BLOCK_TINT,
                border: BLOCK_TINT,
            },
            radius: BLOCK_RADIUS,
        },
    }
}
