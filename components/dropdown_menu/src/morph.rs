//! La apertura del menú compacto como escena, lista para el pintor.
//!
//! `DropdownDrop::frame` da la gota (su contorno y cuánto se ve cada cosa). Aquí esa gota pasa a
//! ser dos capas de la escena: el cristal, con el contorno fundido, y las acciones, con su
//! opacidad y su escala. La app solo las pone en `scene.overlay` y `scene.submenu`; no dibuja nada.

use dokka_scene::{Color, FusedGlass, GlassSource, Overlay};

use crate::DropFrame;

/// Las dos capas de un fotograma de la apertura. Se ponen en este orden: primero el cristal
/// (`scene.overlay`) y encima las acciones (`scene.submenu`).
#[derive(Debug, Clone)]
pub struct DropdownMorph {
    /// El cristal con el contorno de la gota y su sombra.
    pub glass: Overlay,
    /// Las acciones, que llegan pequeñas y se asientan.
    pub content: Overlay,
}

/// Quita el fondo y la sombra de un panel: lo pinta otra capa.
fn without_body(mut overlay: Overlay) -> Overlay {
    overlay.panel.tint = Color::rgba(0, 0, 0, 0);
    overlay.panel.border = Color::rgba(0, 0, 0, 0);
    overlay.panel.border_width = 0.0;
    overlay.panel_shadow = None;
    overlay.glass = None;
    overlay
}

/// Las capas de la apertura en el instante `frame`. `menu` es el menú ya asentado, tal como lo
/// devuelve [`crate::dropdown_menu`].
pub fn dropdown_morph(menu: &Overlay, frame: &DropFrame) -> DropdownMorph {
    let mut look = menu.panel;
    look.border_width = 1.0;
    let mut glass = without_body(menu.clone());
    glass.highlight = None;
    glass.dividers.clear();
    glass.texts.clear();
    glass.icons.clear();
    glass.tile_shadow = menu.panel_shadow;
    glass.tile_glass = menu.glass;
    glass.fused = vec![FusedGlass {
        members: Vec::new(),
        outlines: vec![frame.outline.clone()],
        look,
        source: GlassSource::Desktop,
    }];
    glass.opacity = frame.glass_opacity;

    let mut content = without_body(menu.clone());
    content.opacity = frame.content_opacity;
    // Las acciones se corren para que su esquina caiga en `content_origin` y se escalan desde ahí.
    let (ox, oy) = frame.content_origin;
    shift(
        &mut content,
        ox - menu.panel.bounds.x,
        oy - menu.panel.bounds.y,
    );
    content.scale = frame.content_scale;
    content.origin = (ox, oy);
    // Las acciones no asoman fuera del contorno de la gota.
    content.content_clip = Some(frame.outline.clone());
    DropdownMorph { glass, content }
}

/// Corre todo lo que lleva el menú `dx` a la derecha y `dy` hacia abajo.
fn shift(overlay: &mut Overlay, dx: f32, dy: f32) {
    overlay.panel.bounds.x += dx;
    overlay.panel.bounds.y += dy;
    if let Some(highlight) = &mut overlay.highlight {
        highlight.bounds.x += dx;
        highlight.bounds.y += dy;
    }
    for divider in &mut overlay.dividers {
        divider.bounds.x += dx;
        divider.bounds.y += dy;
    }
    for text in &mut overlay.texts {
        text.x += dx;
        text.center_y += dy;
    }
    for icon in &mut overlay.icons {
        icon.x += dx;
        icon.y += dy;
    }
}
