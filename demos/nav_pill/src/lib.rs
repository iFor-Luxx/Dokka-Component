//! Demo de la píldora de navegación (anterior / siguiente): se desactiva en los extremos.

use dokka_nav_pill::{
    NavHalf, NavPillIcons, NavPillProps, nav_pill_at, nav_pill_divider, nav_pill_highlight,
    nav_pill_icons, nav_pill_panel,
};
use dokka_scene::{Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_divider, paint_glass, paint_icon, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const PILL_WIDTH: f32 = 84.0;
const PILL_HEIGHT: f32 = 36.0;
const PAGES: usize = 5;
/// Tarjeta clara bajo la píldora y su texto, para que se lean en los dos temas.
const CARD_WIDTH: f32 = 200.0;
const CARD_HEIGHT: f32 = 112.0;
const CARD_RADIUS: f32 = 20.0;

struct PillDemo {
    theme: Theme,
    icons: NavPillIcons,
    page: usize,
    hovered: Option<NavHalf>,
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
        }
    }
}

impl Demo for PillDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let props = self.props(size);
        paint_panel(
            ctx,
            &Panel {
                bounds: Rect {
                    x: (size.0 - CARD_WIDTH) / 2.0,
                    y: props.bounds.y - 20.0,
                    width: CARD_WIDTH,
                    height: CARD_HEIGHT,
                },
                corner_radius: CARD_RADIUS,
                border_width: 1.0,
                tint: self.theme.settings.window,
                border: self.theme.settings.window_border,
            },
        )?;
        paint_glass(ctx, &nav_pill_panel(&self.theme, &props))?;
        let highlight = nav_pill_highlight(&self.theme, &props);
        if highlight.bounds.width > 0.0 {
            paint_panel(ctx, &highlight)?;
        }
        paint_divider(ctx, &nav_pill_divider(&self.theme, &props));
        for icon in nav_pill_icons(&self.theme, &self.icons, &props) {
            paint_icon(ctx, &icon)?;
        }
        paint_text(
            ctx,
            &Text {
                x: size.0 / 2.0,
                center_y: props.bounds.y + PILL_HEIGHT + 30.0,
                content: format!("Página {} de {PAGES}", self.page + 1),
                size: 14.0,
                is_bold: false,
                color: self.theme.settings.title,
                align: TextAlign::Center,
            },
        )
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let props = self.props(size);
        match input {
            Input::Move { x, y } => {
                let hovered = nav_pill_at(&props, x, y);
                let changed = hovered != self.hovered;
                self.hovered = hovered;
                Response {
                    redraw: changed,
                    pointer: hovered.is_some(),
                }
            }
            Input::Down { x, y } => {
                match nav_pill_at(&props, x, y) {
                    Some(NavHalf::Previous) if props.can_previous => self.page -= 1,
                    Some(NavHalf::Next) if props.can_next => self.page += 1,
                    _ => return Response::default(),
                }
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Leave => {
                let changed = self.hovered.take().is_some();
                Response {
                    redraw: changed,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    run(PillDemo {
        icons: NavPillIcons::new(&theme),
        theme,
        page: 1,
        hovered: None,
    })
}
