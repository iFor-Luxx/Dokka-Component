//! El cristal de la demo.

use dokka_liquid::Neck;
use dokka_scene::{Color, Overlay, Rect};
use dokka_spotlight::{SpotlightIcons, SpotlightProps, spotlight_necks, spotlight_panel};
use dokka_theme::Theme;
use dokka_web_canvas::{backdrop_color, paint_fused, paint_overlay};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

/// Cristal esmerilado: deja ver los colores de detrás, pero se distingue sobre
/// cualquier fondo; en oscuro, además, el texto pasa a claro.
fn theme() -> Theme {
    let mut theme = dokka_theme::light();
    if backdrop_color().red >= 128 {
        theme.tray.tile = Color::rgba(240, 241, 245, 150);
        theme.tray.tile_border = Color::rgba(255, 255, 255, 255);
    } else {
        theme.tray.tile = Color::rgba(34, 34, 42, 160);
        theme.tray.tile_border = Color::rgba(255, 255, 255, 110);
        theme.tray.text = Color::rgba(255, 255, 255, 240);
        theme.tray.secondary = Color::rgba(255, 255, 255, 170);
        theme.tray.hover = Color::rgba(255, 255, 255, 30);
        theme.tray.circle = Color::rgba(255, 255, 255, 28);
        theme.tray.track = Color::rgba(255, 255, 255, 60);
    }
    theme
}

/// Las piezas como Liquid Glass: sombra, las gotas fundidas y encima el resto.
fn paint_liquid(
    ctx: &CanvasRenderingContext2d,
    mut overlay: Overlay,
    necks: &[Neck],
) -> Result<(), JsValue> {
    // La sombra del panel entero es para el pintor de Windows; aquí cada pieza lleva la suya y
    // una segunda sombra la oscurecería.
    overlay.panel_shadow = None;
    let shadow = overlay.tile_shadow.take();
    paint_fused(ctx, &overlay.tiles, necks, shadow.as_ref())?;
    overlay.tiles.clear();
    paint_overlay(ctx, &overlay)
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    bounds: Rect,
    props: &SpotlightProps,
) -> Result<(), JsValue> {
    let theme = theme();
    let icons = SpotlightIcons::new(&theme);
    let overlay = spotlight_panel(&theme, &icons, bounds, props);
    paint_liquid(ctx, overlay, &spotlight_necks(bounds, props))
}
