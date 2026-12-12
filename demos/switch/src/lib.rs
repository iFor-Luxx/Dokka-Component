//! Demo del interruptor: el componente real, pintado en un `<canvas>`.
//!
//! Dentro de la tarjeta de ajustes de siempre. Haz clic, mantén pulsado o
//! arrastra el tirador; con el teclado, Espacio.

mod layout;

use dokka_settings_group::{group_labels, group_panel};
use dokka_switch::{Lens, switch_knob_bounds, switch_liquid};
use dokka_web_canvas::SiteTheme;

use dokka_scene::{Color, Shadow};
use dokka_web_canvas::{
    Demo, Input, Response, glass_card, paint_drop, paint_glass, paint_panel, paint_shadow,
    paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct SwitchDemo {
    theme: SiteTheme,
    lens: Lens,
    last_frame: Option<f64>,
}

impl SwitchDemo {
    fn over_switch(&self, size: (f32, f32), x: f32, y: f32) -> bool {
        let (ox, oy) = layout::origin(size.0, size.1);
        let t = layout::touch();
        let (x, y) = (x - ox, y - oy);
        x >= t.x && x < t.x + t.width && y >= t.y && y < t.y + t.height
    }

    /// A qué punto del recorrido corresponde el cursor.
    fn position_at(&self, size: (f32, f32), x: f32) -> f32 {
        let touch = layout::touch();
        let off = switch_knob_bounds(touch, false);
        let travel = switch_knob_bounds(touch, true).x - off.x;
        (x - layout::origin(size.0, size.1).0 - off.x - off.width / 2.0) / travel
    }
}

impl Demo for SwitchDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.theme.sync();
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let (x, y) = layout::origin(size.0, size.1);
        ctx.translate(f64::from(x), f64::from(y))?;

        let group = layout::group();
        paint_glass(
            ctx,
            &glass_card(&self.theme, group_panel(&self.theme, &group)),
        )?;
        for text in group_labels(&self.theme, &group, &[false]) {
            paint_text(ctx, &text)?;
        }
        let [track, knob] = switch_liquid(&self.theme, layout::touch(), &self.lens);
        paint_panel(ctx, &track)?;
        let lift = self.lens.lift();
        if lift > 0.0 {
            let shadow = Shadow {
                color: Color::rgba(0, 0, 0, (60.0 * lift) as u8),
                blur: 10.0,
                offset: (0.0, 4.0),
            };
            paint_shadow(ctx, &knob, &shadow)?;
            paint_drop(ctx, &knob)
        } else {
            paint_panel(ctx, &knob)
        }
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let mut redraw = true;
        let mut pointer = self.lens.is_pressed();
        match input {
            Input::Down { x, y } if self.over_switch(size, x, y) => {
                self.lens.press();
                pointer = true;
            }
            Input::Move { x, y } => {
                self.lens.drag(self.position_at(size, x));
                redraw = self.lens.is_pressed();
                pointer |= self.over_switch(size, x, y);
            }
            Input::Up { .. } | Input::Leave => {
                redraw = self.lens.is_pressed();
                self.lens.release();
            }
            Input::Key { key } if key == " " => self.lens.set(!self.lens.is_on()),
            _ => redraw = false,
        }
        Response { redraw, pointer }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32);
        self.last_frame = Some(now_ms);
        self.lens.tick(seconds)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(SwitchDemo {
        theme: SiteTheme::new(),
        lens: Lens::at(false),
        last_frame: None,
    })
}
