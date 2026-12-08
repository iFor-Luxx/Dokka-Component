//! Demo del Centro de control: arrastra el volumen y el brillo, silencia y reproduce.

use dokka_control_center_panel::{
    ControlCenterHit, ControlCenterIcons, ControlCenterProps, ControlMotionRects, FUSE_BLEND,
    FUSE_REACH, Liquid, control_center_brightness_value, control_center_hit, control_center_lenses,
    control_center_liquid, control_center_piece_at, control_center_rest, control_center_size,
    control_center_slider_value, fluid_blend, fuse,
};
use dokka_model::{
    ControlCells, ControlItem, HiddenControls, NetworkKind, NetworkState, NowPlayingInfo,
    VolumeState,
};
use dokka_scene::Overlay;
use dokka_scene::Rect;
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, centered, paint_backdrop, paint_fluid, paint_lifted, paint_overlay, run,
};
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
    /// Estado líquido de cada pieza, en el orden de `ControlItem`.
    presses: [Liquid; 13],
    last_frame: Option<f64>,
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
    fn panel(&self, size: (f32, f32)) -> Option<dokka_scene::Rect> {
        Some(self.bounds(size))
    }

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
        let overlay = control_center_liquid(
            &self.theme,
            &self.icons,
            self.bounds(size),
            &self.props,
            &self.presses,
        );
        let mut overlay = overlay;
        fluid(ctx, &mut overlay, fluid_blend(&self.presses, FUSE_BLEND))?;
        paint_overlay(ctx, &overlay)?;
        for (lens, lift) in
            control_center_lenses(&self.theme, &self.icons, self.bounds(size), &self.props)
        {
            paint_lifted(ctx, &lens, lift)?;
        }
        Ok(())
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32);
        self.last_frame = Some(now_ms);
        let moved = self.props.volume_swell.tick(seconds);
        let mut moving = self.props.brightness_swell.tick(seconds) || moved;
        for press in &mut self.presses {
            moving |= press.tick(seconds.min(0.05));
        }
        moving
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        let flexed = self.touch(&input, bounds);
        let mut response = self.controls(input, bounds);
        response.redraw |= flexed;
        response
    }
}

impl CenterDemo {
    /// El cristal: la pieza pulsada crece, se deja arrastrar y vuelve.
    fn touch(&mut self, input: &Input, bounds: Rect) -> bool {
        let before = self.presses;
        match *input {
            Input::Down { x, y } => {
                if let Some(item) = control_center_piece_at(bounds, x, y, &self.props)
                    && control_center_rest(bounds, &self.props, item).is_some()
                {
                    self.presses[item as usize].press(x, y);
                }
            }
            Input::Move { x, y } => {
                for press in &mut self.presses {
                    press.drag(x, y);
                }
            }
            Input::Up { x, y } => self.let_go(bounds, x, y),
            Input::Leave => self.let_go(bounds, f32::MIN, f32::MIN),
            _ => {}
        }
        before != self.presses
    }

    fn let_go(&mut self, bounds: Rect, x: f32, y: f32) {
        for item in ControlItem::FACTORY_ORDER {
            if let Some(rest) = control_center_rest(bounds, &self.props, item) {
                self.presses[item as usize].release(rest, x, y);
            }
        }
    }

    /// Lo que cambia al pulsar: deslizadores, silencio y reproducción.
    fn controls(&mut self, input: Input, bounds: Rect) -> Response {
        match input {
            Input::Down { x, y } => match control_center_hit(bounds, x, y, &self.props, false) {
                Some(ControlCenterHit::Slider(value)) => {
                    self.drag = Some(Drag::Volume);
                    self.props.volume_swell.press();
                    self.props.volume.level = value;
                    self.props.volume.is_muted = false;
                    Response {
                        redraw: true,
                        pointer: true,
                    }
                }
                Some(ControlCenterHit::Brightness(value)) => {
                    self.drag = Some(Drag::Brightness);
                    self.props.brightness_swell.press();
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
            Input::Up { .. } | Input::Leave => {
                self.props.volume_swell.release();
                self.props.brightness_swell.release();
                Response {
                    redraw: self.drag.take().is_some(),
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }
}

/// Pinta como un solo fluido las piezas que se han acercado y las quita de las
/// sueltas.
fn fluid(ctx: &CanvasRenderingContext2d, overlay: &mut Overlay, blend: f32) -> Result<(), JsValue> {
    // Sin apenas mezcla las piezas se pintan sueltas, con su forma exacta.
    if blend < 1.0 {
        return Ok(());
    }
    let groups = fuse(&overlay.tiles, FUSE_REACH, blend);
    let mut fused = Vec::new();
    for group in groups {
        // Comparten tinte: manda la más encendida.
        let look = group
            .members
            .iter()
            .filter_map(|&index| overlay.tiles.get(index))
            .max_by_key(|tile| tile.tint.alpha);
        if let Some(look) = look {
            paint_fluid(ctx, &group.outlines, look, overlay.tile_shadow.as_ref())?;
            fused.extend(group.members);
        }
    }
    fused.sort_unstable();
    for index in fused.into_iter().rev() {
        if index < overlay.tiles.len() {
            overlay.tiles.remove(index);
        }
    }
    Ok(())
}

/// La demo lista para pintar, sola o dentro de otra.
pub fn demo() -> Result<impl dokka_web_canvas::Demo, JsValue> {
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
        volume_swell: Default::default(),
        brightness_swell: Default::default(),
    };
    Ok(CenterDemo {
        icons: ControlCenterIcons::new(&theme),
        theme,
        props,
        drag: None,
        presses: [Liquid::default(); 13],
        last_frame: None,
    })
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(demo()?)
}
