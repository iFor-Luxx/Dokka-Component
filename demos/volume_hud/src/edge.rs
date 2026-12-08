//! El estilo iPhone: brota al acercarse al borde y se esconde al dejarlo.

use dokka_liquid::Bounce;
use dokka_scene::Rect;
use dokka_volume_hud::{volume_hud_edge_hit, volume_hud_edge_level};
use dokka_web_canvas::{Input, Response};

/// Cuánto hay que acercarse al borde para que salga.
const NEAR: f32 = 90.0;
/// Lo que aguanta fuera cuando ya no se usa.
const STAY_MS: f64 = 1800.0;

pub(crate) struct Edge {
    pub(crate) open: Bounce,
    /// El cursor está junto al borde.
    near: bool,
    dragging: bool,
    /// Se acaba de usar: la cuenta empieza en el siguiente fotograma.
    touched: bool,
    leaving: Option<f64>,
}

impl Edge {
    /// Brota y se queda hasta que se use.
    pub(crate) fn appear() -> Self {
        let mut open = Bounce::at(0.0);
        open.set_target(1.0);
        Self {
            open,
            near: false,
            dragging: false,
            touched: false,
            leaving: None,
        }
    }

    pub(crate) fn show(&mut self) {
        self.open.set_target(1.0);
        self.touched = true;
    }

    /// El ratón. Devuelve también el volumen si se está eligiendo con la barra.
    pub(crate) fn pointer(&mut self, input: &Input, screen: Rect) -> (Response, Option<f32>) {
        let redraw = Response {
            redraw: true,
            pointer: true,
        };
        match *input {
            Input::Down { x, y } => {
                let level = volume_hud_edge_hit(screen, x, y);
                self.dragging = level.is_some();
                self.show();
                (redraw, level)
            }
            Input::Move { x: _, y } if self.dragging => {
                self.show();
                (redraw, Some(volume_hud_edge_level(screen, y)))
            }
            Input::Move { x, y } => {
                let near = x <= NEAR;
                let changed = near != self.near;
                self.near = near;
                if changed {
                    self.show();
                }
                let response = Response {
                    redraw: changed,
                    pointer: volume_hud_edge_hit(screen, x, y).is_some(),
                };
                (response, None)
            }
            Input::Up { .. } => {
                (self.dragging, self.touched) = (false, true);
                (redraw, None)
            }
            Input::Leave => {
                (self.near, self.dragging, self.touched) = (false, false, true);
                (redraw, None)
            }
            _ => (Response::default(), None),
        }
    }

    /// Avanza; `true` mientras se mueva o espere para esconderse.
    pub(crate) fn tick(&mut self, now_ms: f64, seconds: f32) -> bool {
        if std::mem::take(&mut self.touched) {
            self.leaving = Some(now_ms + STAY_MS);
        }
        if self.leaving.is_some_and(|at| now_ms >= at) && !self.near && !self.dragging {
            self.leaving = None;
            self.open.set_target(0.0);
        }
        let moving = self.open.tick(seconds);
        moving || self.leaving.is_some()
    }
}
