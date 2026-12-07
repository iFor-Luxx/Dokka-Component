//! Demo del pie de ventana: sus botones responden al cursor.

use dokka_scene::Rect;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_panel, paint_text, run};
use dokka_window_footer::{
    FooterControl, FooterProps, window_footer, window_footer_height, window_footer_hit,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const WIDTH: f32 = 560.0;

struct FooterDemo {
    theme: Theme,
    hovered: Option<FooterControl>,
    pressed: Option<FooterControl>,
}

impl FooterDemo {
    fn scale(size: (f32, f32)) -> f32 {
        (size.0 / WIDTH).min(1.0)
    }

    /// El pie, centrado; la «ventana» es justo su franja.
    fn window(size: (f32, f32)) -> Rect {
        let k = Self::scale(size);
        Rect {
            x: (size.0 / k - WIDTH) / 2.0,
            y: (size.1 / k - window_footer_height()) / 2.0,
            width: WIDTH,
            height: window_footer_height(),
        }
    }

    fn props(&self) -> FooterProps<'static> {
        FooterProps {
            hint: "Se abrirá de nuevo al terminar",
            primary: Some("Actualizar ahora"),
            secondary: Some("Más tarde"),
            hovered: self.hovered,
            pressed: self.pressed,
            ..FooterProps::default()
        }
    }

    fn under(&self, size: (f32, f32), x: f32, y: f32) -> Option<FooterControl> {
        let k = Self::scale(size);
        window_footer_hit(Self::window(size), &self.props(), x / k, y / k)
    }
}

impl Demo for FooterDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(160.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let k = f64::from(Self::scale(size));
        ctx.save();
        ctx.scale(k, k)?;
        let (panels, texts) = window_footer(&self.theme, Self::window(size), &self.props());
        for panel in &panels {
            paint_panel(ctx, panel)?;
        }
        for text in &texts {
            paint_text(ctx, text)?;
        }
        ctx.restore();
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = (self.hovered, self.pressed);
        match input {
            Input::Move { x, y } => self.hovered = self.under(size, x, y),
            Input::Down { x, y } => self.pressed = self.under(size, x, y),
            Input::Up { .. } => self.pressed = None,
            Input::Leave => (self.hovered, self.pressed) = (None, None),
            _ => {}
        }
        Response {
            redraw: before != (self.hovered, self.pressed),
            pointer: self.hovered.is_some(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(FooterDemo {
        theme: dokka_theme::light(),
        hovered: None,
        pressed: None,
    })
}
