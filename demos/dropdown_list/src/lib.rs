//! Demo de la casilla con lista: se abre, se desplaza con la rueda y se elige.

use dokka_dropdown_list::{
    DropdownHit, DropdownProps, dropdown_list, dropdown_list_height, dropdown_list_hit,
    dropdown_list_visible,
};
use dokka_scene::{Panel, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAD: f32 = 16.0;
const WIDTH: f32 = 420.0;
const TOP: f32 = 40.0;
const ZONES: [&str; 10] = [
    "(UTC-08:00) Los Ángeles",
    "(UTC-06:00) Ciudad de México",
    "(UTC-05:00) Bogotá, Lima",
    "(UTC-04:00) Santiago",
    "(UTC-03:00) Buenos Aires",
    "(UTC+00:00) Londres",
    "(UTC+01:00) Madrid",
    "(UTC+03:00) Moscú",
    "(UTC+05:30) Nueva Delhi",
    "(UTC+09:00) Tokio",
];

/// Fondo de la ventana de ajustes donde vive la pieza.
fn stage(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
    size: (f32, f32),
) -> Result<(), JsValue> {
    paint_backdrop(ctx, size.0, size.1);
    paint_panel(
        ctx,
        &Panel {
            bounds: Rect {
                x: bounds.x - PAD,
                y: bounds.y - PAD,
                width: bounds.width + PAD * 2.0,
                height: bounds.height + PAD * 2.0,
            },
            corner_radius: 20.0,
            border_width: 1.0,
            tint: theme.settings.window,
            border: theme.settings.window_border,
        },
    )
}

struct DropdownDemo {
    theme: Theme,
    selected: usize,
    open: bool,
    first: usize,
    hovered: bool,
}

impl DropdownDemo {
    fn props(&self) -> DropdownProps<'static> {
        DropdownProps {
            label: "Zona horaria",
            options: &ZONES,
            selected: self.selected,
            open: self.open,
            first: self.first,
        }
    }

    fn corner(size: (f32, f32)) -> (f32, f32) {
        let width = WIDTH.min(size.0 - PAD * 4.0);
        ((size.0 - width) / 2.0, width)
    }

    fn under(&self, size: (f32, f32), x: f32, y: f32) -> Option<DropdownHit> {
        let (left, width) = Self::corner(size);
        dropdown_list_hit(left, TOP, width, &self.props(), x, y)
    }
}

impl Demo for DropdownDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        let open = DropdownProps {
            open: true,
            ..self.props()
        };
        Some(dropdown_list_height(&open) + TOP * 2.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let (left, width) = Self::corner(size);
        let props = self.props();
        let bounds = Rect {
            x: left,
            y: TOP,
            width,
            height: dropdown_list_height(&props),
        };
        stage(ctx, &self.theme, bounds, size)?;
        let parts = dropdown_list(&self.theme, left, TOP, width, &props);
        paint_panel(ctx, &parts.panel)?;
        for divider in &parts.dividers {
            paint_divider(ctx, divider);
        }
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = (self.selected, self.open, self.first);
        match input {
            Input::Move { x, y } => self.hovered = self.under(size, x, y).is_some(),
            Input::Down { x, y } => match self.under(size, x, y) {
                Some(DropdownHit::Toggle) => self.open = !self.open,
                Some(DropdownHit::Option(index)) => {
                    self.selected = index;
                    self.open = false;
                }
                None => self.open = false,
            },
            Input::Wheel { delta, .. } if self.open => {
                let last = ZONES.len().saturating_sub(dropdown_list_visible());
                self.first = if delta > 0.0 {
                    (self.first + 1).min(last)
                } else {
                    self.first.saturating_sub(1)
                };
            }
            Input::Leave => self.hovered = false,
            _ => {}
        }
        Response {
            redraw: before != (self.selected, self.open, self.first),
            pointer: self.hovered,
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(DropdownDemo {
        theme: dokka_theme::light(),
        selected: 2,
        open: true,
        first: 0,
        hovered: false,
    })
}
