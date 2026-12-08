//! El cristal del reproductor y sus colores en claro y en oscuro.

use dokka_music_panel::MusicPanelParts;
use dokka_scene::{Color, Rect, Shadow};
use dokka_theme::Theme;
use dokka_web_canvas::{clip_rounded, paint_drop, paint_icon, paint_overlay, paint_shadow};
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
    if dark {
        theme.tray.text = white(255);
        theme.tray.secondary = white(190);
        theme.tray.panel = Color::rgba(28, 28, 32, 180);
        theme.tray.panel_border = white(70);
        theme.tray.circle = white(40);
    }
    theme
}

/// El cristal como gota, la carátula recortada a su radio y el contenido.
pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    parts: &MusicPanelParts,
) -> Result<(), JsValue> {
    paint_shadow(ctx, &parts.card, &SHADOW)?;
    paint_drop(ctx, &parts.card)?;
    let art = &parts.artwork;
    let area = Rect {
        x: art.x,
        y: art.y,
        width: art.side,
        height: art.side,
    };
    ctx.save();
    let painted = clip_rounded(ctx, area, parts.artwork_radius).and_then(|()| paint_icon(ctx, art));
    ctx.restore();
    painted?;
    paint_overlay(ctx, &parts.content)
}
