//! Escenario del Dock: iconos sobre una barra de cristal; al pasar por uno sale
//! su nombre.

use dokka_scene::{Color, Panel, Rect};
use dokka_theme::Theme;
use dokka_tooltip::tooltip;
use dokka_web_canvas::{paint_drop, paint_label, paint_wallpaper};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{block, rect};

const NAMES: [&str; 4] = ["Buscar", "Música", "Ajustes", "Papelera"];
const SIDE: f32 = 56.0;
const GAP: f32 = 12.0;
const PADDING: f32 = 10.0;

fn icon(size: (f32, f32), index: usize) -> Rect {
    let total = NAMES.len() as f32 * (SIDE + GAP) - GAP;
    rect(
        ((size.0 - total) / 2.0 + index as f32 * (SIDE + GAP)).round(),
        (size.1 / 2.0).round(),
        SIDE,
        SIDE,
    )
}

pub(crate) fn hit(size: (f32, f32), x: f32, y: f32) -> Option<usize> {
    (0..NAMES.len()).find(|&i| dokka_web_canvas::contains(&icon(size, i), x, y))
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    size: (f32, f32),
    dark: bool,
    hovered: Option<usize>,
) -> Result<(), JsValue> {
    paint_wallpaper(ctx, size.0, size.1, dark)?;
    let (first, last) = (icon(size, 0), icon(size, NAMES.len() - 1));
    let bar = rect(
        first.x - PADDING,
        first.y - PADDING,
        last.x + last.width - first.x + PADDING * 2.0,
        SIDE + PADDING * 2.0,
    );
    paint_drop(
        ctx,
        &Panel {
            bounds: bar,
            corner_radius: 14.0 + PADDING,
            border_width: 1.0,
            tint: Color::rgba(255, 255, 255, if dark { 20 } else { 60 }),
            border: Color::rgba(255, 255, 255, if dark { 90 } else { 220 }),
        },
    )?;
    for (index, color) in theme.settings.badge.iter().take(NAMES.len()).enumerate() {
        block(ctx, icon(size, index), 14.0, *color, None)?;
    }
    let Some(index) = hovered else {
        return Ok(());
    };
    let Some(name) = NAMES.get(index) else {
        return Ok(());
    };
    let at = icon(size, index);
    paint_label(ctx, &tooltip(theme, name, at.x + at.width / 2.0, bar.y))
}
