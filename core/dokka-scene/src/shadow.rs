use crate::{Color, Rect};

/// Sombra negra suave bajo una pieza de cristal.
///
/// El color trae su propia opacidad (negro con alfa ~25-35%), el desenfoque
/// ronda 24-32 y el desplazamiento baja unos 8. La plataforma la dibuja con
/// `DropShadow` bajo el cristal, con la misma forma redondeada, sin tapar el
/// interior translúcido. `None` donde se pida es no tener sombra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub color: Color,
    pub blur: f32,
    pub offset: (f32, f32),
}

/// La sombra de una gota de cristal suelta (el menú de la barra, un panel flotante).
pub const DROP_SHADOW: Shadow = Shadow {
    color: crate::Color::rgba(0, 0, 0, 70),
    blur: 30.0,
    offset: (0.0, 12.0),
};

/// Sombra distinta para la pieza cuyo cristal tiene exactamente estos límites.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiftShadow {
    pub bounds: Rect,
    pub shadow: Shadow,
}
