//! Estilo Barra: la casilla de cristal de una barra de herramientas, con halo
//! al enfocarla y sugerencias debajo.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Panel, Rect, Shadow, TextCursor};
use dokka_search_field::{
    search_halo, search_magnifier_at, search_matches, suggestion_highlight, suggestion_menu,
    suggestion_radius, suggestion_row, text_cursor,
};
use dokka_theme::Theme;
use dokka_web_canvas::{
    clip_rounded, paint_cursor, paint_drop, paint_icon, paint_panel, paint_shadow,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{clear, rect, words};

/// Ampliación, para verla bien.
pub(crate) const SCALE: f32 = 1.35;
const IDEAS: [&str; 6] = [
    "Equipo de diseño",
    "Notas de la reunión",
    "Nuevos diseños",
    "Lista de la compra",
    "Ideas para el viaje",
    "Presupuesto",
];
const SHOWN: usize = 3;
const TEXT_LEFT: f32 = 32.0;

/// La casilla, en las medidas sin ampliar.
pub(crate) fn field(size: (f32, f32)) -> Rect {
    let width = 240.0;
    rect(
        ((size.0 / SCALE - width) / 2.0).round(),
        (size.1 / SCALE / 2.0 - 70.0).round(),
        width,
        32.0,
    )
}

/// Las sugerencias que casan con lo escrito.
pub(crate) fn suggestions(query: &str) -> Vec<&'static str> {
    IDEAS
        .into_iter()
        .filter(|idea| search_matches(idea, query))
        .take(SHOWN)
        .collect()
}

fn glass(theme: &Theme, bounds: Rect, radius: f32) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 1.0,
        tint: theme.tray.panel,
        border: theme.tray.panel_border,
    }
}

fn shadowed(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    let shadow = Shadow {
        color: Color::rgba(0, 0, 0, 50),
        blur: 18.0,
        offset: (0.0, 6.0),
    };
    paint_shadow(ctx, panel, &shadow)?;
    paint_drop(ctx, panel)
}

pub(crate) struct Toolbar<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) magnifier: &'a Arc<Drawing>,
    pub(crate) query: &'a str,
    pub(crate) focused: bool,
    pub(crate) cursor: bool,
    /// Sugerencia resaltada.
    pub(crate) chosen: usize,
    /// Cuánto del menú se ve, de 0 a 1.
    pub(crate) open: f32,
}

impl Toolbar<'_> {
    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let bounds = field(size);
        let colors = &self.theme.settings;
        shadowed(ctx, &glass(self.theme, bounds, bounds.height / 2.0))?;
        if self.focused {
            paint_panel(ctx, &search_halo(bounds))?;
        }
        paint_icon(
            ctx,
            &search_magnifier_at(
                colors.search_icon,
                bounds.x + 10.0,
                bounds.y + 8.0,
                16.0,
                self.magnifier,
            ),
        )?;
        let middle = bounds.y + bounds.height / 2.0;
        let (content, ink) = if self.query.is_empty() {
            ("Buscar", colors.search_icon)
        } else {
            (self.query, colors.search_text)
        };
        words(ctx, content, (bounds.x + TEXT_LEFT, middle), 14.0, ink)?;
        paint_cursor(
            ctx,
            &text_cursor(TextCursor {
                text_x: bounds.x + TEXT_LEFT,
                center_y: middle,
                content: self.query.to_owned(),
                size: 14.0,
                is_bold: false,
                max_x: bounds.x + bounds.width - 28.0,
                gap: 1.0,
                width: 1.5,
                height: 17.0,
                color: Color::rgba(0, 122, 255, 255),
                visible: self.focused && self.cursor,
            }),
        )?;
        clear(ctx, bounds, self.query)?;

        let list = suggestions(self.query);
        if self.open <= 0.01 || list.is_empty() {
            return Ok(());
        }
        let menu = suggestion_menu(bounds, list.len());
        let shown = Rect {
            height: menu.height * self.open.min(1.0),
            ..menu
        };
        let radius = suggestion_radius();
        shadowed(ctx, &glass(self.theme, shown, radius))?;
        ctx.save();
        let painted = clip_rounded(ctx, shown, radius).and_then(|()| {
            for (index, idea) in list.iter().enumerate() {
                let row = suggestion_row(menu, index);
                let chosen = index == self.chosen;
                if chosen {
                    paint_panel(ctx, &suggestion_highlight(menu, index))?;
                }
                let ink = if chosen {
                    Color::rgba(255, 255, 255, 255)
                } else {
                    colors.search_text
                };
                lens(ctx, (row.x + 11.0, row.y + row.height / 2.0), ink);
                words(
                    ctx,
                    idea,
                    (row.x + 24.0, row.y + row.height / 2.0),
                    13.0,
                    ink,
                )?;
            }
            Ok(())
        });
        ctx.restore();
        painted
    }
}

/// La lupa pequeña de cada sugerencia.
fn lens(ctx: &CanvasRenderingContext2d, at: (f32, f32), color: Color) {
    let (x, y) = (f64::from(at.0), f64::from(at.1));
    ctx.set_stroke_style_str(&dokka_web_canvas::css_color(color));
    ctx.set_line_width(1.3);
    ctx.set_line_cap("round");
    ctx.begin_path();
    if ctx
        .arc(x - 1.0, y - 1.0, 3.6, 0.0, std::f64::consts::TAU)
        .is_ok()
    {
        ctx.move_to(x + 1.7, y + 1.7);
        ctx.line_to(x + 4.4, y + 4.4);
        ctx.stroke();
    }
}
