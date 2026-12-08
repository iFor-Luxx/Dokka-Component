//! Demo del reproductor: reproducir, saltar de canción y arrastrar el avance.

mod art;
mod glass;

use std::sync::Arc;

use dokka_music_panel::{
    MusicPanelHit, MusicPanelIcons, MusicPanelState, MusicStyle, MusicTrack, music_panel,
    music_panel_cover, music_panel_hit, music_panel_progress, music_panel_size,
};
use dokka_scene::{Bitmap, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_wallpaper, run, site_is_dark};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Título, artista, disco, duración y colores de la carátula.
type Song = (&'static str, &'static str, &'static str, f32, [[f32; 3]; 5]);

const SONGS: [Song; 3] = [
    (
        "Amanecer en la ciudad",
        "Los Faroles",
        "Primera luz",
        206.0,
        [
            [88.0, 62.0, 128.0],
            [240.0, 140.0, 110.0],
            [255.0, 226.0, 160.0],
            [124.0, 62.0, 104.0],
            [56.0, 30.0, 70.0],
        ],
    ),
    (
        "Cristal líquido",
        "Luz y Sombra",
        "Reflejos",
        184.0,
        [
            [14.0, 40.0, 92.0],
            [72.0, 150.0, 196.0],
            [226.0, 246.0, 255.0],
            [34.0, 92.0, 136.0],
            [10.0, 40.0, 72.0],
        ],
    ),
    (
        "Verde abril",
        "Cumbre",
        "Senderos",
        231.0,
        [
            [92.0, 158.0, 168.0],
            [220.0, 232.0, 170.0],
            [255.0, 244.0, 184.0],
            [92.0, 144.0, 92.0],
            [34.0, 80.0, 58.0],
        ],
    ),
];

struct MusicDemo {
    theme: Theme,
    /// Tema de la página con el que se armaron `theme` e `icons`.
    dark: bool,
    icons: MusicPanelIcons,
    covers: Vec<Arc<Bitmap>>,
    /// A tamaño grande y preparadas para ese estilo.
    large: Vec<Arc<Bitmap>>,
    style: MusicStyle,
    index: usize,
    playing: bool,
    position: f32,
    shuffle: bool,
    repeat: bool,
    state: MusicPanelState,
    last_frame: Option<f64>,
}

impl MusicDemo {
    fn track(&self) -> MusicTrack {
        let (title, artist, album, duration, _) = SONGS[self.index % SONGS.len()];
        MusicTrack {
            title: title.to_owned(),
            artist: artist.to_owned(),
            album: album.to_owned(),
            is_playing: self.playing,
            position: self.position,
            duration,
            shuffle: self.shuffle,
            repeat: self.repeat,
        }
    }

    fn bounds(&self, size: (f32, f32)) -> Rect {
        centered(music_panel_size(self.style), size)
    }

    fn skip(&mut self, step: usize) {
        self.index = (self.index + step) % SONGS.len();
        self.position = 0.0;
    }

    fn seek(&mut self, amount: f32) {
        self.position = amount * SONGS[self.index].3;
    }

    fn activate(&mut self, hit: MusicPanelHit) {
        match hit {
            MusicPanelHit::Toggle => self.playing = !self.playing,
            MusicPanelHit::Next => self.skip(1),
            MusicPanelHit::Previous => self.skip(SONGS.len() - 1),
            MusicPanelHit::Shuffle => self.shuffle = !self.shuffle,
            MusicPanelHit::Repeat => self.repeat = !self.repeat,
            MusicPanelHit::Seek(amount) => self.seek(amount),
        }
        // El reloj vuelve a empezar: no cuenta el rato que estuvo parado.
        self.last_frame = None;
    }
}

impl Demo for MusicDemo {
    fn panel(&self, size: (f32, f32)) -> Option<dokka_scene::Rect> {
        Some(self.bounds(size))
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.style = match id {
            "mini" => MusicStyle::MiniPlayer,
            "caratula" => MusicStyle::Cover,
            "centro" => MusicStyle::Square,
            _ => return false,
        };
        self.state = MusicPanelState::default();
        true
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = glass::theme(self.dark);
            self.icons = MusicPanelIcons::new(&self.theme);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let track = self.track();
        let parts = music_panel(
            &self.theme,
            &self.icons,
            self.style,
            self.bounds(size),
            Some(&track),
            if self.style == MusicStyle::Cover {
                self.large.get(self.index)
            } else {
                self.covers.get(self.index)
            },
            self.state,
        );
        glass::paint(ctx, &parts)
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.25);
        self.last_frame = Some(now_ms);
        if !self.playing || matches!(self.state.pressed, Some(MusicPanelHit::Seek(_))) {
            return false;
        }
        self.position += seconds;
        if self.position >= SONGS[self.index].3 {
            if self.repeat {
                self.position = 0.0;
            } else {
                self.skip(1);
            }
        }
        true
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        let track = self.track();
        let style = self.style;
        let under = |x, y| music_panel_hit(style, bounds, x, y, Some(&track));
        let redraw = Response {
            redraw: true,
            pointer: true,
        };
        match input {
            Input::Down { x, y } => {
                let Some(hit) = under(x, y) else {
                    return Response::default();
                };
                self.state.pressed = Some(hit);
                if let MusicPanelHit::Seek(amount) = hit {
                    self.seek(amount);
                }
                redraw
            }
            Input::Move { x, y } => {
                if matches!(self.state.pressed, Some(MusicPanelHit::Seek(_))) {
                    if let Some(amount) = music_panel_progress(style, bounds, x) {
                        self.seek(amount);
                    }
                    return redraw;
                }
                let hit = under(x, y);
                let changed = hit != self.state.hovered;
                self.state.hovered = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some(),
                }
            }
            // Los botones actúan al soltar encima; la barra ya se movió.
            Input::Up { x, y } => {
                let released = self.state.pressed.take();
                if let Some(hit) = released
                    && !matches!(hit, MusicPanelHit::Seek(_))
                    && under(x, y) == Some(hit)
                {
                    self.activate(hit);
                }
                self.last_frame = None;
                redraw
            }
            Input::Leave => {
                self.state = MusicPanelState::default();
                redraw
            }
            Input::Key { key } => {
                let hit = match key.as_str() {
                    " " | "Enter" => MusicPanelHit::Toggle,
                    "ArrowRight" => MusicPanelHit::Next,
                    "ArrowLeft" => MusicPanelHit::Previous,
                    _ => return Response::default(),
                };
                self.activate(hit);
                redraw
            }
            _ => Response::default(),
        }
    }
}

/// La demo lista para pintar, sola o dentro de otra.
pub fn demo() -> Result<impl dokka_web_canvas::Demo, JsValue> {
    let dark = site_is_dark();
    let theme = glass::theme(dark);
    let covers = |side| SONGS.iter().map(move |song| art::art(song.4, side));
    Ok(MusicDemo {
        large: covers(art::LARGE)
            .map(|art| music_panel_cover(&art))
            .collect(),
        icons: MusicPanelIcons::new(&theme),
        theme,
        dark,
        covers: covers(art::SMALL).collect(),
        style: MusicStyle::MiniPlayer,
        index: 0,
        playing: true,
        position: 86.0,
        shuffle: false,
        repeat: false,
        state: MusicPanelState::default(),
        last_frame: None,
    })
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(demo()?)
}
