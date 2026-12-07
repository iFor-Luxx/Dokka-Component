//! Demo del Centro de control: arrastra el volumen y el brillo, silencia y reproduce.

use dokka_control_center_panel::{
    ControlCenterHit, ControlCenterIcons, ControlCenterProps, ControlMotionRects,
    control_center_brightness_value, control_center_hit, control_center_panel, control_center_size,
    control_center_slider_value,
};
use dokka_model::{
    ControlCells, HiddenControls, NetworkKind, NetworkState, NowPlayingInfo, VolumeState,
};
use dokka_scene::Rect;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_backdrop, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

#[derive(Clone, Copy)]
enum Drag {
    Volume,
    Brightness,
}

struct CenterDemo {
    theme: Theme,
    icons: ControlCenterIcons,
    props: ControlCenterProps,
    drag: Option<Drag>,
}

impl CenterDemo {
    fn bounds(&self, size: (f32, f32)) -> Rect {
        let panel = control_center_size(
            self.props.cells,
            self.props.hidden,
            self.props.brightness,
            false,
        );
        centered(panel, size)
    }
}

impl Demo for CenterDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        let panel = control_center_size(
            self.props.cells,
            self.props.hidden,
            self.props.brightness,
            false,
        );
        Some(panel.height + 96.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let overlay = control_center_panel(
            &self.theme,
            &self.icons,
            self.bounds(size),
            &self.props,
            false,
        );
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        match input {
            Input::Down { x, y } => match control_center_hit(bounds, x, y, &self.props, false) {
                Some(ControlCenterHit::Slider(value)) => {
                    self.drag = Some(Drag::Volume);
                    self.props.volume.level = value;
                    self.props.volume.is_muted = false;
                    Response {
                        redraw: true,
                        pointer: true,
                    }
                }
                Some(ControlCenterHit::Brightness(value)) => {
                    self.drag = Some(Drag::Brightness);
                    self.props.brightness = Some(value);
                    Response {
                        redraw: true,
                        pointer: true,
                    }
                }
                Some(ControlCenterHit::Mute) => {
                    self.props.volume.is_muted = !self.props.volume.is_muted;
                    Response {
                        redraw: true,
                        pointer: true,
                    }
                }
                Some(ControlCenterHit::Toggle) => {
                    self.props.now_playing.is_playing = !self.props.now_playing.is_playing;
                    Response {
                        redraw: true,
                        pointer: true,
                    }
                }
                _ => Response::default(),
            },
            Input::Move { x, y } => match self.drag {
                Some(Drag::Volume) => {
                    self.props.volume.level = control_center_slider_value(bounds, x, &self.props);
                    Response {
                        redraw: true,
                        pointer: true,
                    }
                }
                Some(Drag::Brightness) => {
                    self.props.brightness =
                        Some(control_center_brightness_value(bounds, x, &self.props));
                    Response {
                        redraw: true,
                        pointer: true,
                    }
                }
                None => Response {
                    redraw: false,
                    pointer: control_center_hit(bounds, x, y, &self.props, false).is_some(),
                },
            },
            Input::Up { .. } | Input::Leave => Response {
                redraw: false,
                pointer: {
                    self.drag = None;
                    false
                },
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    let props = ControlCenterProps {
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
    run(CenterDemo {
        icons: ControlCenterIcons::new(&theme),
        theme,
        props,
        drag: None,
    })
}
