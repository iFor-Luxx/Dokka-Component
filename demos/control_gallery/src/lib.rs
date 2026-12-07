//! Demo de la galería de controles: elige categoría, desplaza y busca.
//!
//! La galería mide 760×900; si el marco es más chico se escala para que quepa.

use std::sync::Arc;

use dokka_control_center_panel::{ControlCenterIcons, ControlCenterProps, ControlMotionRects};
use dokka_control_gallery::{
    CATEGORY_COUNT, ControlGalleryProps, GalleryHit, gallery_hit, gallery_panel,
};
use dokka_icons::{
    control_center_calculator_icon, control_center_clock_icon, control_center_desktop_icon,
    control_center_lock_icon, control_center_play_icon, control_center_screen_clip_icon,
    control_center_sun_icon, control_center_task_view_icon, control_center_volume_icon,
    control_center_wifi_icon, search_field_icon,
};
use dokka_model::{
    ControlCells, HiddenControls, NetworkKind, NetworkState, NowPlayingInfo, VolumeState,
};
use dokka_scene::{Drawing, Rect, Size};
use dokka_theme::{Theme, control_gallery as measures};
use dokka_web_canvas::{Demo, Input, Response, centered, paint_backdrop, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const BLINK_MS: f64 = 530.0;
const MAX_CHARACTERS: usize = 32;

struct GalleryDemo {
    theme: Theme,
    icons: ControlCenterIcons,
    magnifier: Arc<Drawing>,
    badges: Vec<Arc<Drawing>>,
    center: ControlCenterProps,
    selected: usize,
    query: String,
    list_scroll: f32,
    grid_scroll: f32,
    cursor_visible: bool,
    last_blink: f64,
}

impl GalleryDemo {
    fn props(&self) -> ControlGalleryProps {
        ControlGalleryProps {
            center: self.center.clone(),
            selected: self.selected.min(CATEGORY_COUNT - 1),
            query: self.query.clone(),
            list_scroll: self.list_scroll,
            grid_scroll: self.grid_scroll,
            cursor_visible: self.cursor_visible,
        }
    }

    /// Escala que hace caber la galería en el marco, y tamaño virtual resultante.
    fn fit(size: (f32, f32)) -> (f32, (f32, f32)) {
        let scale = ((size.0 - 16.0) / measures::WIDTH)
            .min((size.1 - 16.0) / measures::HEIGHT)
            .clamp(0.1, 1.0);
        (scale, (size.0 / scale, size.1 / scale))
    }

    fn rect(size: (f32, f32)) -> Rect {
        let (_, virtual_size) = Self::fit(size);
        centered(
            Size {
                width: measures::WIDTH,
                height: measures::HEIGHT,
            },
            virtual_size,
        )
    }
}

impl Demo for GalleryDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let (scale, _) = Self::fit(size);
        ctx.scale(f64::from(scale), f64::from(scale))?;
        let overlay = gallery_panel(
            &self.theme,
            &self.icons,
            &self.magnifier,
            &self.badges,
            Self::rect(size),
            &self.props(),
        );
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let (scale, _) = Self::fit(size);
        let rect = Self::rect(size);
        match input {
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: gallery_hit(rect, &self.props(), x / scale, y / scale).is_some(),
            },
            Input::Down { x, y } => match gallery_hit(rect, &self.props(), x / scale, y / scale) {
                Some(GalleryHit::Category(index)) => {
                    self.selected = index;
                    self.grid_scroll = 0.0;
                    Response {
                        redraw: true,
                        pointer: true,
                    }
                }
                _ => Response::default(),
            },
            Input::Wheel { delta, .. } => {
                self.grid_scroll = (self.grid_scroll + delta).max(0.0);
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            Input::Key { key } => {
                let mut chars = key.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None)
                        if !c.is_control() && self.query.chars().count() < MAX_CHARACTERS =>
                    {
                        self.query.push(c);
                    }
                    _ if key == "Backspace" => {
                        self.query.pop();
                    }
                    _ => return Response::default(),
                }
                self.grid_scroll = 0.0;
                self.cursor_visible = true;
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        if now_ms - self.last_blink >= BLINK_MS {
            self.cursor_visible = !self.cursor_visible;
            self.last_blink = now_ms;
        }
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    let white = theme.tray.circle_active_icon;
    let badges = [
        control_center_task_view_icon(white),
        control_center_play_icon(white),
        control_center_screen_clip_icon(white),
        control_center_wifi_icon(white),
        control_center_desktop_icon(white),
        control_center_lock_icon(white),
        control_center_sun_icon(white),
        control_center_clock_icon(white),
        control_center_volume_icon(white),
        control_center_calculator_icon(white),
    ]
    .into_iter()
    .map(Arc::new)
    .collect();
    let center = ControlCenterProps {
        network: NetworkState {
            kind: NetworkKind::Wifi,
            name: "Casa".to_string(),
            has_internet: true,
            vpn: None,
        },
        volume: VolumeState {
            level: 0.6,
            is_muted: false,
        },
        now_playing: NowPlayingInfo {
            title: "Canción de ejemplo".to_string(),
            artist: "Artista".to_string(),
            is_playing: true,
        },
        artwork: None,
        brightness: Some(0.7),
        hidden: HiddenControls::empty(),
        cells: ControlCells::default(),
        motion: ControlMotionRects::default(),
        lifted: None,
        ghost: None,
    };
    run(GalleryDemo {
        icons: ControlCenterIcons::new(&theme),
        magnifier: Arc::new(search_field_icon(theme.tray.text)),
        theme,
        badges,
        center,
        selected: 0,
        query: String::new(),
        list_scroll: 0.0,
        grid_scroll: 0.0,
        cursor_visible: true,
        last_blink: 0.0,
    })
}
