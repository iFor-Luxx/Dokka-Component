//! Demo del indicador: las flechas del teclado suben y bajan el volumen, y la M
//! silencia. En el estilo iPhone, además, acerca el cursor al borde izquierdo y
//! arrastra la barra.

mod edge;
mod edge_paint;
mod glass;

use dokka_liquid::Glide;
use dokka_scene::Rect;
use dokka_volume_hud::{
    EdgeHudProps, HudStyle, VolumeHudProps, volume_hud, volume_hud_edge, volume_hud_size,
    volume_hud_step,
};
use dokka_web_canvas::{Demo, Input, Response, centered, paint_wallpaper, run, site_is_dark};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::edge::Edge;

const HEIGHT: f32 = 360.0;

struct HudDemo {
    style: HudStyle,
    /// Solo mientras se mira el estilo iPhone.
    edge: Option<Edge>,
    volume: f32,
    muted: bool,
    /// Nivel que se ve, camino del real.
    level: Glide,
    last_frame: Option<f64>,
}

fn screen(size: (f32, f32)) -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width: size.0,
        height: size.1,
    }
}

impl HudDemo {
    fn changed(&mut self) -> Response {
        self.level
            .set_target(if self.muted { 0.0 } else { self.volume });
        Response {
            redraw: true,
            pointer: false,
        }
    }

    fn key(&mut self, key: &str) -> Response {
        let up = match key {
            "ArrowUp" | "ArrowRight" => Some(true),
            "ArrowDown" | "ArrowLeft" => Some(false),
            "m" | "M" => None,
            _ => return Response::default(),
        };
        let before = self.volume;
        match up {
            Some(up) => (self.volume, self.muted) = (volume_hud_step(before, up), false),
            None => self.muted = !self.muted,
        }
        if let Some(edge) = &mut self.edge {
            // En el tope, el bulto da un respingo.
            if up.is_some() && before == self.volume {
                edge.open.nudge(0.12);
            }
            edge.show();
        }
        self.changed()
    }
}

impl Demo for HudDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(HEIGHT)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let dark = site_is_dark();
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        if let Some(edge) = &self.edge {
            let props = EdgeHudProps {
                level: self.volume,
                muted: self.muted,
                open: edge.open.value(),
            };
            return edge_paint::paint(ctx, &volume_hud_edge(screen(size), &props));
        }
        let bounds = centered(volume_hud_size(self.style), size);
        let props = VolumeHudProps {
            style: self.style,
            level: self.level.value(),
            muted: self.muted && self.level.value() <= 0.01,
            device: "Altavoces",
        };
        glass::paint(ctx, volume_hud(&glass::theme(dark), bounds, &props))
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        if let Input::Key { key } = &input {
            return self.key(key);
        }
        let Some(edge) = &mut self.edge else {
            return Response::default();
        };
        let (response, level) = edge.pointer(&input, screen(size));
        if let Some(level) = level {
            (self.volume, self.muted) = (level, false);
            self.changed();
        }
        response
    }

    fn set_variant(&mut self, id: &str) -> bool {
        let (style, edge) = match id {
            "golden" => (HudStyle::GoldenGate, None),
            "clasico" => (HudStyle::Classic, None),
            "iphone" => (self.style, Some(Edge::appear())),
            _ => return false,
        };
        (self.style, self.edge) = (style, edge);
        true
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let level = self.level.tick(seconds);
        let edge = self
            .edge
            .as_mut()
            .is_some_and(|edge| edge.tick(now_ms, seconds));
        level || edge
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(HudDemo {
        style: HudStyle::default(),
        edge: None,
        volume: 9.0 / 16.0,
        muted: false,
        level: Glide::at(9.0 / 16.0),
        last_frame: None,
    })
}
