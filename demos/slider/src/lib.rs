//! Demo del deslizador: dos barras sobre el cristal ahumado de la barra superior.
//! La de abajo lleva la marca del valor de fábrica (`neutral`).

use dokka_scene::{Panel, Rect};
use dokka_slider::{
    SliderColors, SliderProps, slider_hit, slider_panels, slider_track_bounds, slider_value_at,
};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_glass, paint_panel, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PANEL_WIDTH: f32 = 320.0;
const PANEL_HEIGHT: f32 = 150.0;
const SLIDER_WIDTH: f32 = 260.0;
const SLIDER_HEIGHT: f32 = 28.0;

struct SliderDemo {
    theme: Theme,
    values: [f32; 2],
    neutral: [Option<f32>; 2],
    dragging: Option<usize>,
}

impl SliderDemo {
    fn panel(size: (f32, f32)) -> Rect {
        Rect {
            x: (size.0 - PANEL_WIDTH) / 2.0,
            y: (size.1 - PANEL_HEIGHT) / 2.0,
            width: PANEL_WIDTH,
            height: PANEL_HEIGHT,
        }
    }

    fn area(size: (f32, f32), index: usize) -> Rect {
        let panel = Self::panel(size);
        Rect {
            x: panel.x + (PANEL_WIDTH - SLIDER_WIDTH) / 2.0,
            y: panel.y + 28.0 + index as f32 * 62.0,
            width: SLIDER_WIDTH,
            height: SLIDER_HEIGHT,
        }
    }

    fn hit(&self, size: (f32, f32), x: f32, y: f32) -> Option<(usize, f32)> {
        (0..2).find_map(|i| slider_hit(Self::area(size, i), x, y).map(|v| (i, v)))
    }
}

impl Demo for SliderDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let colors = SliderColors::glass(&self.theme);
        paint_glass(
            ctx,
            &Panel {
                bounds: Self::panel(size),
                corner_radius: 20.0,
                border_width: 1.0,
                tint: self.theme.tray.panel,
                border: self.theme.tray.panel_border,
            },
        )?;
        for index in 0..2 {
            let track = slider_track_bounds(Self::area(size, index));
            let props = SliderProps {
                value: self.values[index],
                neutral: self.neutral[index],
                active: true,
            };
            for panel in slider_panels(track, &props, &colors) {
                paint_panel(ctx, &panel)?;
            }
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Down { x, y } => {
                if let Some((index, value)) = self.hit(size, x, y) {
                    self.dragging = Some(index);
                    self.values[index] = value;
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                Response::default()
            }
            Input::Move { x, y } => {
                if let Some(index) = self.dragging {
                    let track = slider_track_bounds(Self::area(size, index));
                    self.values[index] = slider_value_at(track, x);
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                Response {
                    redraw: false,
                    pointer: self.hit(size, x, y).is_some(),
                }
            }
            Input::Up { .. } | Input::Leave => {
                self.dragging = None;
                Response::default()
            }
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(SliderDemo {
        theme: dokka_theme::light(),
        values: [0.6, 0.5],
        neutral: [None, Some(0.5)],
        dragging: None,
    })
}
