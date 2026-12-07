//! Demo de la lista ordenable: se arrastra una fila o se pulsa su interruptor.

use dokka_reorder_list::{
    ReorderDrag, ReorderHit, ReorderRow, reorder_list, reorder_list_height, reorder_list_hit,
    reorder_list_target,
};
use dokka_scene::{Panel, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_icon, paint_panel, paint_text, run,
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
    rows: Vec<(&'static str, bool)>,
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
            .map(|(label, on)| ReorderRow { label, on: *on })
            .collect();
        let parts = reorder_list(
            &self.theme,
            bounds.x,
            bounds.y,
            bounds.width,
            &rows,
            self.drag,
        );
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
        Ok(())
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
                    if let Some((_, on)) = self.rows.get_mut(index) {
                        *on = !*on;
                        redraw = true;
                    }
                }
                None => {}
            },
            Input::Up { .. } => {
                redraw = self.drag.is_some();
                self.drop_row(bounds.y);
            }
            Input::Leave => {
                self.hovered = false;
                redraw = self.drag.is_some();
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
            ("Batería", true),
            ("Volumen", true),
            ("Red", true),
            ("Idioma", false),
            ("Buscar", true),
        ],
        drag: None,
        hovered: false,
    })
}
