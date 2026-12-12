//! Lo que comparten las tres: colores, ventana, botones y letras.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{paint_icon, paint_panel, paint_shadow, paint_text};
use dokka_window::{WindowProps, window};
use dokka_window_controls::TrafficButtons;
use lucide_icons::Icon as Lucide;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

/// `Glide` se detiene cerca de su meta: va de 0 a este valor.
pub(crate) const FULL: f32 = 100.0;

pub(crate) fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    let colors = &mut theme.settings;
    if dark {
        let white = |alpha| Color::rgba(255, 255, 255, alpha);
        colors.window = Color::rgba(32, 32, 36, 255);
        colors.window_border = white(45);
        colors.row_text = white(255);
        colors.card = white(26);
        colors.card_border = white(36);
        colors.divider = white(30);
        colors.selection = Color::rgba(10, 112, 235, 255);
        // El texto de las casillas lo da el instalador: sin esto sale oscuro sobre la ventana oscura.
        theme.installer.text = white(235);
    } else {
        colors.card = Color::rgba(255, 255, 255, 215);
        colors.card_border = Color::rgba(0, 0, 0, 22);
        colors.divider = Color::rgba(0, 0, 0, 24);
    }
    theme
}

pub(crate) fn text(
    ctx: &CanvasRenderingContext2d,
    (x, center_y): (f32, f32),
    content: &str,
    color: Color,
    align: TextAlign,
) -> Result<(), JsValue> {
    paint_text(
        ctx,
        &Text {
            x,
            center_y,
            content: content.to_owned(),
            size: 13.0,
            is_bold: false,
            color,
            align,
        },
    )
}

pub(crate) fn fill(
    ctx: &CanvasRenderingContext2d,
    bounds: Rect,
    radius: f32,
    tint: Color,
) -> Result<(), JsValue> {
    paint_panel(
        ctx,
        &Panel {
            bounds,
            corner_radius: radius,
            border_width: 0.0,
            tint,
            border: tint,
        },
    )
}

pub(crate) fn glyph(
    ctx: &CanvasRenderingContext2d,
    icon: Lucide,
    (x, y): (f32, f32),
    color: Color,
) -> Result<(), JsValue> {
    let side = 15.0;
    paint_icon(
        ctx,
        &Icon {
            x: x - side / 2.0,
            y: y - side / 2.0,
            side,
            image: Some(IconImage::Drawing(Arc::new(Drawing {
                shapes: vec![Shape::Glyph {
                    glyph: icon.unicode(),
                    x: 50.0,
                    y: 50.0,
                    size: 96.0,
                    color,
                }],
            }))),
            placeholder: Color::rgba(0, 0, 0, 0),
            placeholder_radius: 0.0,
        },
    )
}

/// Una cápsula con texto; la principal, azul.
pub(crate) fn capsule(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
    label: &str,
    main: bool,
) -> Result<(), JsValue> {
    let colors = &theme.settings;
    let (back, ink) = if main {
        (colors.selection, colors.row_text_selected)
    } else {
        let grey = Color {
            alpha: 24,
            ..colors.row_text
        };
        (grey, colors.row_text)
    };
    fill(ctx, bounds, bounds.height / 2.0, back)?;
    let middle = (
        bounds.x + bounds.width / 2.0,
        bounds.y + bounds.height / 2.0,
    );
    text(ctx, middle, label, ink, TextAlign::Center)
}

/// La ventana con su sombra, semáforos y título.
pub(crate) fn frame(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
    title: &str,
) -> Result<(), JsValue> {
    let parts = window(
        theme,
        &TrafficButtons::new(theme),
        bounds,
        &WindowProps {
            title,
            ..WindowProps::default()
        },
    );
    paint_shadow(ctx, &parts.frame, &parts.shadow)?;
    paint_panel(ctx, &parts.frame)?;
    for control in &parts.controls {
        paint_icon(ctx, control)?;
    }
    paint_text(ctx, &parts.title)
}
