//! El escritorio con todos los widgets a la vez.

use dokka_scene::Rect;
use dokka_web_canvas::paint_wallpaper;
use dokka_widgets::{Reminder, WidgetLook, WidgetSize, widget_size};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::stage::paint_card;
use crate::{
    sample_battery, sample_calendar, sample_clock, sample_music, sample_reminders, sample_weather,
};

const GAP: f32 = 16.0;

/// El hueco de la columna y fila de una rejilla de widgets pequeños.
fn slot(canvas: (f32, f32), column: f32, row: f32, size: WidgetSize) -> Rect {
    let step = widget_size(WidgetSize::Small).width + GAP;
    let total = step * 3.0 - GAP;
    let measures = widget_size(size);
    Rect {
        x: (canvas.0 - total) / 2.0 + column * step,
        y: (canvas.1 - total) / 2.0 + row * step,
        width: measures.width,
        height: measures.height,
    }
}

pub(crate) fn paint(
    ctx: &CanvasRenderingContext2d,
    look: &WidgetLook,
    size: (f32, f32),
) -> Result<(), JsValue> {
    use WidgetSize::{Medium, Small};
    paint_wallpaper(ctx, size.0, size.1, look.dark)?;
    let list = sample_reminders::TASKS.map(|title| Reminder { title, done: false });

    let at = slot(size, 0.0, 0.0, Small);
    paint_card(ctx, look, at, &sample_clock::clock(look, at, Small))?;
    let at = slot(size, 1.0, 0.0, Small);
    let battery = sample_battery::battery(look, at, Small, 1.0);
    paint_card(ctx, look, at, &battery)?;
    let at = slot(size, 2.0, 0.0, Small);
    paint_card(ctx, look, at, &sample_calendar::calendar(look, at, Small))?;
    let at = slot(size, 0.0, 1.0, Medium);
    paint_card(ctx, look, at, &sample_weather::weather(look, at, Medium))?;
    let at = slot(size, 2.0, 1.0, Small);
    let music = sample_music::music(look, at, Small, (0, false, 0.3));
    paint_card(ctx, look, at, &music)?;
    let at = slot(size, 0.0, 2.0, Small);
    let reminders = sample_reminders::reminders(look, at, Small, &list);
    paint_card(ctx, look, at, &reminders)?;
    let at = slot(size, 1.0, 2.0, Medium);
    paint_card(ctx, look, at, &sample_calendar::calendar(look, at, Medium))
}
