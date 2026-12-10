use std::sync::Arc;

use dokka_ui::app_tile::app_tile;
use dokka_ui::scene::{Bitmap, Color, Icon, IconImage, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    // El icono de partida: un cuadro naranja, en BGRA premultiplicado.
    let source = Bitmap {
        width: 32,
        height: 32,
        pixels: [30, 120, 240, 255].repeat(32 * 32),
    };
    let Some(tile) = app_tile(&source, theme) else {
        return;
    };
    scene.icons.push(Icon {
        x: 20.0,
        y: 20.0,
        side: 64.0,
        image: Some(IconImage::Pixels(Arc::new(tile))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 14.0,
    });
}
