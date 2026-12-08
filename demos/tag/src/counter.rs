//! Escenario del contador: un icono de correo y dos botones para probarlo.

use dokka_scene::{Color, Panel, Rect, Shadow, TextAlign};
use dokka_tag::badge;
use dokka_web_canvas::{paint_drop, paint_panel, paint_shadow, paint_text, paint_wallpaper};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{line, rect, words};

const ICON: f32 = 96.0;
const BUTTONS: [&str; 2] = ["Llega un mensaje", "Marcar como leídos"];
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 22.0,
    offset: (0.0, 8.0),
};

fn icon(size: (f32, f32)) -> Rect {
    rect(
        ((size.0 - ICON) / 2.0).round(),
        (size.1 / 2.0 - ICON).round(),
        ICON,
        ICON,
    )
}

fn button(size: (f32, f32), index: usize) -> Rect {
    let x = size.0 / 2.0 - 156.0 + index as f32 * 160.0;
    rect(x.round(), (size.1 / 2.0 + 44.0).round(), 152.0, 32.0)
}

/// El botón bajo el punto.
pub(crate) fn hit(size: (f32, f32), x: f32, y: f32) -> Option<usize> {
    (0..BUTTONS.len()).find(|&i| dokka_web_canvas::contains(&button(size, i), x, y))
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    count: u32,
    pop: f32,
    hovered: Option<usize>,
    size: (f32, f32),
    dark: bool,
) -> Result<(), JsValue> {
    paint_wallpaper(ctx, size.0, size.1, dark)?;
    let at = icon(size);
    let blue = Color::rgba(28, 134, 250, 255);
    let app = Panel {
        bounds: at,
        corner_radius: ICON * 0.23,
        border_width: 0.0,
        tint: blue,
        border: blue,
    };
    paint_shadow(ctx, &app, &SHADOW)?;
    paint_panel(ctx, &app)?;
    // El sobre.
    let (l, t, r, b) = (
        at.x + 20.0,
        at.y + 30.0,
        at.x + ICON - 20.0,
        at.y + ICON - 30.0,
    );
    line(
        ctx,
        &[(l, t), (r, t), (r, b), (l, b), (l, t)],
        4.0,
        "#ffffff",
    );
    line(
        ctx,
        &[(l, t), ((l + r) / 2.0, t + 22.0), (r, t)],
        4.0,
        "#ffffff",
    );
    if let Some(mark) = badge(count, at, pop) {
        paint_panel(ctx, &mark.panel)?;
        paint_text(ctx, &mark.text)?;
    }
    for (index, label) in BUTTONS.into_iter().enumerate() {
        let bounds = button(size, index);
        let alpha = if hovered == Some(index) { 40 } else { 0 };
        let veil = if dark { 30 + alpha } else { 140 + alpha * 2 };
        paint_drop(
            ctx,
            &Panel {
                bounds,
                corner_radius: bounds.height / 2.0,
                border_width: 1.0,
                tint: Color::rgba(255, 255, 255, veil),
                border: Color::rgba(255, 255, 255, if dark { 90 } else { 230 }),
            },
        )?;
        let ink = if dark {
            Color::rgba(255, 255, 255, 255)
        } else {
            Color::rgba(20, 20, 22, 255)
        };
        let center = (
            bounds.x + bounds.width / 2.0,
            bounds.y + bounds.height / 2.0,
        );
        words(ctx, label, center, 13.0, ink, TextAlign::Center)?;
    }
    let name = Color::rgba(255, 255, 255, 255);
    let below = (size.0 / 2.0, at.y + ICON + 14.0);
    words(ctx, "Correo", below, 13.0, name, TextAlign::Center)
}
