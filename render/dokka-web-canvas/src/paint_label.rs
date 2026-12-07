use dokka_scene::{Label, LabelSide, Panel, Pointer, PointerSide, Rect, Text, TextAlign};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::paint_glass::paint_glass;
use crate::paint_pointer::paint_pointer;
use crate::paint_text::{paint_text, set_font};

/// Etiqueta flotante (el tooltip): píldora de cristal con punta, medida con su
/// propio texto y colocada como `LabelLayer` de la app de Windows.
pub fn paint_label(ctx: &CanvasRenderingContext2d, label: &Label) -> Result<(), JsValue> {
    set_font(ctx, label.font_size, false);
    let metrics = ctx.measure_text(&label.text)?;
    let text_width = metrics.width() as f32;
    let text_height =
        (metrics.font_bounding_box_ascent() + metrics.font_bounding_box_descent()) as f32;
    let width = (text_width + label.padding_x * 2.0).ceil();
    let body = (text_height + label.padding_y * 2.0).ceil();
    let height = label.pointer_height;

    // Sitio de la píldora y de la punta según el lado.
    let (left, top, pointer) = match label.side {
        LabelSide::Below => {
            let bottom = label.bottom - height;
            let left = (label.center_x - width / 2.0).max(0.0);
            let center = left + width / 2.0;
            (
                left,
                bottom - body,
                Pointer {
                    center_x: center,
                    center_y: bottom,
                    height,
                    side: PointerSide::Bottom,
                },
            )
        }
        LabelSide::After => {
            let left = label.bottom + height;
            let top = (label.center_y - body / 2.0).max(0.0);
            (
                left,
                top,
                Pointer {
                    center_x: left,
                    center_y: top + body / 2.0,
                    height,
                    side: PointerSide::Left,
                },
            )
        }
        LabelSide::Before => {
            let left = (label.bottom - height - width).max(0.0);
            let top = (label.center_y - body / 2.0).max(0.0);
            (
                left,
                top,
                Pointer {
                    center_x: left + width,
                    center_y: top + body / 2.0,
                    height,
                    side: PointerSide::Right,
                },
            )
        }
    };
    let panel = Panel {
        bounds: Rect {
            x: left,
            y: top,
            width,
            height: body,
        },
        corner_radius: body / 2.0,
        border_width: label.border_width,
        tint: label.tint,
        border: label.border,
    };
    paint_glass(ctx, &panel)?;
    paint_pointer(ctx, &panel, &pointer)?;
    paint_text(
        ctx,
        &Text {
            x: left + width / 2.0,
            center_y: top + body / 2.0,
            content: label.text.clone(),
            size: label.font_size,
            is_bold: false,
            color: label.text_color,
            align: TextAlign::Center,
        },
    )
}
