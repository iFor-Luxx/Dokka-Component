//! Demo de la batería de la barra con su porcentaje.

use dokka_battery_panel::BatteryPanelIcons;
use dokka_menubar_battery::{menubar_battery, menubar_battery_size};
use dokka_scene::IconImage;
use dokka_scene::{Color, Panel, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_panel, run};
use dokka_web_canvas::{paint_icon, paint_text};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Las piezas de la barra son pequeñas: se muestran al doble.
const ZOOM: f32 = 2.5;

struct Piece {
    theme: Theme,
    hovered: bool,
}

impl Piece {
    /// Hueco de la pieza, en las coordenadas sin ampliar.
    fn cell(size: (f32, f32)) -> Rect {
        let width = menubar_battery_size(true).width;
        Rect {
            x: (size.0 / ZOOM - width) / 2.0,
            y: (size.1 / ZOOM - 30.0) / 2.0,
            width,
            height: 30.0,
        }
    }
}

impl Demo for Piece {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(200.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let cell = Self::cell(size);
        ctx.save();
        ctx.scale(f64::from(ZOOM), f64::from(ZOOM))?;
        // La barra es blanca sobre el fondo de pantalla: aquí, un azul oscuro.
        let wallpaper = Color::rgba(46, 62, 96, 255);
        paint_panel(
            ctx,
            &Panel {
                bounds: Rect {
                    x: cell.x - 16.0,
                    width: cell.width + 32.0,
                    ..cell
                },
                corner_radius: 8.0,
                border_width: 0.0,
                tint: wallpaper,
                border: wallpaper,
            },
        )?;
        let active = self.hovered;
        let theme = &self.theme;
        let image = IconImage::Drawing(BatteryPanelIcons::new(theme).menubar(82, false));
        let (hover, icon, percent) = menubar_battery(theme, cell, Some(image), Some(82), active);
        paint_panel(ctx, &hover)?;
        paint_icon(ctx, &icon)?;
        if let Some(percent) = percent {
            paint_text(ctx, &percent)?;
        }
        ctx.restore();
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = self.hovered;
        let cell = Self::cell(size);
        match input {
            Input::Move { x, y } => {
                let (x, y) = (x / ZOOM, y / ZOOM);
                self.hovered = x >= cell.x
                    && x < cell.x + cell.width
                    && y >= cell.y
                    && y < cell.y + cell.height;
            }
            Input::Leave => self.hovered = false,
            _ => {}
        }
        Response {
            redraw: before != self.hovered,
            pointer: self.hovered,
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(Piece {
        theme: dokka_theme::light(),
        hovered: false,
    })
}
