//! La forma "Campo": la fecha de corrido y un par de flechas, como en macOS.

use dokka_date_picker::{
    Date, DateEditor, DateHit, DateStepperProps, Liquid, date_picker_card, date_picker_row,
    date_stepper, date_stepper_control, date_stepper_hit,
};
use dokka_scene::{Color, Rect, Shadow};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Input, paint_divider, paint_icon, paint_liquid_glass, paint_panel, paint_shadow, paint_text,
    paint_text_optical, site_is_dark,
};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

pub(crate) struct Field {
    /// Día, mes, año de dos cifras, hora y minuto.
    values: [u16; 5],
    editor: DateEditor,
    liquid: Liquid,
}

impl Field {
    pub(crate) fn new(today: Date) -> Self {
        Self {
            values: [today.2, today.1, today.0 % 100, 9, 30],
            editor: DateEditor::default(),
            liquid: Liquid::default(),
        }
    }

    /// Devuelve si hay que repintar y si el cursor va como mano.
    pub(crate) fn input(&mut self, input: Input, row: Rect) -> (bool, bool) {
        let before = (self.values, self.editor, self.liquid);
        let mut pointer = false;
        match input {
            Input::Move { x, y } => {
                let hit = date_stepper_hit(row, x, y);
                pointer = hit.is_some();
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
                self.liquid.release(date_stepper_control(row), x, y);
            }
            Input::Leave => {
                self.editor.release();
                self.liquid.cancel();
                self.liquid.hover(false);
            }
            Input::Key { key } => {
                self.editor.key(&mut self.values, &key);
            }
            Input::Wheel { .. } => {}
        }
        (before != (self.values, self.editor, self.liquid), pointer)
    }

    pub(crate) fn tick(&mut self, seconds: f32) -> bool {
        let changed = self.editor.tick(seconds, &mut self.values);
        // Mientras se mantiene la flecha hay que seguir contando el tiempo.
        self.liquid.tick(seconds) || changed || self.editor.held().is_some()
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        row: Rect,
    ) -> Result<(), JsValue> {
        paint_liquid_glass(ctx, &date_picker_card(theme, row), site_is_dark())?;
        for text in &date_picker_row(theme, row, "Fecha y hora", None, false).texts {
            paint_text_optical(ctx, text)?;
        }
        let props = DateStepperProps {
            values: self.values,
            selected: Some(self.editor.field),
            held: self.editor.held(),
            liquid: self.liquid,
        };
        let parts = date_stepper(theme, row, &props);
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
        for text in &parts.texts {
            paint_text(ctx, text)?;
        }
        Ok(())
    }
}
