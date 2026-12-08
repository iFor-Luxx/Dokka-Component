//! El campo de cristal sobre el fondo, en claro u oscuro.

use dokka_scene::{Color, Rect, Shadow};
use dokka_text_field::{TextEdit, TextFieldProps, text_field};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, paint_drop, paint_icon, paint_panel, paint_shadow, paint_text, paint_wallpaper,
    site_is_dark, text_width,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 60),
    blur: 24.0,
    offset: (0.0, 8.0),
};

fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        theme.settings.card = Color::rgba(12, 12, 14, 170);
        theme.settings.card_border = Color::rgba(255, 255, 255, 50);
        theme.settings.row_text = Color::rgba(255, 255, 255, 255);
    } else {
        theme.settings.card = Color::rgba(255, 255, 255, 170);
        theme.settings.card_border = Color::rgba(0, 0, 0, 26);
    }
    theme
}

pub(crate) fn measure(ctx: Option<&CanvasRenderingContext2d>, text: &str) -> f32 {
    ctx.map_or(0.0, |ctx| text_width(ctx, text, 14.0, false).unwrap_or(0.0))
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    size: (f32, f32),
    bounds: Rect,
    edit: &TextEdit,
    focused: bool,
    caret_visible: bool,
) -> Result<(), JsValue> {
    let dark = site_is_dark();
    paint_wallpaper(ctx, size.0, size.1, dark)?;
    let props = TextFieldProps {
        placeholder: "Nombre del equipo",
        focused,
        caret_visible,
    };
    let parts = text_field(&theme(dark), bounds, edit, &props, &|text| {
        measure(Some(ctx), text)
    });
    paint_shadow(ctx, &parts.panel, &SHADOW)?;
    paint_drop(ctx, &parts.panel)?;
    if let Some(ring) = &parts.ring {
        paint_panel(ctx, ring)?;
    }
    // Medio píxel de más para que el cursor al final no quede cortado.
    let clip = Rect {
        width: parts.clip.width + 2.0,
        ..parts.clip
    };
    ctx.save();
    let inner = clip_rounded(ctx, clip, 0.0).and_then(|()| {
        if let Some(selection) = &parts.selection {
            paint_panel(ctx, selection)?;
        }
        paint_text(ctx, &parts.text)?;
        parts
            .caret
            .as_ref()
            .map_or(Ok(()), |caret| paint_panel(ctx, caret))
    });
    ctx.restore();
    inner?;
    parts
        .clear
        .as_ref()
        .map_or(Ok(()), |clear| paint_icon(ctx, clear))
}
