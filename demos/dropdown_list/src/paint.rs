//! El cristal de la casilla y del menú, en claro y oscuro.

use dokka_dropdown_list::{
    DROPDOWN_LIST_RADIUS, DropdownListProps, dropdown_list_button, dropdown_list_menu,
};
use dokka_scene::{Color, Overlay, Panel, Rect, Shadow};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, paint_drop, paint_overlay, paint_shadow, paint_wallpaper, site_is_dark,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::{ListDemo, ZONES};

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 70),
    blur: 30.0,
    offset: (0.0, 12.0),
};

fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        theme.menu.background = Color::rgba(12, 12, 14, 185);
        theme.menu.border = Color::rgba(255, 255, 255, 50);
        theme.menu.text = Color::rgba(255, 255, 255, 255);
    } else {
        theme.menu.background = Color::rgba(255, 255, 255, 185);
        theme.menu.border = Color::rgba(0, 0, 0, 26);
    }
    theme
}

/// La escena sobre su cristal, que se pinta aparte.
fn over_glass(
    ctx: &CanvasRenderingContext2d,
    glass: &Panel,
    mut scene: Overlay,
) -> Result<(), JsValue> {
    paint_shadow(ctx, glass, &SHADOW)?;
    paint_drop(ctx, glass)?;
    scene.panel.tint.alpha = 0;
    scene.panel.border.alpha = 0;
    ctx.save();
    // Mientras crece, lo que aún no cabe queda oculto.
    let painted = clip_rounded(ctx, glass.bounds, glass.corner_radius)
        .and_then(|()| paint_overlay(ctx, &scene));
    ctx.restore();
    painted
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    size: (f32, f32),
    button: Rect,
    menu: Rect,
    demo: &ListDemo,
) -> Result<(), JsValue> {
    let dark = site_is_dark();
    let theme = theme(dark);
    paint_wallpaper(ctx, size.0, size.1, dark)?;
    let value = ZONES.get(demo.selected).copied().unwrap_or_default();
    if !demo.unfold.is_visible() {
        let closed = dropdown_list_button(&theme, button, value, demo.hovered);
        return over_glass(ctx, &closed.panel.clone(), closed);
    }
    let props = DropdownListProps {
        options: &ZONES,
        selected: demo.selected,
        highlighted: demo.highlighted,
    };
    let open = dropdown_list_menu(&theme, menu, &props);
    // El menú crece desde la casilla; las opciones no se mueven de su sitio.
    let (bounds, radius) = demo.unfold.frame(button, menu, DROPDOWN_LIST_RADIUS);
    let glass = Panel {
        bounds,
        corner_radius: radius,
        ..open.panel
    };
    over_glass(ctx, &glass, open)
}
