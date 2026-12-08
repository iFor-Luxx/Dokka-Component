//! El botón de ayuda de la barra y su consejo de Tooltip, que explica cómo
//! elegir varias filas.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shadow, Shape, Text, TextAlign};
use dokka_theme::Theme;
use dokka_tooltip::{Tip, tip_below, tip_close, tip_outline, tip_texts};
use dokka_web_canvas::{paint_fluid, paint_icon, paint_panel, paint_shadow, paint_text};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

const TITLE: &str = "Elige varias filas";
const LINES: [&str; 2] = [
    "Con Ctrl sumas filas sueltas",
    "y con Shift, un tramo seguido.",
];
const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 28.0,
    offset: (0.0, 10.0),
};

/// El botón, a la derecha de la barra de la ventana.
pub(crate) fn button(bar: Rect) -> Rect {
    let side = 34.0;
    Rect {
        x: bar.x + bar.width - side - 14.0,
        y: bar.y + (bar.height - side) / 2.0,
        width: side,
        height: side,
    }
}

/// El consejo, colgado del botón.
pub(crate) fn place(button: Rect, screen_width: f32) -> Tip {
    tip_below(button, LINES.len(), screen_width - 8.0)
}

pub(crate) fn paint_button(
    ctx: &CanvasRenderingContext2d,
    at: Rect,
    dark: bool,
    open: bool,
) -> Result<(), JsValue> {
    let white = |alpha| Color::rgba(255, 255, 255, alpha);
    let (tint, border, ink) = match (dark, open) {
        (false, false) => (
            white(255),
            Color::rgba(0, 0, 0, 16),
            Color::rgba(40, 40, 44, 230),
        ),
        (false, true) => (
            Color::rgba(226, 226, 232, 255),
            Color::rgba(0, 0, 0, 16),
            Color::rgba(40, 40, 44, 255),
        ),
        (true, false) => (white(20), white(40), white(220)),
        (true, true) => (white(52), white(60), white(255)),
    };
    let circle = Panel {
        bounds: at,
        corner_radius: at.width / 2.0,
        border_width: 1.0,
        tint,
        border,
    };
    if !dark {
        let soft = Shadow {
            color: Color::rgba(0, 0, 0, 28),
            blur: 14.0,
            offset: (0.0, 4.0),
        };
        paint_shadow(ctx, &circle, &soft)?;
    }
    paint_panel(ctx, &circle)?;
    paint_text(
        ctx,
        &Text {
            x: at.x + at.width / 2.0,
            center_y: at.y + at.height / 2.0,
            content: "?".to_owned(),
            size: 17.0,
            is_bold: true,
            color: ink,
            align: TextAlign::Center,
        },
    )
}

/// `progress` va de 0 (cerrado) a 1 (abierto): la tarjeta sale de la punta.
pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    tip: Tip,
    dark: bool,
    progress: f32,
) -> Result<(), JsValue> {
    let mut theme = theme.clone();
    let rgba = Color::rgba;
    (theme.tooltip.tint, theme.tooltip.border, theme.tooltip.text) = if dark {
        (
            rgba(52, 50, 58, 240),
            rgba(255, 255, 255, 90),
            rgba(255, 255, 255, 255),
        )
    } else {
        (
            rgba(250, 250, 252, 244),
            rgba(255, 255, 255, 255),
            rgba(20, 20, 22, 255),
        )
    };
    let (ox, oy) = (f64::from(tip.tip.0), f64::from(tip.tip.1));
    let scale = f64::from(0.7 + 0.3 * progress);
    ctx.set_global_alpha(f64::from((progress * 1.4).min(1.0)));
    ctx.translate(ox, oy)?;
    ctx.scale(scale, scale)?;
    ctx.translate(-ox, -oy)?;

    let outline = tip_outline(tip);
    let look = Panel {
        bounds: tip.bounds,
        corner_radius: 0.0,
        border_width: 1.2,
        tint: theme.tooltip.tint,
        border: theme.tooltip.border,
    };
    paint_fluid(ctx, std::slice::from_ref(&outline), &look, Some(&SHADOW))?;
    // El hilo que la separa de un fondo del mismo tono.
    ctx.begin_path();
    for (index, (x, y)) in outline.iter().enumerate() {
        if index == 0 {
            ctx.move_to(f64::from(*x), f64::from(*y));
        } else {
            ctx.line_to(f64::from(*x), f64::from(*y));
        }
    }
    ctx.close_path();
    ctx.set_line_width(0.7);
    ctx.set_stroke_style_str("rgba(0, 0, 0, 0.18)");
    ctx.stroke();

    for text in tip_texts(&theme, tip.bounds, TITLE, &LINES) {
        paint_text(ctx, &text)?;
    }
    let close = tip_close(tip.bounds);
    let circle = Color::rgba(128, 128, 134, if dark { 90 } else { 50 });
    paint_panel(
        ctx,
        &Panel {
            bounds: close,
            corner_radius: close.width / 2.0,
            border_width: 0.0,
            tint: circle,
            border: circle,
        },
    )?;
    let side = 12.0;
    paint_icon(
        ctx,
        &Icon {
            x: close.x + (close.width - side) / 2.0,
            y: close.y + (close.height - side) / 2.0,
            side,
            image: Some(IconImage::Drawing(Arc::new(Drawing {
                shapes: vec![Shape::Glyph {
                    glyph: lucide_icons::Icon::X.unicode(),
                    x: 50.0,
                    y: 50.0,
                    size: 110.0,
                    color: Color::rgba(140, 140, 146, 255),
                }],
            }))),
            placeholder: Color::rgba(0, 0, 0, 0),
            placeholder_radius: 0.0,
        },
    )
}
