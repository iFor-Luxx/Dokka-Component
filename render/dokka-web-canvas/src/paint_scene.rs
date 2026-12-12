use dokka_scene::{Overlay, Panel, Scene};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::paint_drawing::paint_icon;
use crate::paint_glass::paint_glass;
use crate::paint_gradual_blur::paint_gradual_blur;
use crate::paint_label::paint_label;
use crate::paint_marks::{paint_cursor, paint_divider, paint_dot};
use crate::paint_panel::paint_panel;
use crate::paint_pointer::paint_pointer;
use crate::paint_shadow::paint_shadow;
use crate::paint_text::paint_text;
use crate::paint_thumbnail::paint_thumbnail;
use crate::paint_tile::paint_tile;

/// `true` si el fondo lleva cristal: tinte o borde con alfa visible.
fn has_glass(panel: &Panel) -> bool {
    panel.tint.alpha != 0 || panel.border.alpha != 0
}

/// Pinta una escena completa: sombra, cristal, planos, líneas, puntos,
/// iconos, cursores, textos y, encima, el menú emergente y su submenú.
pub fn paint_scene(ctx: &CanvasRenderingContext2d, scene: &Scene) -> Result<(), JsValue> {
    ctx.save();
    ctx.set_global_alpha(f64::from(scene.opacity));
    if let Some(shadow) = &scene.panel_shadow {
        paint_shadow(ctx, &scene.panel, shadow)?;
    }
    if has_glass(&scene.panel) {
        paint_glass(ctx, &scene.panel)?;
    }
    for panel in &scene.panels {
        paint_glass(ctx, panel)?;
    }
    for panel in &scene.flat_panels {
        paint_panel(ctx, panel)?;
    }
    if let Some(highlight) = &scene.highlight {
        paint_panel(ctx, highlight)?;
    }
    for divider in &scene.dividers {
        paint_divider(ctx, divider);
    }
    for dot in &scene.dots {
        paint_dot(ctx, dot)?;
    }
    // Antes que los iconos: la insignia de la app va encima de su miniatura.
    for thumbnail in &scene.thumbnails {
        paint_thumbnail(ctx, thumbnail)?;
    }
    for icon in &scene.icons {
        paint_icon(ctx, icon)?;
    }
    for cursor in &scene.cursors {
        paint_cursor(ctx, cursor)?;
    }
    for text in &scene.texts {
        paint_text(ctx, text)?;
    }
    if let Some(veil) = &scene.header_veil {
        paint_gradual_blur(ctx, &veil.blur)?;
        for panel in &veil.panels {
            paint_glass(ctx, panel)?;
        }
        for panel in &veil.flats {
            paint_panel(ctx, panel)?;
        }
        for divider in &veil.dividers {
            paint_divider(ctx, divider);
        }
        for icon in &veil.icons {
            paint_icon(ctx, icon)?;
        }
        for text in &veil.texts {
            paint_text(ctx, text)?;
        }
    }
    for label in &scene.labels {
        paint_label(ctx, label)?;
    }
    if let Some(overlay) = &scene.overlay {
        paint_overlay(ctx, overlay)?;
    }
    if let Some(overlay) = &scene.submenu {
        paint_overlay(ctx, overlay)?;
    }
    ctx.restore();
    Ok(())
}

/// Pinta una capa emergente (menú, píldora, centro de control) sobre la escena.
pub fn paint_overlay(ctx: &CanvasRenderingContext2d, overlay: &Overlay) -> Result<(), JsValue> {
    ctx.save();
    ctx.set_global_alpha(ctx.global_alpha() * f64::from(overlay.opacity));
    let (ox, oy) = (f64::from(overlay.origin.0), f64::from(overlay.origin.1));
    ctx.translate(ox, oy)?;
    ctx.scale(f64::from(overlay.scale), f64::from(overlay.scale))?;
    ctx.translate(-ox, -oy)?;

    // Con `glass` la sombra de todo el panel es del pintor de Windows; aquí cada pieza lleva la
    // suya y una segunda sombra oscurecería las demos.
    if let Some(shadow) = overlay
        .panel_shadow
        .as_ref()
        .filter(|_| overlay.glass.is_none())
    {
        paint_shadow(ctx, &overlay.panel, shadow)?;
    }
    if has_glass(&overlay.panel) {
        paint_glass(ctx, &overlay.panel)?;
    }
    for thumbnail in &overlay.thumbnails {
        paint_thumbnail(ctx, thumbnail)?;
    }
    if let Some(shadow) = &overlay.tile_shadow {
        for tile in &overlay.tiles {
            paint_shadow(ctx, tile, shadow)?;
        }
    }
    if let Some(lift) = &overlay.lift_shadow {
        let bounds = Panel {
            bounds: lift.bounds,
            corner_radius: lift.bounds.height / 2.0,
            border_width: 0.0,
            tint: dokka_scene::Color::rgba(0, 0, 0, 0),
            border: dokka_scene::Color::rgba(0, 0, 0, 0),
        };
        paint_shadow(ctx, &bounds, &lift.shadow)?;
    }
    for tile in &overlay.tiles {
        paint_tile(ctx, tile)?;
    }
    if let Some(pill) = &overlay.pill {
        paint_glass(ctx, pill)?;
    }
    if let Some(highlight) = &overlay.highlight {
        paint_panel(ctx, highlight)?;
    }
    for panel in &overlay.flat_panels {
        paint_panel(ctx, panel)?;
    }
    if let Some(pointer) = &overlay.pointer {
        paint_pointer(ctx, &overlay.panel, pointer)?;
    }
    for divider in &overlay.dividers {
        paint_divider(ctx, divider);
    }
    for dot in &overlay.dots {
        paint_dot(ctx, dot)?;
    }
    if let Some(controls) = &overlay.controls {
        paint_glass(ctx, &controls.panel)?;
        for icon in &controls.icons {
            paint_icon(ctx, icon)?;
        }
    }
    for icon in &overlay.icons {
        paint_icon(ctx, icon)?;
    }
    for cursor in &overlay.cursors {
        paint_cursor(ctx, cursor)?;
    }
    for text in &overlay.texts {
        paint_text(ctx, text)?;
    }
    ctx.restore();
    Ok(())
}
