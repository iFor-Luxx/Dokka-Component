//! Aviso de actualización en la barra superior: icono de descarga con un punto.

use crate::item::menubar_item;
use dokka_scene::{Dot, Icon, IconImage, Panel, Rect};
use dokka_theme::{Theme, update_card as measures};

/// El resaltado, el icono y el punto naranja sobre su esquina. El hueco mide
/// lo mismo que el de un icono de estado.
pub(crate) fn menubar_update(
    theme: &Theme,
    cell: Rect,
    image: Option<IconImage>,
    active: bool,
) -> (Panel, Icon, Dot) {
    let (hover, icon) = menubar_item(theme, cell, image, active);
    let dot = Dot {
        x: icon.x + icon.side - measures::DOT_DIAMETER + measures::DOT_OVERHANG_X,
        y: icon.y - measures::DOT_OVERHANG_Y,
        diameter: measures::DOT_DIAMETER,
        color: theme.tray.update_dot,
    };
    (hover, icon, dot)
}
