//! Demo del almacenamiento: pasa el cursor por la barra o la leyenda.

use dokka_storage_bar::{
    StorageCard, StorageCardProps, StorageCategory, StorageSegment, storage_card,
    storage_card_height, storage_color,
};
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_glass, paint_panel, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// (nombre, tamaño, parte del disco, número de color).
const CATEGORIES: [(&str, &str, f32, usize); 5] = [
    ("Apps", "96 GB", 96.0 / 512.0, 1),
    ("Documentos", "64 GB", 64.0 / 512.0, 6),
    ("Fotos", "52 GB", 52.0 / 512.0, 3),
    ("Música", "28 GB", 28.0 / 512.0, 2),
    ("Sistema", "48 GB", 48.0 / 512.0, 0),
];

struct StorageDemo {
    theme: SiteTheme,
    hovered: Option<usize>,
}

impl StorageDemo {
    fn card(&self, size: (f32, f32)) -> StorageCard {
        let categories = CATEGORIES.map(|(name, size, fraction, color)| StorageCategory {
            name,
            size,
            segment: StorageSegment {
                fraction,
                color: storage_color(&self.theme, color),
            },
        });
        let width = (size.0 - 32.0).min(480.0);
        let height = storage_card_height(width, categories.len());
        storage_card(
            &self.theme,
            (size.0 - width) / 2.0,
            (size.1 - height) / 2.0,
            width,
            &StorageCardProps {
                title: "Disco del sistema (C:)",
                summary: "288 GB de 512 GB usados",
                categories: &categories,
                free: "224 GB",
                hovered: self.hovered,
            },
        )
    }
}

impl Demo for StorageDemo {
    fn preferred_height(&self, width: f32) -> Option<f32> {
        let card = (width - 32.0).min(480.0);
        Some(storage_card_height(card, CATEGORIES.len()) + 48.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.theme.sync();
        paint_backdrop(ctx, size.0, size.1);
        let card = self.card(size);
        paint_glass(ctx, &card.panel)?;
        for panel in &card.panels {
            paint_panel(ctx, panel)?;
        }
        for text in &card.texts {
            paint_text(ctx, text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let hovered = match input {
            Input::Move { x, y } | Input::Down { x, y } => self.card(size).hit(x, y),
            Input::Leave => None,
            _ => return Response::default(),
        };
        let redraw = hovered != self.hovered;
        self.hovered = hovered;
        Response {
            redraw,
            pointer: hovered.is_some(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(StorageDemo {
        theme: SiteTheme::new(),
        hovered: None,
    })
}
