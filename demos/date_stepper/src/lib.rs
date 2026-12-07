//! Demo de la fecha y hora: toca un número y usa las flechas (mantenlas para
//! repetir) o el teclado.

use dokka_date_stepper::{
    DateEditor, DateHit, DateStepperProps, Liquid, date_stepper, date_stepper_control,
    date_stepper_hit,
};
use dokka_scene::{Color, Panel, Rect, Shadow, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_icon, paint_panel, paint_shadow,
    paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const WIDTH: f32 = 380.0;
const HEIGHT: f32 = 60.0;
const RADIUS: f32 = 20.0;
const MARGIN: f32 = 12.0;

struct StepperDemo {
    theme: Theme,
    values: [u16; 5],
    editor: DateEditor,
    liquid: Liquid,
    last_frame: Option<f64>,
    pointer: bool,
}

impl StepperDemo {
    fn bounds(size: (f32, f32)) -> Rect {
        let width = WIDTH.min(size.0 - MARGIN * 2.0);
        Rect {
            x: (size.0 - width) / 2.0,
            y: (size.1 - HEIGHT) / 2.0,
            width,
            height: HEIGHT,
        }
    }
}

impl Demo for StepperDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let row = Self::bounds(size);
        paint_panel(
            ctx,
            &Panel {
                bounds: row,
                corner_radius: RADIUS,
                border_width: 1.0,
                tint: self.theme.settings.window,
                border: self.theme.settings.window_border,
            },
        )?;
        let props = DateStepperProps {
            values: self.values,
            selected: Some(self.editor.field),
            held: self.editor.held(),
            liquid: self.liquid,
        };
        let parts = date_stepper(&self.theme, row, &props);
        let [field, selection, capsule, pressed] = &parts.panels;
        paint_panel(ctx, field)?;
        paint_panel(ctx, selection)?;
        let glow = self.liquid.glow();
        let shadow = Shadow {
            color: Color::rgba(0, 0, 0, 35 + (35.0 * glow) as u8),
            blur: 6.0 + 10.0 * glow,
            offset: (0.0, 2.0 + 3.0 * glow),
        };
        paint_shadow(ctx, capsule, &shadow)?;
        paint_panel(ctx, capsule)?;
        if pressed.bounds.width > 0.0 {
            paint_panel(ctx, pressed)?;
        }
        paint_divider(ctx, &parts.divider);
        for icon in &parts.icons {
            paint_icon(ctx, icon)?;
        }
        paint_text(
            ctx,
            &Text {
                x: row.x + measures::CONTENT_PADDING,
                center_y: row.y + row.height / 2.0,
                content: "Fecha y hora".to_owned(),
                size: measures::CONTENT_LABEL_SIZE,
                is_bold: false,
                color: self.theme.settings.row_text,
                align: TextAlign::Left,
            },
        )?;
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let row = Self::bounds(size);
        let rest = date_stepper_control(row);
        let before = (self.values, self.editor, self.liquid);
        match input {
            Input::Move { x, y } => {
                let hit = date_stepper_hit(row, x, y);
                self.pointer = hit.is_some();
                self.liquid.hover(matches!(hit, Some(DateHit::Step(_))));
                self.liquid.drag(x, y);
            }
            Input::Down { x, y } => match date_stepper_hit(row, x, y) {
                Some(DateHit::Field(field)) => self.editor.select(field),
                Some(DateHit::Step(step)) => {
                    self.liquid.press(x, y);
                    self.editor.press(&mut self.values, step);
                }
                None => {}
            },
            Input::Up { x, y } => {
                self.editor.release();
                self.liquid.release(rest, x, y);
            }
            Input::Leave => {
                self.pointer = false;
                self.editor.release();
                self.liquid.cancel();
                self.liquid.hover(false);
            }
            Input::Key { key } => {
                self.editor.key(&mut self.values, &key);
            }
            _ => {}
        }
        Response {
            redraw: before != (self.values, self.editor, self.liquid),
            pointer: self.pointer,
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let changed = self.editor.tick(seconds, &mut self.values);
        // Mientras se mantiene la flecha hay que seguir contando el tiempo.
        self.liquid.tick(seconds) || changed || self.editor.held().is_some()
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(StepperDemo {
        theme: dokka_theme::light(),
        values: [7, 12, 26, 9, 30],
        editor: DateEditor::default(),
        liquid: Liquid::default(),
        last_frame: None,
        pointer: false,
    })
}
