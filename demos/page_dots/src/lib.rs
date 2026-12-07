//! Demo de los puntos de página del Launchpad: pulsa un punto para cambiar de página.
//!
//! Los puntos escalan con el ancho de la pantalla del Launchpad, así que se
//! calculan sobre una pantalla de 2560×1440 y se centran en la demo.

use dokka_page_dots::{PageDotsProps, dot_at, dot_halo, page_dots};
use dokka_scene::{Color, Panel, Rect, Size};
use dokka_theme::{Theme, launchpad};
use dokka_web_canvas::{Demo, Input, Response, paint_dot, paint_panel, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAGES: usize = 5;
/// Escenario azul marino: los puntos son blancos, para fondo oscuro.
const STAGE: Color = Color::rgba(0x04, 0x0e, 0x1c, 255);
const STAGE_WIDTH: f32 = 240.0;
const STAGE_HEIGHT: f32 = 96.0;
const STAGE_RADIUS: f32 = 20.0;
const SCREEN: Size = Size {
    width: 2560.0,
    height: 1440.0,
};

struct DotsDemo {
    theme: Theme,
    current: usize,
}

impl DotsDemo {
    fn props(&self) -> PageDotsProps {
        PageDotsProps {
            screen: SCREEN,
            total: PAGES,
            current: self.current,
        }
    }

    /// Desplazamiento que lleva los puntos al centro de la demo.
    fn offset(size: (f32, f32)) -> (f32, f32) {
        (
            size.0 / 2.0 - SCREEN.width / 2.0,
            size.1 / 2.0 - launchpad::dots_center_y(SCREEN.height),
        )
    }
}

impl Demo for DotsDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        paint_panel(
            ctx,
            &Panel {
                bounds: Rect {
                    x: (size.0 - STAGE_WIDTH) / 2.0,
                    y: (size.1 - STAGE_HEIGHT) / 2.0,
                    width: STAGE_WIDTH,
                    height: STAGE_HEIGHT,
                },
                corner_radius: STAGE_RADIUS,
                border_width: 0.0,
                tint: STAGE,
                border: STAGE,
            },
        )?;
        let (dx, dy) = Self::offset(size);
        ctx.translate(f64::from(dx), f64::from(dy))?;
        let props = self.props();
        paint_panel(ctx, &dot_halo(&self.theme, &props))?;
        for dot in page_dots(&self.theme, &props) {
            paint_dot(ctx, &dot)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let (dx, dy) = Self::offset(size);
        let props = self.props();
        match input {
            Input::Down { x, y } => {
                if let Some(index) = dot_at(&props, x - dx, y - dy) {
                    self.current = index;
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                Response::default()
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: dot_at(&props, x - dx, y - dy).is_some(),
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(DotsDemo {
        theme: dokka_theme::light(),
        current: 0,
    })
}
