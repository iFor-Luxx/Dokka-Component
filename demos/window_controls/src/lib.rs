//! Demo de los semáforos de la ventana: al pasar el cursor aparecen sus símbolos
//! y al pulsar la ventana cambia el foco (los tres pasan a gris).

use dokka_scene::{Panel, Rect};
use dokka_theme::settings as measures;
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{Demo, Input, Response, contains, paint_icon, paint_panel, run};
use dokka_window_controls::{TrafficButtons, traffic_at, traffic_icons};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 240.0;

struct TrafficDemo {
    theme: SiteTheme,
    buttons: TrafficButtons,
    focused: bool,
    hovered: bool,
}

fn window(size: (f32, f32)) -> Rect {
    Rect {
        x: (size.0 - WIDTH) / 2.0,
        y: (size.1 - HEIGHT) / 2.0,
        width: WIDTH,
        height: HEIGHT,
    }
}

impl Demo for TrafficDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.theme.sync();
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let bounds = window(size);
        paint_panel(
            ctx,
            &Panel {
                bounds,
                corner_radius: measures::CORNER_RADIUS,
                border_width: measures::BORDER_WIDTH,
                tint: self.theme.settings.window,
                border: self.theme.settings.window_border,
            },
        )?;
        ctx.translate(f64::from(bounds.x), f64::from(bounds.y))?;
        for icon in traffic_icons(&self.theme, &self.buttons, self.focused, self.hovered) {
            paint_icon(ctx, &icon)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = window(size);
        let (x, y) = match input {
            Input::Move { x, y } | Input::Down { x, y } => (x - bounds.x, y - bounds.y),
            Input::Leave => {
                let changed = std::mem::take(&mut self.hovered);
                return Response {
                    redraw: changed,
                    pointer: false,
                };
            }
            _ => return Response::default(),
        };
        let over = traffic_at(x, y).is_some();
        let mut redraw = over != self.hovered;
        self.hovered = over;
        if matches!(input, Input::Down { .. })
            && !over
            && contains(&bounds, x + bounds.x, y + bounds.y)
        {
            self.focused = !self.focused;
            redraw = true;
        }
        Response {
            redraw,
            pointer: over,
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = SiteTheme::new();
    run(TrafficDemo {
        buttons: TrafficButtons::new(&theme),
        theme,
        focused: true,
        hovered: false,
    })
}
