//! Escenario de las fichas: el campo "Para:" de un correo nuevo.

use dokka_scene::{Color, Rect, TextAlign};
use dokka_tag::{TOKEN_GAP, TOKEN_HEIGHT, TokenList, token, token_width};
use dokka_web_canvas::{paint_backdrop, paint_panel, paint_text};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{block, line, measure, rect, words};

pub(crate) const SCALE: f32 = 1.4;
const CARD: (f32, f32) = (420.0, 112.0);

/// Esquina de la tarjeta, sin ampliar.
fn origin(size: (f32, f32)) -> (f32, f32) {
    (
        ((size.0 / SCALE - CARD.0) / 2.0).max(0.0).round(),
        ((size.1 / SCALE - CARD.1) / 2.0).round(),
    )
}

/// Dónde cae cada ficha, saltando de línea si no cabe, y dónde se escribe.
pub(crate) fn layout(
    ctx: &CanvasRenderingContext2d,
    list: &TokenList,
    size: (f32, f32),
) -> (Vec<Rect>, (f32, f32)) {
    let (left, top) = origin(size);
    let (start, end) = (left + 44.0, left + CARD.0 - 12.0);
    let mut x = start;
    let mut y = top + 12.0;
    let mut place = |width: f32| {
        if x + width > end && x > start {
            x = start;
            y += TOKEN_HEIGHT + TOKEN_GAP;
        }
        let at = rect(x, y, width, TOKEN_HEIGHT);
        x += width + TOKEN_GAP;
        at
    };
    let places = list
        .items
        .iter()
        .map(|name| place(token_width(measure(ctx, name, 13.0, false))))
        .collect();
    let writing = place(measure(ctx, &list.typing, 13.0, false) + 2.0);
    (places, (writing.x, writing.y + TOKEN_HEIGHT / 2.0))
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    list: &TokenList,
    size: (f32, f32),
    dark: bool,
) -> Result<(), JsValue> {
    paint_backdrop(ctx, size.0, size.1);
    ctx.scale(f64::from(SCALE), f64::from(SCALE))?;
    let (x, y) = origin(size);
    let gray = |light: u8, night: u8| {
        let v = if dark { night } else { light };
        Color::rgba(v, v, v, 255)
    };
    block(
        ctx,
        rect(x, y, CARD.0, CARD.1),
        14.0,
        gray(255, 30),
        Some(gray(214, 70)),
    )?;
    words(
        ctx,
        "Para:",
        (x + 12.0, y + 22.0),
        13.0,
        gray(90, 170),
        TextAlign::Left,
    )?;
    let (places, writing) = layout(ctx, list, size);
    for (index, (name, at)) in list.items.iter().zip(places).enumerate() {
        let tag = token(at, name, list.selected == Some(index), dark);
        paint_panel(ctx, &tag.panel)?;
        paint_text(ctx, &tag.text)?;
        let (cx, cy) = tag.chevron;
        let ink = if list.selected == Some(index) || dark {
            "#ffffff"
        } else {
            "#26262a"
        };
        line(
            ctx,
            &[(cx - 3.0, cy - 1.2), (cx, cy + 1.8), (cx + 3.0, cy - 1.2)],
            1.2,
            ink,
        );
    }
    words(
        ctx,
        &list.typing,
        writing,
        13.0,
        gray(20, 240),
        TextAlign::Left,
    )?;
    let caret = writing.0 + measure(ctx, &list.typing, 13.0, false) + 1.0;
    line(
        ctx,
        &[(caret, writing.1 - 8.0), (caret, writing.1 + 8.0)],
        1.4,
        "#0a84ff",
    );
    block(
        ctx,
        rect(x + 12.0, y + 72.0, CARD.0 - 24.0, 1.0),
        0.0,
        gray(228, 62),
        None,
    )?;
    words(
        ctx,
        "Escribe un nombre y pulsa Enter. Borra con Suprimir.",
        (x + CARD.0 / 2.0, y + 92.0),
        11.0,
        gray(130, 140),
        TextAlign::Center,
    )
}
