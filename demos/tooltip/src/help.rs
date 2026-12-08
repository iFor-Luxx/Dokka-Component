//! Escenario de la ayuda: la barra de una ventana del Finder, como en la imagen
//! de Apple, ampliada para verla bien.

use dokka_scene::{Color, Rect, Shadow};
use dokka_theme::Theme;
use dokka_tooltip::help_tag;
use dokka_web_canvas::{paint_drop, paint_shadow, paint_text};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{block, line, rect, words};

pub(crate) const SCALE: f32 = 1.6;
const WINDOW: (f32, f32) = (360.0, 170.0);
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 55),
    blur: 12.0,
    offset: (0.0, 4.0),
};
const HINTS: [&str; 3] = [
    "Ver las carpetas anteriores",
    "Ver las carpetas siguientes",
    "Cambiar la forma de ver",
];

/// Esquina de la ventana, en unidades sin ampliar.
fn origin(size: (f32, f32)) -> (f32, f32) {
    (
        ((size.0 / SCALE - WINDOW.0) / 2.0).max(0.0).round(),
        ((size.1 / SCALE - WINDOW.1) / 2.0).max(0.0).round(),
    )
}

/// Los tres botones: atrás, adelante y vista.
fn controls(size: (f32, f32)) -> [Rect; 3] {
    let (x, y) = origin(size);
    [
        rect(x + 12.0, y + 10.0, 29.0, 28.0),
        rect(x + 41.0, y + 10.0, 29.0, 28.0),
        rect(x + 305.0, y + 10.0, 43.0, 28.0),
    ]
}

/// El botón bajo el punto, dado en píxeles del lienzo.
pub(crate) fn hit(size: (f32, f32), x: f32, y: f32) -> Option<usize> {
    controls(size)
        .iter()
        .position(|c| dokka_web_canvas::contains(c, x / SCALE, y / SCALE))
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    size: (f32, f32),
    dark: bool,
    shown: Option<(usize, f32)>,
    pointer_x: f32,
) -> Result<(), JsValue> {
    ctx.scale(f64::from(SCALE), f64::from(SCALE))?;
    let (x, y) = origin(size);
    let gray = |light: u8, night: u8| {
        let v = if dark { night } else { light };
        Color::rgba(v, v, v, 255)
    };
    let edge = gray(214, 70);
    block(
        ctx,
        rect(x, y, WINDOW.0, WINDOW.1),
        14.0,
        gray(255, 30),
        Some(edge),
    )?;
    block(
        ctx,
        rect(x + 12.0, y + 10.0, 58.0, 28.0),
        14.0,
        gray(253, 44),
        Some(edge),
    )?;
    block(
        ctx,
        rect(x + 305.0, y + 10.0, 43.0, 28.0),
        14.0,
        gray(253, 44),
        Some(edge),
    )?;
    let ink = if dark { "#f0f0f2" } else { "#1c1c1e" };
    let middle = y + 24.0;
    let chevron = |at: f32, way: f32| {
        [
            (at - 2.5 * way, middle - 5.0),
            (at + 2.5 * way, middle),
            (at - 2.5 * way, middle + 5.0),
        ]
    };
    line(ctx, &chevron(x + 27.0, -1.0), 1.7, ink);
    line(ctx, &chevron(x + 56.0, 1.0), 1.7, ink);
    for (dx, dy) in [(0.0, 0.0), (7.0, 0.0), (0.0, 7.0), (7.0, 7.0)] {
        block(
            ctx,
            rect(x + 314.0 + dx, middle - 6.0 + dy, 5.0, 5.0),
            1.5,
            Color::rgba(0, 0, 0, 0),
            Some(gray(40, 235)),
        )?;
    }
    line(
        ctx,
        &[
            (x + 334.0, middle - 2.0),
            (x + 337.0, middle - 5.0),
            (x + 340.0, middle - 2.0),
        ],
        1.4,
        ink,
    );
    line(
        ctx,
        &[
            (x + 334.0, middle + 2.0),
            (x + 337.0, middle + 5.0),
            (x + 340.0, middle + 2.0),
        ],
        1.4,
        ink,
    );
    words(
        ctx,
        "Documentos",
        (x + 77.0, middle),
        13.0,
        true,
        gray(60, 232),
    )?;
    for column in 0..3 {
        let left = x + 34.0 + column as f32 * 112.0;
        block(
            ctx,
            rect(left, y + 68.0, 44.0, 44.0),
            10.0,
            gray(240, 52),
            None,
        )?;
        block(
            ctx,
            rect(left - 8.0, y + 126.0, 60.0, 8.0),
            3.0,
            gray(240, 52),
            None,
        )?;
    }
    let Some((index, opacity)) = shown else {
        return Ok(());
    };
    let (Some(control), Some(hint)) = (controls(size).get(index).copied(), HINTS.get(index)) else {
        return Ok(());
    };
    ctx.set_font("11px 'Segoe UI', system-ui, sans-serif");
    let width = ctx.measure_text(hint)?.width() as f32;
    let tag = help_tag(
        theme,
        hint,
        width,
        pointer_x / SCALE,
        control.y + control.height,
        origin(size).0 + WINDOW.0 - 8.0,
    );
    ctx.set_global_alpha(f64::from(opacity));
    paint_shadow(ctx, &tag.panel, &SHADOW)?;
    paint_drop(ctx, &tag.panel)?;
    // Un hilo fino lo separa de los fondos blancos.
    let rim = Color::rgba(0, 0, 0, if dark { 60 } else { 28 });
    let bounds = tag.panel.bounds;
    let clear = Color::rgba(0, 0, 0, 0);
    block(ctx, bounds, tag.panel.corner_radius, clear, Some(rim))?;
    paint_text(ctx, &tag.text)
}
