//! Demo de la tarjeta de actualización: "Más tarde" e "Instalar".

mod glass;

use dokka_model::Version;
use dokka_theme::Theme;
use dokka_update_card::{
    UpdateCardHit, UpdateCardIcons, UpdateCardProps, update_card_hit, update_card_panel,
    update_card_size,
};
use dokka_web_canvas::{Demo, Input, Response, centered, paint_wallpaper, run, site_is_dark};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct UpdateDemo {
    theme: Theme,
    dark: bool,
    icons: UpdateCardIcons,
    hovered: Option<UpdateCardHit>,
    is_test: bool,
}

impl UpdateDemo {
    fn bounds(size: (f32, f32)) -> dokka_scene::Rect {
        centered(update_card_size(), size)
    }
}

impl Demo for UpdateDemo {
    fn panel(&self, size: (f32, f32)) -> Option<dokka_scene::Rect> {
        Some(Self::bounds(size))
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.is_test = match id {
            "estable" => false,
            "prueba" => true,
            _ => return false,
        };
        true
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = glass::theme(self.dark);
            self.icons = UpdateCardIcons::new(&self.theme);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let props = UpdateCardProps {
            app_name: "Mi app",
            version: Version {
                major: 0,
                minor: 0,
                patch: 3,
            },
            is_test: self.is_test,
        };
        let overlay = update_card_panel(
            &self.theme,
            &self.icons,
            Self::bounds(size),
            &props,
            self.hovered,
        );
        let height = overlay.panel.bounds.height;
        glass::paint(ctx, overlay, height)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Move { x, y } => {
                let hit = update_card_hit(Self::bounds(size), x, y);
                let changed = hit != self.hovered;
                self.hovered = hit;
                Response {
                    redraw: changed,
                    pointer: matches!(hit, Some(UpdateCardHit::Later | UpdateCardHit::Install)),
                }
            }
            Input::Leave => Response {
                redraw: self.hovered.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
        }
    }
}

/// La demo lista para pintar, sola o dentro de otra.
pub fn demo() -> Result<impl dokka_web_canvas::Demo, JsValue> {
    let dark = site_is_dark();
    let theme = glass::theme(dark);
    Ok(UpdateDemo {
        icons: UpdateCardIcons::new(&theme),
        theme,
        dark,
        hovered: None,
        is_test: false,
    })
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(demo()?)
}
