//! Demo de la lista ordenable: se arrastra una fila o se pulsa su interruptor.

use dokka_reorder_list::{
    Lens, ReorderDrag, ReorderHit, ReorderRow, reorder_list, reorder_list_height, reorder_list_hit,
    reorder_list_target, switch_animate, switch_touch,
};
use dokka_scene::{Panel, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_icon, paint_lifted, paint_panel,
    paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PAD: f32 = 16.0;
const WIDTH: f32 = 420.0;

/// Fondo de la ventana de ajustes donde vive la pieza.
fn stage(
    ctx: &CanvasRenderingContext2d,
    theme: &Theme,
    bounds: Rect,
    size: (f32, f32),
) -> Result<(), JsValue> {
    paint_backdrop(ctx, size.0, size.1);
    paint_panel(
        ctx,
        &Panel {
            bounds: Rect {
                x: bounds.x - PAD,
                y: bounds.y - PAD,
                width: bounds.width + PAD * 2.0,
                height: bounds.height + PAD * 2.0,
            },
            corner_radius: 20.0,
            border_width: 1.0,
            tint: theme.settings.window,
            border: theme.settings.window_border,
        },
    )
}

struct ReorderDemo {
    theme: Theme,
    /// Cada fila con su interruptor.
    rows: Vec<(&'static str, Lens)>,
    /// Fila cuyo interruptor se está pulsando.
    switching: Option<usize>,
    last_frame: Option<f64>,
    drag: Option<ReorderDrag>,
    hovered: bool,
}

impl ReorderDemo {
    fn bounds(&self, size: (f32, f32)) -> Rect {
        let width = WIDTH.min(size.0 - PAD * 4.0);
        let height = reorder_list_height(self.rows.len());
        Rect {
            x: (size.0 - width) / 2.0,
            y: (size.1 - height) / 2.0,
            width,
            height,
        }
    }

    /// Suelta el interruptor pulsado: cambia de lado.
    fn release(&mut self) {
        if let Some(index) = self.switching.take()
            && let Some((_, lens)) = self.rows.get_mut(index)
        {
            lens.release();
        }
    }

    /// Deja la fila arrastrada en el puesto donde está el cursor.
    fn drop_row(&mut self, top: f32) {
        if let Some(drag) = self.drag.take()
            && drag.index < self.rows.len()
        {
            let target = reorder_list_target(top, self.rows.len(), drag.pointer_y);
            let row = self.rows.remove(drag.index);
            self.rows.insert(target, row);
        }
    }
}

impl Demo for ReorderDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let bounds = self.bounds(size);
        stage(ctx, &self.theme, bounds, size)?;
        let rows: Vec<ReorderRow<'_>> = self
            .rows
            .iter()
            .map(|(label, lens)| ReorderRow {
                label,
                on: lens.is_on(),
            })
            .collect();
        let mut parts = reorder_list(
            &self.theme,
            bounds.x,
            bounds.y,
            bounds.width,
            &rows,
            self.drag,
        );
        // Al arrastrar una fila los interruptores están quietos.
        let mut lenses = Vec::new();
        if self.drag.is_none() {
            for (index, (_, lens)) in self.rows.iter().enumerate() {
                let row = Rect {
                    y: bounds.y + reorder_list_height(index),
                    height: reorder_list_height(1),
                    ..bounds
                };
                let touch = switch_touch(row);
                if let Some(knob) = switch_animate(&self.theme, &mut parts.panels, touch, lens) {
                    lenses.push((knob, lens.lift()));
                }
            }
        }
        for panel in &parts.panels {
            paint_panel(ctx, panel)?;
        }
        for divider in &parts.dividers {
            paint_divider(ctx, divider);
        }
        for icon in &parts.icons {
            paint_icon(ctx, icon)?;
        }
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        for (knob, lift) in lenses {
            paint_lifted(ctx, &knob, lift)?;
        }
        Ok(())
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32);
        self.last_frame = Some(now_ms);
        let mut moving = false;
        for (_, lens) in &mut self.rows {
            moving |= lens.tick(seconds);
        }
        moving
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        let count = self.rows.len();
        let under = |x, y| reorder_list_hit(bounds.x, bounds.y, bounds.width, count, x, y);
        let mut redraw = false;
        match input {
            Input::Move { x, y } => {
                self.hovered = under(x, y).is_some();
                if let Some(drag) = &mut self.drag {
                    drag.pointer_y = y;
                    redraw = true;
                }
            }
            Input::Down { x, y } => match under(x, y) {
                Some(ReorderHit::Row(index)) => {
                    self.drag = Some(ReorderDrag {
                        index,
                        pointer_y: y,
                    });
                    redraw = true;
                }
                Some(ReorderHit::Switch(index)) => {
                    if let Some((_, lens)) = self.rows.get_mut(index) {
                        lens.press();
                        self.switching = Some(index);
                        redraw = true;
                    }
                }
                None => {}
            },
            Input::Up { .. } => {
                redraw = self.drag.is_some() || self.switching.is_some();
                self.release();
                self.drop_row(bounds.y);
            }
            Input::Leave => {
                self.hovered = false;
                redraw = self.drag.is_some() || self.switching.is_some();
                self.release();
                self.drop_row(bounds.y);
            }
            _ => {}
        }
        Response {
            redraw,
            pointer: self.hovered,
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ReorderDemo {
        theme: dokka_theme::light(),
        rows: vec![
            ("Batería", Lens::at(true)),
            ("Volumen", Lens::at(true)),
            ("Red", Lens::at(true)),
            ("Idioma", Lens::at(false)),
            ("Buscar", Lens::at(true)),
        ],
        drag: None,
        hovered: false,
        switching: None,
        last_frame: None,
    })
}
