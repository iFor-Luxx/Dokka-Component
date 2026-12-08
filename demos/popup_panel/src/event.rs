//! El contenido de ejemplo: un evento del calendario, en tres tarjetas.

use dokka_popup_panel::{
    POPOVER_CARD_GAP, POPOVER_INSET, POPOVER_WIDTH, popover_card, popover_close,
};
use dokka_scene::{Color, Rect, Size, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{paint_panel, paint_text};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

pub(crate) const MAGENTA: &str = "#e233e8";
const GREEN: &str = "#30d158";
const GUESTS: [&str; 3] = ["Juan Chávez (organiza)", "Mei Chen", "Tomás Clark"];
const TITLE_CARD: f32 = 39.0;
const DATE_CARD: f32 = 62.0;
/// Centro de la primera y la última fila desde el borde de su tarjeta, y paso.
const GUEST_EDGE: f32 = 20.5;
const GUEST_ROW: f32 = 27.0;
const GUESTS_CARD: f32 = GUEST_EDGE * 2.0 + GUEST_ROW * (GUESTS.len() - 1) as f32;

/// Tamaño del popover pegado, sin cabecera.
pub(crate) const SIZE: Size = Size {
    width: POPOVER_WIDTH,
    height: POPOVER_INSET * 2.0 + TITLE_CARD + DATE_CARD + GUESTS_CARD + POPOVER_CARD_GAP * 2.0,
};

fn words(
    ctx: &CanvasRenderingContext2d,
    content: &str,
    at: (f32, f32),
    size: f32,
    is_bold: bool,
    color: Color,
) -> Result<(), JsValue> {
    paint_text(
        ctx,
        &Text {
            x: at.0,
            center_y: at.1,
            content: content.to_owned(),
            size,
            is_bold,
            color,
            align: TextAlign::Left,
        },
    )
}

fn circle(ctx: &CanvasRenderingContext2d, x: f32, y: f32, radius: f32) -> Result<(), JsValue> {
    ctx.begin_path();
    ctx.arc(
        f64::from(x),
        f64::from(y),
        f64::from(radius),
        0.0,
        std::f64::consts::TAU,
    )
}

fn stroke(ctx: &CanvasRenderingContext2d, from: (f32, f32), points: &[(f32, f32)]) {
    ctx.begin_path();
    ctx.move_to(f64::from(from.0), f64::from(from.1));
    for point in points {
        ctx.line_to(f64::from(point.0), f64::from(point.1));
    }
    ctx.stroke();
}

/// La ✕ y el título de la cabecera de un popover despegado.
pub(crate) fn header(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
) -> Result<(), JsValue> {
    let close = popover_close(bounds);
    let (x, y) = (close.x + close.width / 2.0, close.y + close.height / 2.0);
    circle(ctx, x, y, close.width / 2.0)?;
    ctx.set_fill_style_str(&dokka_web_canvas::css_color(theme.panel.text));
    ctx.fill();
    // El aspa, del color contrario al del círculo.
    let cross = if theme.panel.text.red > 128 {
        "#2a262c"
    } else {
        "#ffffff"
    };
    ctx.set_stroke_style_str(cross);
    ctx.set_line_width(1.6);
    ctx.set_line_cap("round");
    stroke(ctx, (x - 2.8, y - 2.8), &[(x + 2.8, y + 2.8)]);
    stroke(ctx, (x + 2.8, y - 2.8), &[(x - 2.8, y + 2.8)]);
    words(
        ctx,
        "Info",
        (bounds.x + 35.0, y),
        13.5,
        false,
        theme.panel.text,
    )
}

/// Las tarjetas, desde `top`.
pub(crate) fn content(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
    top: f32,
) -> Result<(), JsValue> {
    let text = theme.panel.text;
    let title = popover_card(theme, bounds, top, TITLE_CARD);
    paint_panel(ctx, &title)?;
    let left = title.bounds.x + 10.0;
    let middle = top + TITLE_CARD / 2.0;
    words(ctx, "Reunión de diseño", (left, middle), 17.0, true, text)?;
    let right = title.bounds.x + title.bounds.width;
    circle(ctx, right - 19.0, middle, 6.5)?;
    ctx.set_fill_style_str(MAGENTA);
    ctx.fill();

    let date_top = top + TITLE_CARD + POPOVER_CARD_GAP;
    paint_panel(ctx, &popover_card(theme, bounds, date_top, DATE_CARD))?;
    let date = "20 ago 2026   2:00 – 4:00 p. m.";
    words(ctx, date, (left, date_top + 18.0), 13.0, false, text)?;
    let repeat = "Se repite cada semana";
    words(ctx, repeat, (left, date_top + 44.0), 13.0, false, text)?;

    let guests_top = date_top + DATE_CARD + POPOVER_CARD_GAP;
    paint_panel(ctx, &popover_card(theme, bounds, guests_top, GUESTS_CARD))?;
    for (index, guest) in GUESTS.iter().enumerate() {
        let y = guests_top + GUEST_EDGE + index as f32 * GUEST_ROW;
        let x = title.bounds.x + 17.0;
        ctx.set_stroke_style_str(GREEN);
        ctx.set_line_width(1.4);
        ctx.set_line_cap("round");
        circle(ctx, x, y, 6.5)?;
        ctx.stroke();
        stroke(
            ctx,
            (x - 2.8, y + 0.2),
            &[(x - 0.8, y + 2.4), (x + 3.0, y - 2.2)],
        );
        words(ctx, guest, (title.bounds.x + 32.0, y), 13.0, false, text)?;
    }
    Ok(())
}
