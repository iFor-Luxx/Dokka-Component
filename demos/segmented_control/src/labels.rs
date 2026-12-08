//! Los textos, partidos por el borde de la pastilla: fuera van normales y dentro
//! con el color de la selección, ampliados mientras es lente.

use dokka_scene::{Color, Rect, Text};
use dokka_web_canvas::{clip_rounded, paint_text};
use wasm_bindgen::JsValue;
use web_sys::{CanvasRenderingContext2d, CanvasWindingRule};

/// Cuánto amplía la lente del todo abierta.
const MAGNIFY: f32 = 0.14;

/// Recorta todo menos la cápsula `pill`.
fn clip_outside(ctx: &CanvasRenderingContext2d, pill: Rect) -> Result<(), JsValue> {
    let radius = f64::from(pill.height / 2.0);
    let (left, right) = (
        f64::from(pill.x) + radius,
        f64::from(pill.x + pill.width) - radius,
    );
    let middle = f64::from(pill.y) + radius;
    let quarter = std::f64::consts::FRAC_PI_2;
    ctx.begin_path();
    ctx.rect(-4000.0, -4000.0, 8000.0, 8000.0);
    ctx.move_to(right, middle - radius);
    ctx.arc(right, middle, radius, -quarter, quarter)?;
    ctx.arc(left, middle, radius, quarter, quarter * 3.0)?;
    ctx.close_path();
    ctx.clip_with_canvas_winding_rule(CanvasWindingRule::Evenodd);
    Ok(())
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    texts: &[Text],
    pill: Rect,
    (outside, inside): (Color, Color),
    bold_inside: bool,
    lift: f32,
) -> Result<(), JsValue> {
    ctx.save();
    let painted = clip_outside(ctx, pill).and_then(|()| {
        texts.iter().try_for_each(|text| {
            paint_text(
                ctx,
                &Text {
                    color: outside,
                    is_bold: false,
                    ..text.clone()
                },
            )
        })
    });
    ctx.restore();
    painted?;

    ctx.save();
    let center = (
        f64::from(pill.x + pill.width / 2.0),
        f64::from(pill.y + pill.height / 2.0),
    );
    let scale = f64::from(1.0 + MAGNIFY * lift.clamp(0.0, 1.0));
    let painted = clip_rounded(ctx, pill, pill.height / 2.0)
        .and_then(|()| ctx.translate(center.0, center.1))
        .and_then(|()| ctx.scale(scale, scale))
        .and_then(|()| ctx.translate(-center.0, -center.1))
        .and_then(|()| {
            texts.iter().try_for_each(|text| {
                paint_text(
                    ctx,
                    &Text {
                        color: inside,
                        is_bold: bold_inside,
                        ..text.clone()
                    },
                )
            })
        });
    ctx.restore();
    painted
}
