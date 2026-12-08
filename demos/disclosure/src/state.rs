//! Cuál de las tres se ve y a quién le llega cada entrada.

use dokka_web_canvas::{Input, Response, paint_wallpaper, site_is_dark};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::theme;
use crate::export::Export;
use crate::faq::Faq;
use crate::save::Save;

pub(crate) enum Case {
    Triangle(Export),
    Button(Box<Save>),
    Groups(Faq),
}

pub(crate) struct DisclosureDemo {
    case: Case,
    last_frame: Option<f64>,
}

impl Default for DisclosureDemo {
    fn default() -> Self {
        Self {
            case: Case::Triangle(Export::default()),
            last_frame: None,
        }
    }
}

impl DisclosureDemo {
    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        self.case = match id {
            "triangulo" => Case::Triangle(Export::default()),
            "boton" => Case::Button(Box::default()),
            "grupos" => Case::Groups(Faq::default()),
            _ => return false,
        };
        true
    }

    pub(crate) fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let dark = site_is_dark();
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let theme = theme(dark);
        match &mut self.case {
            Case::Triangle(case) => case.paint(ctx, &theme, size),
            Case::Button(case) => case.paint(ctx, &theme, size),
            Case::Groups(case) => case.paint(ctx, &theme, size),
        }
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        match &mut self.case {
            Case::Triangle(case) => case.handle(input, size),
            Case::Button(case) => case.handle(input, size),
            Case::Groups(case) => case.handle(input, size),
        }
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        let moving = match &mut self.case {
            Case::Triangle(case) => case.tick(seconds),
            Case::Button(case) => case.tick(seconds),
            Case::Groups(case) => case.tick(seconds),
        };
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}
