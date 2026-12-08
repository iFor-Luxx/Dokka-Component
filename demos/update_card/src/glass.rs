//! El cristal del panel y sus colores en claro y en oscuro.

use dokka_scene::{Color, Overlay, Panel, Shadow};
use dokka_theme::Theme;
use dokka_web_canvas::{clip_rounded, paint_drop, paint_overlay, paint_shadow};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 30.0,
    offset: (0.0, 12.0),
};

const fn white(alpha: u8) -> Color {
    Color::rgba(255, 255, 255, alpha)
}

/// El tema claro tal cual, o con el cristal oscuro y la letra blanca.
pub(crate) fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    // El botón secundario deja ver el cristal.
    let veil = |alpha: u8| {
        if dark {
            white(alpha)
        } else {
            Color::rgba(0, 0, 0, alpha)
        }
    };
    theme.updates.muted = veil(30);
    theme.updates.muted_hover = veil(44);
    theme.updates.muted_pressed = veil(58);
    if dark {
        theme.updates.text = white(255);
        theme.menubar.text = white(255);
        theme.tray.text = white(255);
        theme.tray.secondary = white(190);
        theme.tray.panel = Color::rgba(28, 28, 32, 180);
        theme.tray.circle = white(30);
        theme.tray.panel_border = white(70);
        theme.tray.separator = white(40);
        theme.tray.hover = white(30);
        theme.tray.track = white(60);
        theme.settings.slider_track = white(60);
        theme.settings.switch_off = white(60);
    }
    theme
}

/// Como el dock: una gota de cristal. Su alto puede ir todavía de camino, y lo
/// que aún no cabe se recorta.
pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    mut overlay: Overlay,
    height: f32,
) -> Result<(), JsValue> {
    let mut drop: Panel = overlay.panel;
    drop.bounds.height = height;
    paint_shadow(ctx, &drop, &SHADOW)?;
    paint_drop(ctx, &drop)?;
    // El cristal ya está pintado: la escena solo pone lo que va encima.
    overlay.panel.tint.alpha = 0;
    overlay.panel.border.alpha = 0;
    ctx.save();
    let painted = clip_rounded(ctx, drop.bounds, drop.corner_radius)
        .and_then(|()| paint_overlay(ctx, &overlay));
    ctx.restore();
    painted
}
