//! Demo del control segmentado. Pestañas y Relleno: pulsa una opción o
//! arrastra la pastilla, que se vuelve lente. Varias: enciende y apaga cada
//! una. Con el teclado, las flechas (y Espacio en Varias).

mod labels;
mod theme;
mod toggles;

use dokka_scene::{Color, Rect, Shadow};
use dokka_segmented_control::{
    SegmentedGlide, SegmentedProps, SegmentedStyle, segmented_at, segmented_liquid,
    segmented_liquid_texts, segmented_position,
};
use dokka_web_canvas::{
    Demo, Input, Response, contains, paint_drop, paint_panel, paint_shadow, paint_wallpaper, run,
    site_is_dark,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Ampliación, para ver bien la lente.
const SCALE: f32 = 1.6;
const HEIGHT: f32 = 30.0;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Tabs,
    Fill,
    Several,
}

struct SegmentedDemo {
    style: Style,
    tabs: SegmentedGlide,
    fill: SegmentedGlide,
    several: toggles::Several,
    last_frame: Option<f64>,
}

fn names(style: Style) -> &'static [&'static str] {
    match style {
        Style::Tabs => &["Día", "Semana", "Mes", "Año"],
        Style::Fill => &["Nuevas", "Respondidas"],
        Style::Several => &["B", "I", "U", "S"],
    }
}

/// La cápsula, centrada, en las medidas sin ampliar.
fn touch(style: Style, size: (f32, f32)) -> Rect {
    let each = match style {
        Style::Tabs => 66.0,
        Style::Fill => 108.0,
        Style::Several => 44.0,
    };
    let width = each * names(style).len() as f32;
    Rect {
        x: ((size.0 / SCALE - width) / 2.0).round(),
        y: ((size.1 / SCALE - HEIGHT) / 2.0).round(),
        width,
        height: HEIGHT,
    }
}

impl SegmentedDemo {
    fn glide(&mut self) -> &mut SegmentedGlide {
        match self.style {
            Style::Fill => &mut self.fill,
            _ => &mut self.tabs,
        }
    }

    fn paint(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
        dark: bool,
    ) -> Result<(), JsValue> {
        let theme = theme::theme(dark);
        let area = touch(self.style, size);
        let style = self.style;
        if style == Style::Several {
            return self.several.paint(ctx, &theme, area);
        }
        let glide = *self.glide();
        let props = SegmentedProps {
            options: names(style).iter().map(|name| (*name).to_owned()).collect(),
            selected: glide.selected(),
            style: if style == Style::Tabs {
                SegmentedStyle::Tabs
            } else {
                SegmentedStyle::Fill
            },
        };
        let [track, pill] = segmented_liquid(&theme, area, &props, &glide);
        paint_drop(ctx, &track)?;
        let lift = glide.lift();
        if lift > 0.0 {
            // La misma lente que la del interruptor: sombra y cristal.
            let shadow = Shadow {
                color: Color::rgba(0, 0, 0, (60.0 * lift) as u8),
                blur: 12.0,
                offset: (0.0, 5.0),
            };
            paint_shadow(ctx, &pill, &shadow)?;
            paint_drop(ctx, &pill)?;
        } else {
            paint_panel(ctx, &pill)?;
        }
        let ink = theme.settings.row_text;
        let selected = if style == Style::Fill {
            Color::rgba(255, 255, 255, 255)
        } else {
            ink
        };
        labels::paint(
            ctx,
            &segmented_liquid_texts(&theme, area, &props, &glide),
            pill.bounds,
            (ink, selected),
            style == Style::Tabs,
            lift,
        )
    }
}

impl Demo for SegmentedDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(260.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let dark = site_is_dark();
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        ctx.save();
        let scale = f64::from(SCALE);
        let painted = ctx
            .scale(scale, scale)
            .and_then(|()| self.paint(ctx, size, dark));
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let area = touch(self.style, size);
        let count = names(self.style).len();
        let several = self.style == Style::Several;
        let redraw = |pointer| Response {
            redraw: true,
            pointer,
        };
        match input {
            Input::Down { x, y } => {
                let (x, y) = (x / SCALE, y / SCALE);
                let Some(index) = segmented_at(area, count, x, y) else {
                    return Response::default();
                };
                if several {
                    self.several.press(index);
                } else {
                    let at = segmented_position(area, count, x);
                    self.glide().press(at);
                }
                redraw(true)
            }
            Input::Move { x, y } => {
                let (x, y) = (x / SCALE, y / SCALE);
                let over = contains(&area, x, y);
                if !several && self.glide().is_pressed() {
                    let at = segmented_position(area, count, x);
                    self.glide().drag(at);
                    return redraw(true);
                }
                Response {
                    redraw: false,
                    pointer: over,
                }
            }
            Input::Up { .. } | Input::Leave if !several => {
                self.glide().release();
                redraw(false)
            }
            Input::Key { key } => {
                if several {
                    if !self.several.key(&key) {
                        return Response::default();
                    }
                } else {
                    let now = self.glide().selected();
                    let next = match key.as_str() {
                        "ArrowLeft" => now.saturating_sub(1),
                        "ArrowRight" => (now + 1).min(count - 1),
                        _ => return Response::default(),
                    };
                    self.glide().set(next);
                }
                redraw(false)
            }
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(1.0 / 60.0, |last| ((now_ms - last) / 1000.0) as f32);
        let mut moving = self.tabs.tick(seconds);
        moving |= self.fill.tick(seconds);
        moving |= self.several.tick(seconds);
        self.last_frame = moving.then_some(now_ms);
        moving
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.style = match id {
            "pestanas" => Style::Tabs,
            "relleno" => Style::Fill,
            "varias" => Style::Several,
            _ => return false,
        };
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(SegmentedDemo {
        style: Style::Tabs,
        tabs: SegmentedGlide::at(0, 4),
        fill: SegmentedGlide::at(0, 2),
        several: toggles::Several::default(),
        last_frame: None,
    })
}
