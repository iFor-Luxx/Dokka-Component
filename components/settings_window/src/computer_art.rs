//! Dibujo del equipo para la ficha "Acerca de": de sobremesa o portátil.

use std::sync::Arc;

use dokka_scene::{Icon, IconImage};
use dokka_theme::{Theme, settings as measures};

use crate::computer_imac::imac_drawing;
use crate::computer_macbook::macbook_drawing;

/// Lado habitual del dibujo.
pub(crate) fn computer_art_side() -> f32 {
    measures::ABOUT_PC_SIDE
}

/// El dibujo con su esquina en (`x`, `y`). `portable` elige el portátil.
pub(crate) fn computer_art(theme: &Theme, x: f32, y: f32, side: f32, portable: bool) -> Icon {
    let drawing = if portable {
        macbook_drawing(theme)
    } else {
        imac_drawing(theme)
    };
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing))),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    }
}
