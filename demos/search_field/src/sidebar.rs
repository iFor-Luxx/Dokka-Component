//! Estilo Ajustes: la casilla arriba de la barra lateral y las secciones
//! filtrándose debajo.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Panel, Rect, Shadow};
use dokka_search_field::{
    search_magnifier_at, search_matches, search_panel_at, settings_search_cursor,
    settings_search_text,
};
use dokka_theme::{Theme, settings};
use dokka_web_canvas::{
    paint_cursor, paint_drop, paint_icon, paint_panel, paint_shadow, paint_text,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{block, clear, rect, words};

const SECTIONS: [(&str, (u8, u8, u8)); 8] = [
    ("General", (142, 142, 147)),
    ("Dock", (0, 122, 255)),
    ("Launchpad", (175, 82, 222)),
    ("Barra superior", (255, 45, 85)),
    ("Apariencia", (48, 200, 190)),
    ("Batería", (52, 199, 89)),
    ("Atajos", (255, 149, 0)),
    ("Acerca de", (255, 59, 48)),
];
const ROW: f32 = 32.0;
const MARGIN: f32 = 10.0;

fn card(size: (f32, f32)) -> Rect {
    let width = settings::search_width() + MARGIN * 2.0;
    let height = settings::SEARCH_HEIGHT + MARGIN * 3.0 + ROW * SECTIONS.len() as f32;
    rect(
        ((size.0 - width) / 2.0).round(),
        ((size.1 - height) / 2.0).round(),
        width,
        height,
    )
}

/// La casilla dentro de la barra lateral.
pub(crate) fn field(size: (f32, f32)) -> Rect {
    let card = card(size);
    rect(
        card.x + MARGIN,
        card.y + MARGIN,
        settings::search_width(),
        settings::SEARCH_HEIGHT,
    )
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    magnifier: &Arc<Drawing>,
    query: &str,
    cursor: bool,
    size: (f32, f32),
) -> Result<(), JsValue> {
    let panel = Panel {
        bounds: card(size),
        corner_radius: settings::SEARCH_RADIUS + MARGIN,
        border_width: 1.0,
        tint: theme.tray.panel,
        border: theme.tray.panel_border,
    };
    let shadow = Shadow {
        color: Color::rgba(0, 0, 0, 60),
        blur: 28.0,
        offset: (0.0, 10.0),
    };
    paint_shadow(ctx, &panel, &shadow)?;
    paint_drop(ctx, &panel)?;
    let bounds = field(size);
    let colors = &theme.settings;
    paint_panel(
        ctx,
        &search_panel_at(
            colors.search_background,
            colors.search_border,
            bounds,
            settings::SEARCH_RADIUS,
            settings::SEARCH_BORDER_WIDTH,
        ),
    )?;
    paint_icon(
        ctx,
        &search_magnifier_at(
            colors.search_icon,
            bounds.x + settings::SEARCH_ICON_INSET,
            bounds.y + (bounds.height - settings::SEARCH_ICON_SIDE) / 2.0,
            settings::SEARCH_ICON_SIDE,
            magnifier,
        ),
    )?;
    let ink = if query.is_empty() {
        colors.search_icon
    } else {
        colors.search_text
    };
    paint_text(ctx, &settings_search_text(ink, bounds, query))?;
    paint_cursor(
        ctx,
        &settings_search_cursor(colors.search_text, bounds, query, cursor),
    )?;
    clear(ctx, bounds, query)?;

    let mut y = bounds.y + bounds.height + MARGIN;
    let mut found = false;
    for (name, (r, g, b)) in SECTIONS {
        if !search_matches(name, query) {
            continue;
        }
        found = true;
        let badge = rect(bounds.x + 6.0, y + 6.0, 20.0, 20.0);
        block(ctx, badge, 6.0, Color::rgba(r, g, b, 255))?;
        words(
            ctx,
            name,
            (badge.x + 30.0, y + ROW / 2.0),
            13.0,
            colors.row_text,
        )?;
        y += ROW;
    }
    if !found {
        words(
            ctx,
            "Sin resultados",
            (bounds.x + 6.0, y + ROW / 2.0),
            13.0,
            colors.search_icon,
        )?;
    }
    Ok(())
}
