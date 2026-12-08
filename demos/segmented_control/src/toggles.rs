//! El estilo de varias a la vez, con sus cuatro letras de formato.

use dokka_liquid::Glide;
use dokka_scene::{Color, Panel, Rect};
use dokka_segmented_control::{segment_bounds, segmented_toggles};
use dokka_theme::Theme;
use dokka_web_canvas::{css_color, paint_drop, paint_panel};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

const LETTERS: [(&str, &str); 4] = [("B", "700 "), ("I", "italic "), ("U", ""), ("S", "")];

pub(crate) struct Several {
    on: [bool; 4],
    focus: Option<usize>,
    popped: usize,
    /// Cuánto encoge o crece la pulsada, en centésimas.
    pop: Glide,
}

impl Default for Several {
    fn default() -> Self {
        Self {
            on: [true, false, false, false],
            focus: None,
            popped: 0,
            pop: Glide::at(0.0),
        }
    }
}

impl Several {
    pub(crate) fn press(&mut self, index: usize) {
        if let Some(lit) = self.on.get_mut(index) {
            *lit = !*lit;
            self.popped = index;
            self.focus = None;
            self.pop = Glide::at(-10.0);
            self.pop.set_target(0.0);
        }
    }

    pub(crate) fn key(&mut self, key: &str) -> bool {
        let now = self.focus.unwrap_or(0);
        match key {
            "ArrowLeft" => self.focus = Some(now.saturating_sub(1)),
            "ArrowRight" => self.focus = Some(self.focus.map_or(0, |at| (at + 1).min(3))),
            " " | "Enter" => {
                self.press(now);
                self.focus = Some(now);
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn tick(&mut self, seconds: f32) -> bool {
        self.pop.tick(seconds)
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        area: Rect,
    ) -> Result<(), JsValue> {
        let pop = Some((self.popped, self.pop.value() / 100.0));
        let parts = segmented_toggles(theme, area, &self.on, pop);
        paint_drop(ctx, &parts.track)?;
        for fill in &parts.fills {
            paint_panel(ctx, fill)?;
        }
        ctx.set_fill_style_str(&css_color(Color {
            alpha: 60,
            ..theme.settings.row_text
        }));
        for line in &parts.dividers {
            ctx.fill_rect(
                line.x.into(),
                line.y.into(),
                line.width.into(),
                line.height.into(),
            );
        }
        for (index, (letter, weight)) in LETTERS.into_iter().enumerate() {
            let cell = segment_bounds(area, index, LETTERS.len());
            let (x, y) = (cell.x + cell.width / 2.0, cell.y + cell.height / 2.0);
            let ink = if self.on[index] {
                "#ffffff".to_owned()
            } else {
                css_color(theme.settings.row_text)
            };
            ctx.set_fill_style_str(&ink);
            ctx.set_font(&format!("{weight}14px 'Segoe UI', system-ui, sans-serif"));
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");
            ctx.fill_text(letter, x.into(), y.into())?;
            // Subrayado y tachado: la raya.
            let bar = match letter {
                "U" => Some(y + 9.0),
                "S" => Some(y),
                _ => None,
            };
            if let Some(bar) = bar {
                ctx.fill_rect(f64::from(x - 6.0), f64::from(bar - 0.6), 12.0, 1.2);
            }
        }
        if let Some(at) = self.focus {
            let cell = segment_bounds(area, at, LETTERS.len());
            let ring = Color::rgba(0, 122, 255, 200);
            paint_panel(
                ctx,
                &Panel {
                    bounds: cell,
                    corner_radius: cell.height / 2.0,
                    border_width: 2.0,
                    tint: Color { alpha: 0, ..ring },
                    border: ring,
                },
            )?;
        }
        Ok(())
    }
}
