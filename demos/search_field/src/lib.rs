//! Demo del campo de búsqueda: pulsa para enfocar y escribe. Dos estilos, cada
//! uno sobre su fondo: el de la barra de ajustes y el del Launchpad.
//!
//! Las medidas del Launchpad escalan con su pantalla, así que se calculan sobre
//! una de 2560×1440 y se centran en la demo.

use std::sync::Arc;

use dokka_icons::{search_field_icon, search_icon};
use dokka_scene::{Color, Drawing, Panel, Rect, Size};
use dokka_search_field::{
    SearchFieldProps, search_contains, search_contains_at, search_cursor, search_label,
    search_magnifier, search_magnifier_at, search_panel, search_panel_at, settings_search_cursor,
    settings_search_text,
};
use dokka_theme::{Theme, launchpad, settings};
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_cursor, paint_glass, paint_icon, paint_panel,
    paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const SCREEN: Size = Size {
    width: 2560.0,
    height: 1440.0,
};
/// Cada cuánto parpadea el cursor, en milisegundos.
const BLINK_MS: f64 = 530.0;
const MAX_CHARACTERS: usize = 32;
/// Aire del fondo oscuro alrededor de la casilla del Launchpad.
const STAGE_PADDING: f32 = 48.0;
const STAGE_RADIUS: f32 = 20.0;
/// Azul marino del escenario oscuro, para que el estilo blanco se lea.
const STAGE: Color = Color::rgba(0x04, 0x0e, 0x1c, 255);

struct SearchDemo {
    theme: Theme,
    magnifier: Arc<Drawing>,
    settings_magnifier: Arc<Drawing>,
    launchpad_style: bool,
    query: String,
    focused: bool,
    cursor_visible: bool,
    last_blink: f64,
}

impl SearchDemo {
    fn props(&self) -> SearchFieldProps {
        SearchFieldProps {
            screen: SCREEN,
            query: self.query.clone(),
            focused: self.focused,
            cursor_visible: self.cursor_visible,
        }
    }

    fn offset(size: (f32, f32)) -> (f32, f32) {
        let middle =
            launchpad::search_top(SCREEN.height) + launchpad::search_height(SCREEN.height) / 2.0;
        (size.0 / 2.0 - SCREEN.width / 2.0, size.1 / 2.0 - middle)
    }

    /// Casilla de la barra de ajustes, centrada en la demo.
    fn settings_bounds(size: (f32, f32)) -> Rect {
        Rect {
            x: (size.0 - settings::search_width()) / 2.0,
            y: (size.1 - settings::SEARCH_HEIGHT) / 2.0,
            width: settings::search_width(),
            height: settings::SEARCH_HEIGHT,
        }
    }

    fn contains(&self, size: (f32, f32), x: f32, y: f32) -> bool {
        if self.launchpad_style {
            let (dx, dy) = Self::offset(size);
            search_contains(&self.props(), x - dx, y - dy)
        } else {
            search_contains_at(Self::settings_bounds(size), x, y)
        }
    }

    /// La casilla sobre un trozo de barra lateral, como en la ventana de ajustes.
    fn draw_settings(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let colors = &self.theme.settings;
        let bounds = Self::settings_bounds(size);
        let margin = settings::SIDEBAR_MARGIN;
        let mut card = Panel {
            bounds: Rect {
                x: bounds.x - margin,
                y: bounds.y - margin,
                width: bounds.width + margin * 2.0,
                height: bounds.height + margin * 2.0,
            },
            corner_radius: settings::SEARCH_RADIUS + margin,
            border_width: settings::SIDEBAR_BORDER_WIDTH,
            tint: colors.window,
            border: colors.window_border,
        };
        // Primero el fondo opaco de la ventana y encima el de la barra lateral.
        paint_panel(ctx, &card)?;
        card.tint = colors.sidebar;
        card.border = colors.sidebar_border;
        paint_panel(ctx, &card)?;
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
                &self.settings_magnifier,
            ),
        )?;
        paint_text(
            ctx,
            &settings_search_text(colors.search_text, bounds, &self.query),
        )?;
        paint_cursor(
            ctx,
            &settings_search_cursor(
                colors.search_text,
                bounds,
                &self.query,
                self.focused && self.cursor_visible,
            ),
        )
    }

    fn draw_launchpad(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let width = launchpad::search_width(SCREEN.width) + STAGE_PADDING * 2.0;
        let height = launchpad::search_height(SCREEN.height) + STAGE_PADDING * 2.0;
        paint_panel(
            ctx,
            &Panel {
                bounds: Rect {
                    x: (size.0 - width) / 2.0,
                    y: (size.1 - height) / 2.0,
                    width,
                    height,
                },
                corner_radius: STAGE_RADIUS,
                border_width: 0.0,
                tint: STAGE,
                border: STAGE,
            },
        )?;
        let (dx, dy) = Self::offset(size);
        ctx.save();
        ctx.translate(f64::from(dx), f64::from(dy))?;
        let props = self.props();
        paint_glass(ctx, &search_panel(&self.theme, &props))?;
        paint_icon(ctx, &search_magnifier(&self.theme, &props, &self.magnifier))?;
        paint_text(ctx, &search_label(&self.theme, &props))?;
        if self.focused {
            paint_cursor(ctx, &search_cursor(&self.theme, &props))?;
        }
        ctx.restore();
        Ok(())
    }
}

impl Demo for SearchDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        if self.launchpad_style {
            self.draw_launchpad(ctx, size)
        } else {
            self.draw_settings(ctx, size)
        }
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Down { x, y } => {
                self.focused = self.contains(size, x, y);
                self.cursor_visible = true;
                Response {
                    redraw: true,
                    pointer: self.focused,
                }
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: self.contains(size, x, y),
            },
            Input::Key { key } if self.focused => {
                let mut chars = key.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None)
                        if !c.is_control() && self.query.chars().count() < MAX_CHARACTERS =>
                    {
                        self.query.push(c);
                    }
                    _ if key == "Backspace" => {
                        self.query.pop();
                    }
                    _ => return Response::default(),
                }
                self.cursor_visible = true;
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            _ => Response::default(),
        }
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.launchpad_style = match id {
            "ajustes" => false,
            "launchpad" => true,
            _ => return false,
        };
        self.focused = false;
        true
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        if !self.focused {
            return false;
        }
        if now_ms - self.last_blink >= BLINK_MS {
            self.cursor_visible = !self.cursor_visible;
            self.last_blink = now_ms;
        }
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    run(SearchDemo {
        magnifier: Arc::new(search_field_icon(theme.launchpad.search_text)),
        settings_magnifier: Arc::new(search_icon(theme.settings.search_icon)),
        launchpad_style: false,
        theme,
        query: String::new(),
        focused: false,
        cursor_visible: true,
        last_blink: 0.0,
    })
}
