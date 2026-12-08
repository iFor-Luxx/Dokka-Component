use dokka_scene::{
    Color, Label, LabelSide, Panel, Pointer, PointerSide, Rect, Shadow, Text, TextAlign,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::paint_fused::paint_fluid;
use crate::paint_text::{paint_text, set_font};

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 55),
    blur: 14.0,
    offset: (0.0, 5.0),
};

/// La píldora con su punta: la base se une en curva y el vértice es redondo.
fn outline(panel: &Panel, pointer: &Pointer) -> Vec<(f32, f32)> {
    const STEPS: usize = 12;
    let b = panel.bounds;
    let radius = b.height / 2.0;
    // Media base de la punta, sin llegar a los extremos redondos.
    let half = (pointer.height * 1.5).min((b.width / 2.0 - radius).max(4.0));
    let (left, right) = (b.x + radius, b.x + b.width - radius);
    let middle = b.y + radius;
    let mut out = Vec::new();
    // De -1 a 1 a lo largo de la base; 1 de altura en el vértice.
    let tip = |step: usize| {
        let along = step as f32 / STEPS as f32 - 1.0;
        let rise = (std::f32::consts::FRAC_PI_2 * along).cos().powf(1.8);
        (along, rise * pointer.height)
    };
    let arc = |out: &mut Vec<(f32, f32)>, x: f32, from: f32| {
        for step in 0..=STEPS * 2 {
            let turns = from + 0.5 * step as f32 / (STEPS * 2) as f32;
            let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
            out.push((x + radius * cos, middle + radius * sin));
        }
    };
    arc(&mut out, right, 0.75);
    // En los lados la punta sale del extremo redondo.
    if pointer.side == PointerSide::Right {
        for point in &mut out {
            let along = ((point.1 - middle) / half).clamp(-1.0, 1.0);
            let rise = (std::f32::consts::FRAC_PI_2 * along).cos().powf(1.8);
            point.0 += rise * pointer.height;
        }
    }
    if pointer.side == PointerSide::Bottom {
        for step in 0..=STEPS * 2 {
            let (along, rise) = tip(step);
            out.push((pointer.center_x - along * half, b.y + b.height + rise));
        }
    }
    let start = out.len();
    arc(&mut out, left, 0.25);
    if pointer.side == PointerSide::Left {
        for point in out.iter_mut().skip(start) {
            let along = ((point.1 - middle) / half).clamp(-1.0, 1.0);
            let rise = (std::f32::consts::FRAC_PI_2 * along).cos().powf(1.8);
            point.0 -= rise * pointer.height;
        }
    }
    out
}

/// Etiqueta flotante (el tooltip): píldora de cristal con la punta en la misma
/// pieza, medida con su propio texto y colocada como `LabelLayer` de Windows.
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
    paint_fluid(ctx, &[outline(&panel, &pointer)], &panel, Some(&SHADOW))?;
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
