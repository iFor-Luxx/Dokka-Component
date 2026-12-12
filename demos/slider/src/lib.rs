//! Demo del deslizador: dos barras en una tarjeta. La de abajo lleva la marca
//! del valor de fábrica (`neutral`). Mantén pulsado o arrastra el tirador.

use dokka_scene::{Panel, Rect};
use dokka_slider::{
    SliderColors, SliderProps, Swell, slider_hit, slider_liquid, slider_track_bounds,
    slider_value_at,
};
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{
    Demo, Input, Response, glass_card, paint_glass, paint_lifted, paint_panel, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PANEL_WIDTH: f32 = 320.0;
const PANEL_HEIGHT: f32 = 150.0;
const SLIDER_WIDTH: f32 = 260.0;
const SLIDER_HEIGHT: f32 = 28.0;

struct SliderDemo {
    theme: SiteTheme,
    values: [f32; 2],
    neutral: [Option<f32>; 2],
    dragging: Option<usize>,
    swells: [Swell; 2],
    last_frame: Option<f64>,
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
        self.theme.sync();
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let colors = SliderColors::card(&self.theme);
        let card = Panel {
            bounds: Self::panel(size),
            corner_radius: 20.0,
            border_width: 1.0,
            tint: self.theme.tray.panel,
            border: self.theme.tray.panel_border,
        };
        paint_glass(ctx, &glass_card(&self.theme, card))?;
        for index in 0..2 {
            let track = slider_track_bounds(Self::area(size, index));
            let props = SliderProps {
                value: self.values[index],
                neutral: self.neutral[index],
                active: true,
            };
            let swell = self.swells[index];
            let [bar, fill, tick, knob] = slider_liquid(track, &props, &colors, &swell);
            for panel in [bar, fill, tick] {
                paint_panel(ctx, &panel)?;
            }
            if swell.lift() > 0.0 {
                paint_lifted(ctx, &knob, swell.lift())?;
            } else {
                paint_panel(ctx, &knob)?;
            }
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Down { x, y } => {
                if let Some((index, value)) = self.hit(size, x, y) {
                    self.dragging = Some(index);
                    self.swells[index].press();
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
                let was_dragging = self.dragging.take().is_some();
                for swell in &mut self.swells {
                    swell.release();
                }
                Response {
                    redraw: was_dragging,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32);
        self.last_frame = Some(now_ms);
        let [first, second] = &mut self.swells;
        let moved = first.tick(seconds);
        second.tick(seconds) || moved
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(SliderDemo {
        theme: SiteTheme::new(),
        values: [0.6, 0.5],
        neutral: [None, Some(0.5)],
        dragging: None,
        swells: [Swell::default(); 2],
        last_frame: None,
    })
}
