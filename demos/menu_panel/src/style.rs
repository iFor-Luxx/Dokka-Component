//! Cristal claro u oscuro de la demo y cómo se pinta el menú.

use dokka_menu_panel::menu_outline;
use dokka_scene::{Color, Overlay, Shadow};
use dokka_theme::Theme;
use dokka_web_canvas::{paint_fluid, paint_overlay};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 28.0,
    offset: (0.0, 10.0),
};

fn white(alpha: u8) -> Color {
    Color::rgba(255, 255, 255, alpha)
}

pub(crate) fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        theme.menu.background = Color::rgba(30, 30, 34, 175);
        theme.menu.border = white(70);
        theme.menu.text = white(255);
        theme.menu.separator = white(45);
    } else {
        theme.menu.background = Color::rgba(246, 246, 248, 165);
        theme.menu.border = white(220);
    }
    theme
}

/// El menú con su punta, todo en un mismo cristal.
pub(crate) fn paint(ctx: &CanvasRenderingContext2d, mut overlay: Overlay) -> Result<(), JsValue> {
    let outline = menu_outline(overlay.panel.bounds, overlay.pointer);
    paint_fluid(ctx, &[outline], &overlay.panel, Some(&SHADOW))?;
    overlay.pointer = None;
    overlay.panel.tint = Color::rgba(0, 0, 0, 0);
    overlay.panel.border = Color::rgba(0, 0, 0, 0);
    paint_overlay(ctx, &overlay)
}
