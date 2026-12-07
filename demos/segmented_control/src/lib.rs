//! Demo del control segmentado, dentro de la tarjeta de ajustes de siempre.

use dokka_scene::Rect;
use dokka_segmented_control::{
    SegmentedProps, segmented_at, segmented_panels, segmented_texts, segmented_touch,
};
use dokka_settings_group::{SettingsGroupProps, group_labels, group_panel, row_bounds_for};
use dokka_theme::{Theme, settings as measures};
use dokka_web_canvas::{
    Demo, Input, Response, contains, glass_card, paint_glass, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct SegmentedDemo {
    theme: Theme,
    selected: usize,
}

fn group() -> SettingsGroupProps {
    SettingsGroupProps {
        top: 0.0,
        rows: vec!["Apariencia".to_string()],
        heights: vec![measures::CONTENT_ROW_HEIGHT],
        width: measures::CONTENT_WIDTH,
    }
}

fn touch() -> Rect {
    let group = group();
    segmented_touch(row_bounds_for(group.top, &group.heights, 0, group.width))
}

fn origin(size: (f32, f32)) -> (f32, f32) {
    (
        (size.0 - measures::CONTENT_WIDTH) / 2.0 - measures::CONTENT_LEFT,
        (size.1 - measures::CONTENT_ROW_HEIGHT) / 2.0,
    )
}

fn options() -> Vec<String> {
    ["Claro", "Oscuro", "Auto"].map(String::from).to_vec()
}

impl Demo for SegmentedDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let (x, y) = origin(size);
        ctx.translate(f64::from(x), f64::from(y))?;
        let group = group();
        paint_glass(
            ctx,
            &glass_card(&self.theme, group_panel(&self.theme, &group)),
        )?;
        for text in group_labels(&self.theme, &group, &[false]) {
            paint_text(ctx, &text)?;
        }
        let props = SegmentedProps {
            options: options(),
            selected: self.selected,
        };
        for panel in segmented_panels(&self.theme, touch(), &props) {
            paint_panel(ctx, &panel)?;
        }
        for mut text in segmented_texts(&self.theme, touch(), &props) {
            // Sobre el cristal claro el gris del tema casi no se lee: las opciones sin
            // elegir usan el color de texto normal.
            text.color = self.theme.settings.row_text;
            paint_text(ctx, &text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let (ox, oy) = origin(size);
        let count = options().len();
        match input {
            Input::Down { x, y } => {
                if let Some(index) = segmented_at(touch(), count, x - ox, y - oy) {
                    self.selected = index;
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                Response::default()
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: contains(&touch(), x - ox, y - oy),
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(SegmentedDemo {
        theme: dokka_theme::light(),
        selected: 0,
    })
}
