//! Colores en claro y oscuro, el botón y el cristal del menú.

use dokka_dropdown_menu::DropdownStyle;
use dokka_scene::{Color, Overlay, Panel, Rect, Shadow, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{paint_drawing, paint_drop, paint_overlay, paint_shadow, paint_text};
use lucide_icons::Icon;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::rows::glyph;

pub const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 30.0,
    offset: (0.0, 12.0),
};

/// Los colores del menú en claro y en oscuro.
pub fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        theme.menu.background = Color::rgba(12, 12, 14, 170);
        theme.menu.border = Color::rgba(255, 255, 255, 50);
        theme.menu.text = Color::rgba(255, 255, 255, 255);
    } else {
        theme.menu.background = Color::rgba(255, 255, 255, 150);
        theme.menu.border = Color::rgba(0, 0, 0, 26);
    }
    theme
}

fn chevron_or_dots(
    ctx: &CanvasRenderingContext2d,
    icon: Icon,
    color: Color,
    (center_x, center_y): (f32, f32),
    side: f32,
) -> Result<(), JsValue> {
    let (x, y) = (center_x - side / 2.0, center_y - side / 2.0);
    paint_drawing(ctx, &glyph(icon, color), x, y, side)
}

/// Lo que lleva el botón: "Opciones" con su flecha, o tres puntos.
pub fn face(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    style: DropdownStyle,
    trigger: Rect,
) -> Result<(), JsValue> {
    let middle = trigger.y + trigger.height / 2.0;
    let center = trigger.x + trigger.width / 2.0;
    let mut color = theme.menu.text;
    if style == DropdownStyle::Compact {
        return chevron_or_dots(ctx, Icon::Ellipsis, color, (center, middle), 20.0);
    }
    let label = Text {
        x: center - 11.0,
        center_y: middle,
        content: "Opciones".to_string(),
        size: 14.0,
        is_bold: true,
        color,
        align: TextAlign::Center,
    };
    paint_text(ctx, &label)?;
    color.alpha = 150;
    let arrow = (trigger.x + trigger.width - 28.0, middle);
    chevron_or_dots(ctx, Icon::ChevronDown, color, arrow, 16.0)
}

/// El botón: de cristal, en píldora o redondo según su ancho.
pub fn button(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    style: DropdownStyle,
    trigger: Rect,
    hovered: bool,
) -> Result<(), JsValue> {
    let mut tint = theme.menu.background;
    if hovered {
        tint.alpha = tint.alpha.saturating_add(40);
    }
    let pill = Panel {
        bounds: trigger,
        corner_radius: trigger.height / 2.0,
        border_width: 1.0,
        tint,
        border: theme.menu.border,
    };
    paint_drop(ctx, &pill)?;
    face(ctx, theme, style, trigger)
}

/// El menú asentado: su sombra, la gota de cristal y encima las filas.
pub fn glass(ctx: &CanvasRenderingContext2d, mut overlay: Overlay) -> Result<(), JsValue> {
    paint_shadow(ctx, &overlay.panel, &SHADOW)?;
    paint_drop(ctx, &overlay.panel)?;
    // El cristal ya está pintado: la escena solo pone lo que va encima.
    overlay.panel.tint.alpha = 0;
    overlay.panel.border.alpha = 0;
    paint_overlay(ctx, &overlay)
}
