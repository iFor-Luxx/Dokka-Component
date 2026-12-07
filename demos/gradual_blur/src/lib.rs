//! Demo del desenfoque gradual: desplaza la lista con la rueda y mira cómo se
//! desenfoca al acercarse a los bordes de arriba y de abajo.

use dokka_gradual_blur::{GradualBlurProps, gradual_blur};
use dokka_scene::{BlurEdge, Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, backdrop_color, paint_backdrop, paint_gradual_blur, paint_panel,
    paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const ROWS: usize = 24;
const ROW_HEIGHT: f32 = 52.0;
const ROW_WIDTH: f32 = 320.0;
/// Alto de cada franja desenfocada.
const EDGE_HEIGHT: f32 = 90.0;

struct BlurDemo {
    theme: Theme,
    scroll: f32,
}

impl BlurDemo {
    fn limit(size: (f32, f32)) -> f32 {
        (ROWS as f32 * ROW_HEIGHT - size.1 + EDGE_HEIGHT).max(0.0)
    }
}

impl Demo for BlurDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let left = (size.0 - ROW_WIDTH) / 2.0;
        for index in 0..ROWS {
            let top = EDGE_HEIGHT / 2.0 + index as f32 * ROW_HEIGHT - self.scroll;
            if top > size.1 || top + ROW_HEIGHT < 0.0 {
                continue;
            }
            let color = self.theme.settings.badge[index % self.theme.settings.badge.len()];
            paint_panel(
                ctx,
                &Panel {
                    bounds: Rect {
                        x: left,
                        y: top,
                        width: ROW_WIDTH,
                        height: ROW_HEIGHT - 8.0,
                    },
                    corner_radius: 12.0,
                    border_width: 0.0,
                    tint: color,
                    border: color,
                },
            )?;
            paint_text(
                ctx,
                &Text {
                    x: left + ROW_WIDTH / 2.0,
                    center_y: top + (ROW_HEIGHT - 8.0) / 2.0,
                    content: format!("Elemento {}", index + 1),
                    size: 15.0,
                    is_bold: true,
                    color: dokka_scene::Color::rgba(255, 255, 255, 255),
                    align: TextAlign::Center,
                },
            )?;
        }
        for edge in [BlurEdge::Top, BlurEdge::Bottom] {
            let y = match edge {
                BlurEdge::Top => 0.0,
                BlurEdge::Bottom => size.1 - EDGE_HEIGHT,
            };
            let blur = gradual_blur(GradualBlurProps {
                bounds: Rect {
                    x: 0.0,
                    y,
                    width: size.0,
                    height: EDGE_HEIGHT,
                },
                edge,
                tint: backdrop_color(),
                strength: 1.0,
                radius: None,
            });
            paint_gradual_blur(ctx, &blur)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Wheel { delta, .. } => {
                let next = (self.scroll + delta).clamp(0.0, Self::limit(size));
                let changed = (next - self.scroll).abs() > f32::EPSILON;
                self.scroll = next;
                Response {
                    redraw: changed,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(BlurDemo {
        theme: dokka_theme::light(),
        scroll: 60.0,
    })
}
