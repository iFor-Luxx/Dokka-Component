//! Demo del panel de música: anterior, reproducir/pausar y siguiente.

use dokka_music_panel::{
    MusicPanelHit, MusicPanelIcons, MusicTrack, music_panel_hit, music_panel_panel,
    music_panel_size,
};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const TRACKS: [(&str, &str); 3] = [
    ("Amanecer en la ciudad", "Los Faroles"),
    ("Cristal líquido", "Luz y Sombra"),
    ("Escritorio", "Ventana Abierta"),
];

struct MusicDemo {
    theme: Theme,
    icons: MusicPanelIcons,
    index: usize,
    playing: bool,
}

impl MusicDemo {
    fn track(&self) -> MusicTrack {
        let (title, artist) = TRACKS[self.index % TRACKS.len()];
        MusicTrack {
            title: title.to_string(),
            artist: artist.to_string(),
            is_playing: self.playing,
        }
    }

    fn bounds(&self, size: (f32, f32)) -> dokka_scene::Rect {
        centered(music_panel_size(Some(&self.track())), size)
    }
}

impl Demo for MusicDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let track = self.track();
        let overlay = music_panel_panel(
            &self.theme,
            &self.icons,
            self.bounds(size),
            Some(&track),
            None,
        );
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        let track = self.track();
        match input {
            Input::Down { x, y } => {
                match music_panel_hit(bounds, x, y, Some(&track)) {
                    Some(MusicPanelHit::Toggle) => self.playing = !self.playing,
                    Some(MusicPanelHit::Next) => self.index = (self.index + 1) % TRACKS.len(),
                    Some(MusicPanelHit::Previous) => {
                        self.index = (self.index + TRACKS.len() - 1) % TRACKS.len();
                    }
                    None => return Response::default(),
                }
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: music_panel_hit(bounds, x, y, Some(&track)).is_some(),
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    run(MusicDemo {
        icons: MusicPanelIcons::new(&theme),
        theme,
        index: 0,
        playing: true,
    })
}
