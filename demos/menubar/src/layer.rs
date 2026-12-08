//! Lienzos aparte. El fondo difuminado y la foto de cada panel que se anima se
//! pintan una vez: en cada fotograma solo se colocan.

use dokka_scene::Rect;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

pub(crate) struct Layer {
    canvas: HtmlCanvasElement,
    pub(crate) ctx: CanvasRenderingContext2d,
    size: (f32, f32),
}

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

    /// Lo deja del tamaño pedido. Lo que se pinte debe cubrirlo.
    pub(crate) fn resize(&mut self, size: (f32, f32)) -> Result<(), JsValue> {
        if self.fits(size) {
            return Ok(());
        }
        let ratio = ratio();
        self.size = size;
        self.canvas
            .set_width((f64::from(size.0) * ratio).ceil() as u32);
        self.canvas
            .set_height((f64::from(size.1) * ratio).ceil() as u32);
        self.ctx.set_transform(ratio, 0.0, 0.0, ratio, 0.0, 0.0)
    }

    /// Lo deja transparente.
    pub(crate) fn wipe(&self) {
        self.ctx
            .clear_rect(0.0, 0.0, self.size.0.into(), self.size.1.into());
    }

    pub(crate) fn blit(&self, target: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        target.draw_image_with_html_canvas_element_and_dw_and_dh(
            &self.canvas,
            0.0,
            0.0,
            self.size.0.into(),
            self.size.1.into(),
        )
    }

    /// Coloca el trozo `from` ocupando `to`.
    pub(crate) fn blit_part(
        &self,
        target: &CanvasRenderingContext2d,
        from: Rect,
        to: Rect,
    ) -> Result<(), JsValue> {
        let ratio = ratio();
        target.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
            &self.canvas,
            f64::from(from.x) * ratio,
            f64::from(from.y) * ratio,
            f64::from(from.width) * ratio,
            f64::from(from.height) * ratio,
            to.x.into(),
            to.y.into(),
            to.width.into(),
            to.height.into(),
        )
    }
}
