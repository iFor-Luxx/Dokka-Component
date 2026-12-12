//! Demo de la píldora de navegación (anterior / siguiente): se desactiva en los
//! extremos. Mantén pulsada y arrastra: es de cristal.

use dokka_nav_pill::{
    Liquid, NavHalf, NavPillIcons, NavPillProps, nav_pill_at, nav_pill_divider, nav_pill_highlight,
    nav_pill_icons, nav_pill_panel,
};
use dokka_scene::{Color, Rect, Shadow, Text, TextAlign};
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{
    Demo, Input, Response, backdrop_color, paint_backdrop, paint_divider, paint_drop, paint_icon,
    paint_panel, paint_shadow, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PILL_WIDTH: f32 = 84.0;
const PILL_HEIGHT: f32 = 36.0;
const PAGES: usize = 5;

struct PillDemo {
    theme: SiteTheme,
    icons: NavPillIcons,
    page: usize,
    hovered: Option<NavHalf>,
    liquid: Liquid,
    last_frame: Option<f64>,
}

impl PillDemo {
    fn props(&self, size: (f32, f32)) -> NavPillProps {
        NavPillProps {
            bounds: Rect {
                x: (size.0 - PILL_WIDTH) / 2.0,
                y: (size.1 - PILL_HEIGHT) / 2.0 - 24.0,
                width: PILL_WIDTH,
                height: PILL_HEIGHT,
            },
            can_previous: self.page > 0,
            can_next: self.page + 1 < PAGES,
            hovered: self.hovered,
            liquid: self.liquid,
        }
    }
}

impl Demo for PillDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if self.theme.sync() {
            self.icons = NavPillIcons::new(&self.theme);
        }
        paint_backdrop(ctx, size.0, size.1);
        let props = self.props(size);
        let panel = nav_pill_panel(&self.theme, &props);
        let glow = props.liquid.glow();
        let shadow = Shadow {
            color: Color::rgba(0, 0, 0, 45 + (25.0 * glow) as u8),
            blur: 14.0 + 10.0 * glow,
            offset: (0.0, 4.0 + 3.0 * glow),
        };
        paint_shadow(ctx, &panel, &shadow)?;
        paint_drop(ctx, &panel)?;
        let highlight = nav_pill_highlight(&self.theme, &props);
        if highlight.bounds.width > 0.0 {
            paint_panel(ctx, &highlight)?;
        }
        paint_divider(ctx, &nav_pill_divider(&self.theme, &props));
        for icon in nav_pill_icons(&self.theme, &self.icons, &props) {
            paint_icon(ctx, &icon)?;
        }
        let color = if backdrop_color().red < 128 {
            Color::rgba(255, 255, 255, 255)
        } else {
            self.theme.settings.title
        };
        paint_text(
            ctx,
            &Text {
                x: size.0 / 2.0,
                center_y: props.bounds.y + PILL_HEIGHT + 34.0,
                content: format!("Página {} de {PAGES}", self.page + 1),
                size: 14.0,
                is_bold: false,
                color,
                align: TextAlign::Center,
            },
        )
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let props = self.props(size);
        let before = (self.liquid, self.page);
        match input {
            Input::Move { x, y } => {
                self.hovered = nav_pill_at(&props, x, y);
                self.liquid.hover(self.hovered.is_some());
                self.liquid.drag(x, y);
            }
            Input::Down { x, y } => {
                if nav_pill_at(&props, x, y).is_some() {
                    self.liquid.press(x, y);
                }
            }
            Input::Up { x, y } => {
                // Cuenta si se suelta sobre la cápsula, allí donde está ahora.
                let drawn = NavPillProps {
                    bounds: self.liquid.bounds(props.bounds),
                    ..props
                };
                if self.liquid.release(props.bounds, x, y) {
                    match nav_pill_at(&drawn, x, y) {
                        Some(NavHalf::Previous) => self.page -= 1,
                        Some(NavHalf::Next) => self.page += 1,
                        None => {}
                    }
                }
            }
            Input::Leave => {
                self.hovered = None;
                self.liquid.release(props.bounds, f32::MIN, f32::MIN);
                self.liquid.hover(false);
            }
            _ => {}
        }
        Response {
            redraw: before != (self.liquid, self.page),
            pointer: self.hovered.is_some() || self.liquid.is_held(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        let moving = self.liquid.tick(seconds);
        self.last_frame = Some(now_ms);
        moving
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = SiteTheme::new();
    run(PillDemo {
        icons: NavPillIcons::new(&theme),
        theme,
        page: 1,
        hovered: None,
        liquid: Liquid::default(),
        last_frame: None,
    })
}
