//! Escenario de los avisos: las tres variantes sobre cristal.

use dokka_tag::{NOTICE_HEIGHT, NoticeKind, notice, notice_width};
use dokka_web_canvas::{paint_drop, paint_panel, paint_text, paint_wallpaper};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{block, measure, rect};

const NOTICES: [(&str, NoticeKind); 3] = [
    ("Versión de prueba", NoticeKind::Test),
    ("Nuevo", NoticeKind::New),
    ("Sin conexión", NoticeKind::Error),
];
const GAP: f32 = 14.0;
/// Ampliación, para verlos bien.
const SCALE: f32 = 1.35;

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    size: (f32, f32),
    dark: bool,
) -> Result<(), JsValue> {
    paint_wallpaper(ctx, size.0, size.1, dark)?;
    ctx.scale(f64::from(SCALE), f64::from(SCALE))?;
    let widths = NOTICES.map(|(label, _)| notice_width(measure(ctx, label, 12.0, true)));
    let total: f32 = widths.iter().sum::<f32>() + GAP * 2.0;
    let mut x = ((size.0 / SCALE - total) / 2.0).round();
    let y = ((size.1 / SCALE - NOTICE_HEIGHT) / 2.0).round();
    for ((label, kind), width) in NOTICES.into_iter().zip(widths) {
        let tag = notice(rect(x, y, width, NOTICE_HEIGHT), label, kind, dark);
        // Una base clara u oscura bajo el tinte, para que se lea sobre todo.
        let base = if dark {
            dokka_scene::Color::rgba(30, 28, 34, 190)
        } else {
            dokka_scene::Color::rgba(255, 255, 255, 215)
        };
        let radius = NOTICE_HEIGHT / 2.0;
        block(ctx, tag.panel.bounds, radius, base, None)?;
        paint_drop(ctx, &tag.panel)?;
        paint_panel(ctx, &tag.dot)?;
        paint_text(ctx, &tag.text)?;
        x += width + GAP;
    }
    Ok(())
}
