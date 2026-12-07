//! Demo de la tarjeta de vista previa del Dock: ventanas abiertas y controles de música.
//!
//! Las miniaturas son un marcador liso: la captura de la ventana la da Windows.

use dokka_preview_card::{
    MediaIcons, NowPlaying, PreviewHover, PreviewWindow, WindowButtonIcons, media_buttons,
    preview_card, preview_size, preview_slot, window_button_areas,
};
use dokka_scene::Rect;
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, centered, contains, paint_backdrop, paint_overlay, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct PreviewDemo {
    theme: Theme,
    window_icons: WindowButtonIcons,
    media_icons: MediaIcons,
    windows: Vec<PreviewWindow>,
    pinned: Vec<bool>,
    playing: bool,
    hovered: Option<usize>,
}

impl PreviewDemo {
    fn bounds(&self, size: (f32, f32)) -> Rect {
        centered(preview_size(self.windows.len(), true), size)
    }
}

impl Demo for PreviewDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(preview_size(self.windows.len(), true).height + 96.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let playing = NowPlaying {
            is_playing: self.playing,
        };
        let hovered = self.hovered.map(|index| PreviewHover {
            index,
            is_pinned: self.pinned.get(index).copied().unwrap_or(false),
        });
        let overlay = preview_card(
            &self.theme,
            &self.window_icons,
            self.bounds(size),
            &self.windows,
            Some((&playing, &self.media_icons)),
            hovered,
        );
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        match input {
            Input::Move { x, y } => {
                let hovered =
                    (0..self.windows.len()).find(|&i| contains(&preview_slot(bounds, i), x, y));
                let changed = hovered != self.hovered;
                self.hovered = hovered;
                Response {
                    redraw: changed,
                    pointer: hovered.is_some(),
                }
            }
            Input::Down { x, y } => {
                if contains(&media_buttons(bounds)[1], x, y) {
                    self.playing = !self.playing;
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                for index in 0..self.windows.len() {
                    let [close, pin] = window_button_areas(bounds, index);
                    if contains(&pin, x, y) {
                        self.pinned[index] = !self.pinned[index];
                        return Response {
                            redraw: true,
                            pointer: true,
                        };
                    }
                    if contains(&close, x, y) && self.windows.len() > 1 {
                        self.windows.remove(index);
                        self.pinned.remove(index);
                        self.hovered = None;
                        return Response {
                            redraw: true,
                            pointer: true,
                        };
                    }
                }
                Response::default()
            }
            Input::Leave => Response {
                redraw: self.hovered.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    let window = |id: u64, title: &str| PreviewWindow {
        window: id,
        title: title.to_string(),
    };
    run(PreviewDemo {
        window_icons: WindowButtonIcons::new(&theme),
        media_icons: MediaIcons::new(&theme),
        theme,
        windows: vec![
            window(1, "Documento sin título"),
            window(2, "Navegador"),
            window(3, "Terminal"),
        ],
        pinned: vec![false; 3],
        playing: true,
        hovered: None,
    })
}
