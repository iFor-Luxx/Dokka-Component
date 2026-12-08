//! Lienzos aparte. Lo caro (el difuminado de cada ventana y el fondo) se pinta
//! una sola vez y en cada fotograma solo se coloca. La tarjeta que crece se
//! compone también aparte, para que su transparencia se aplique una sola vez.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

pub(crate) struct Layer {
    canvas: HtmlCanvasElement,
    pub(crate) ctx: CanvasRenderingContext2d,
    /// Tamaño en medidas de la demo.
    size: (f32, f32),
}

/// Puntos de pantalla por medida de la demo.
fn ratio() -> f64 {
    web_sys::window().map_or(1.0, |window| window.device_pixel_ratio())
}

impl Layer {
    pub(crate) fn new() -> Result<Self, JsValue> {
        let document = web_sys::window()
            .and_then(|window| window.document())
            .ok_or("sin documento")?;
        let canvas: HtmlCanvasElement = document.create_element("canvas")?.dyn_into()?;
        let ctx = canvas
            .get_context("2d")?
            .ok_or("sin contexto")?
            .dyn_into()?;
        Ok(Self {
            canvas,
            ctx,
            size: (0.0, 0.0),
        })
    }

    /// `true` si ya tiene ese tamaño y conserva lo pintado.
    pub(crate) fn fits(&self, size: (f32, f32)) -> bool {
        self.size == size && self.canvas.width() == (f64::from(size.0) * ratio()).ceil() as u32
    }

    /// Lo deja vacío y del tamaño pedido. Solo se rehace si cambia el tamaño.
    pub(crate) fn clear(&mut self, size: (f32, f32)) -> Result<(), JsValue> {
        let ratio = ratio();
        if !self.fits(size) {
            self.size = size;
            self.canvas
                .set_width((f64::from(size.0) * ratio).ceil() as u32);
            self.canvas
                .set_height((f64::from(size.1) * ratio).ceil() as u32);
        }
        self.ctx.set_transform(ratio, 0.0, 0.0, ratio, 0.0, 0.0)?;
        self.ctx.clear_rect(0.0, 0.0, size.0.into(), size.1.into());
        Ok(())
    }

    /// Lo coloca en `target` con su esquina en (`x`, `y`).
    pub(crate) fn blit(
        &self,
        target: &CanvasRenderingContext2d,
        x: f32,
        y: f32,
    ) -> Result<(), JsValue> {
        target.draw_image_with_html_canvas_element_and_dw_and_dh(
            &self.canvas,
            x.into(),
            y.into(),
            self.size.0.into(),
            self.size.1.into(),
        )
    }
}
