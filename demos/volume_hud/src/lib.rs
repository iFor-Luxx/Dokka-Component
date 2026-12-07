//! Demo del indicador: las flechas del teclado suben y bajan el volumen, y la M
//! silencia.

mod glass;

use dokka_liquid::Glide;
use dokka_volume_hud::{HudStyle, VolumeHudProps, volume_hud, volume_hud_size, volume_hud_step};
use dokka_web_canvas::{Demo, Input, Response, centered, paint_wallpaper, run, site_is_dark};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const HEIGHT: f32 = 360.0;

struct HudDemo {
    style: HudStyle,
    volume: f32,
    muted: bool,
    /// Nivel que se ve, camino del real.
    level: Glide,
    last_frame: Option<f64>,
}

impl Demo for HudDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(HEIGHT)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let dark = site_is_dark();
        let theme = glass::theme(dark);
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let bounds = centered(volume_hud_size(self.style), size);
        let props = VolumeHudProps {
            style: self.style,
            level: self.level.value(),
            muted: self.muted && self.level.value() <= 0.01,
            device: "Altavoces",
        };
        glass::paint(ctx, volume_hud(&theme, bounds, &props))
    }

    fn input(&mut self, input: Input, _size: (f32, f32)) -> Response {
        let Input::Key { key } = input else {
            return Response::default();
        };
        match key.as_str() {
            "ArrowLeft" | "ArrowDown" => {
                (self.volume, self.muted) = (volume_hud_step(self.volume, false), false);
            }
            "ArrowRight" | "ArrowUp" => {
                (self.volume, self.muted) = (volume_hud_step(self.volume, true), false);
            }
            "m" | "M" => self.muted = !self.muted,
            _ => return Response::default(),
        }
        self.level
            .set_target(if self.muted { 0.0 } else { self.volume });
        Response {
            redraw: true,
            pointer: false,
        }
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.style = match id {
            "golden" => HudStyle::GoldenGate,
            "clasico" => HudStyle::Classic,
            _ => return false,
        };
        true
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        self.level.tick(seconds)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(HudDemo {
        style: HudStyle::default(),
        volume: 9.0 / 16.0,
        muted: false,
        level: Glide::at(9.0 / 16.0),
        last_frame: None,
    })
}
