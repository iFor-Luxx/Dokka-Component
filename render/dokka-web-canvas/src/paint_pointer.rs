use dokka_scene::{Panel, Pointer, PointerSide};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::css_color::css_color;

/// Punta del menú: un triángulo con el tinte del panel y su borde en los dos
/// lados inclinados. Ancho en el borde = 2 × altura, vértice a `altura` del panel.
pub fn paint_pointer(
    ctx: &CanvasRenderingContext2d,
    panel: &Panel,
    pointer: &Pointer,
) -> Result<(), JsValue> {
    let b = panel.bounds;
    let h = f64::from(pointer.height);
    let (cx, cy) = (f64::from(pointer.center_x), f64::from(pointer.center_y));
    let (a, apex, c) = match pointer.side {
        PointerSide::Bottom => {
            let y = f64::from(b.y + b.height);
            ((cx - h, y), (cx, y + h), (cx + h, y))
        }
        PointerSide::Left => {
            let x = f64::from(b.x);
            ((x, cy - h), (x - h, cy), (x, cy + h))
        }
        PointerSide::Right => {
            let x = f64::from(b.x + b.width);
            ((x, cy - h), (x + h, cy), (x, cy + h))
        }
    };
    ctx.begin_path();
    ctx.move_to(a.0, a.1);
    ctx.line_to(apex.0, apex.1);
    ctx.line_to(c.0, c.1);
    ctx.close_path();
    ctx.set_fill_style_str(&css_color(panel.tint));
    ctx.fill();

    ctx.begin_path();
    ctx.move_to(a.0, a.1);
    ctx.line_to(apex.0, apex.1);
    ctx.line_to(c.0, c.1);
    ctx.set_line_width(f64::from(panel.border_width));
    ctx.set_stroke_style_str(&css_color(panel.border));
    ctx.stroke();
    Ok(())
}
