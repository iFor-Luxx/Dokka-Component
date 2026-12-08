//! Pintado de las formas.

use dokka_date_picker::DATE_PICKER_WIDTH;
use dokka_date_picker::{
    Parts, WHEEL_HEIGHT, WheelColumn, calendar, calendar_panel, date_label, date_picker_card,
    date_picker_pill, date_picker_row, switch_liquid, switch_touch, time_label, wheel_columns,
};
use dokka_scene::{Color, Divider, Panel, Rect, Shadow};
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_divider, paint_drop, paint_icon, paint_panel,
    paint_shadow, paint_text_optical, paint_text_squashed,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

use crate::state::{PickerDemo, TIME_WIDTHS};

const POPOVER_RADIUS: f32 = 16.0;

fn paint(ctx: &CanvasRenderingContext2d, parts: &Parts) -> Result<(), JsValue> {
    if let Some(wheel) = &parts.wheel {
        paint_panel(ctx, &wheel.band)?;
        for (text, squash) in wheel.texts.iter().zip(&wheel.squash) {
            paint_text_squashed(ctx, text, *squash)?;
        }
    }
    for panel in &parts.panels {
        paint_panel(ctx, panel)?;
    }
    for text in &parts.texts {
        paint_text_optical(ctx, text)?;
    }
    for icon in &parts.icons {
        paint_icon(ctx, icon)?;
    }
    Ok(())
}

/// Pinta recortado a la tarjeta: lo que aún no cabe queda oculto.
fn paint_within(ctx: &CanvasRenderingContext2d, parts: &Parts, card: Rect) -> Result<(), JsValue> {
    ctx.save();
    ctx.begin_path();
    ctx.rect(
        f64::from(card.x),
        f64::from(card.y),
        f64::from(card.width),
        f64::from(card.height),
    );
    ctx.clip();
    let painted = paint(ctx, parts);
    ctx.restore();
    painted
}

fn card_shadow(ctx: &CanvasRenderingContext2d, panel: &Panel) -> Result<(), JsValue> {
    let shadow = Shadow {
        color: Color::rgba(0, 0, 0, 48),
        blur: 44.0,
        offset: (0.0, 10.0),
    };
    paint_shadow(ctx, panel, &shadow)
}

impl PickerDemo {
    fn compact(&self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let row = self.row(size);
        paint_panel(ctx, &date_picker_card(&self.theme, row))?;
        let value = date_label(self.selected);
        let open = self.popover.is_open();
        let parts = date_picker_row(&self.theme, row, "Fecha", Some(&value), open);
        paint(ctx, &parts)?;
        if !self.popover.is_visible() {
            return Ok(());
        }
        let end = self.popover_bounds(size);
        let (bounds, radius) =
            self.popover
                .frame(date_picker_pill(row, &value), end, POPOVER_RADIUS);
        let glass = Panel {
            bounds,
            corner_radius: radius,
            border_width: 1.0,
            tint: Color::rgba(249, 249, 250, 250),
            border: Color::rgba(0, 0, 0, 22),
        };
        card_shadow(ctx, &glass)?;
        paint_panel(ctx, &glass)?;
        let content = self.popover.content();
        if content > 0.0 {
            let props = self.calendar_props(content);
            let parts = calendar(&self.theme, &self.icons, end.x, end.y, &props);
            paint(ctx, &parts)?;
        }
        Ok(())
    }

    fn inline_style(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let row = self.row(size);
        let height = row.height + self.inline.value();
        let card = date_picker_card(&self.theme, Rect { height, ..row });
        card_shadow(ctx, &card)?;
        paint_panel(ctx, &card)?;
        paint(
            ctx,
            &date_picker_row(&self.theme, row, "Fecha", None, false),
        )?;
        let [track, knob] = switch_liquid(&self.theme, switch_touch(row), &self.switch);
        paint_panel(ctx, &track)?;
        if self.switch.lift() > 0.0 {
            paint_drop(ctx, &knob)?;
        } else {
            paint_panel(ctx, &knob)?;
        }
        if self.inline.value() > 1.0 {
            let color = self.theme.settings.divider;
            let line = Rect {
                x: row.x + 18.0,
                y: row.y + row.height,
                width: row.width - 36.0,
                height: 1.0,
            };
            paint_divider(
                ctx,
                &Divider {
                    bounds: line,
                    color,
                },
            );
            let props = self.calendar_props(1.0);
            let top = row.y + row.height;
            let parts = calendar(&self.theme, &self.icons, row.x, top, &props);
            paint_within(ctx, &parts, card.bounds)?;
        }
        Ok(())
    }

    /// El calendario suelto, como el que se abre desde el reloj.
    fn clock(&self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let (x, y) = Self::clock_origin(size);
        let props = self.calendar_props(1.0);
        let panel = calendar_panel(&self.theme, &self.icons, x, y, &props);
        card_shadow(ctx, &panel.card)?;
        paint_panel(ctx, &panel.card)?;
        paint(ctx, &panel.parts)
    }

    fn wheel_style(&self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let row = self.row(size);
        let height = row.height + self.drawer.value();
        let card = date_picker_card(&self.theme, Rect { height, ..row });
        card_shadow(ctx, &card)?;
        paint_panel(ctx, &card)?;
        let (hour, minute) = self.time();
        let value = time_label(hour, minute);
        let open = self.wheels_open;
        let parts = date_picker_row(&self.theme, row, "Hora", Some(&value), open);
        paint(ctx, &parts)?;
        if self.drawer.value() <= 1.0 {
            return Ok(());
        }
        let line = Rect {
            x: row.x + 18.0,
            y: row.y + row.height,
            width: row.width - 18.0,
            height: 1.0,
        };
        let color = self.theme.settings.divider;
        paint_divider(
            ctx,
            &Divider {
                bounds: line,
                color,
            },
        );
        let hours: Vec<String> = (1..=12).map(|hour: u16| hour.to_string()).collect();
        let minutes: Vec<String> = (0..60).map(|minute: u16| format!("{minute:02}")).collect();
        let halves = ["AM".to_owned(), "PM".to_owned()];
        let items: [&[String]; 3] = [&hours, &minutes, &halves];
        let columns: Vec<WheelColumn<'_>> = items
            .into_iter()
            .zip(&self.time_wheels)
            .zip(TIME_WIDTHS)
            .map(|((items, wheel), width)| WheelColumn {
                items,
                wheel,
                width,
            })
            .collect();
        let center = row.y + row.height + WHEEL_HEIGHT / 2.0;
        let wheels = wheel_columns(&self.theme, row.x + row.width / 2.0, center, &columns);
        let parts = Parts {
            wheel: Some(wheels),
            ..Parts::default()
        };
        paint_within(ctx, &parts, card.bounds)
    }
}

impl Demo for PickerDemo {
    fn panel(&self, size: (f32, f32)) -> Option<dokka_scene::Rect> {
        let (x, y) = Self::clock_origin(size);
        Some(dokka_scene::Rect {
            x,
            y,
            width: DATE_PICKER_WIDTH,
            height: self.calendar_height(),
        })
    }

    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(490.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        match self.style {
            0 => self.compact(ctx, size),
            1 => self.inline_style(ctx, size),
            2 => self.clock(ctx, size),
            4 => self.field.paint(ctx, &self.theme, self.row(size)),
            _ => self.wheel_style(ctx, size),
        }
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        self.handle(input, size)
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.choose(id)
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.advance(now_ms)
    }
}
