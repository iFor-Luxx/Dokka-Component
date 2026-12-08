//! Demo del panel de volumen: arrastra la barra, silencia o elige la salida.

mod glass;

use dokka_model::AudioOutput;
use dokka_theme::Theme;
use dokka_volume_panel::{
    Lens, Swell, VolumePanelHit, VolumePanelIcons, VolumePanelProps, volume_panel,
    volume_panel_hit, volume_panel_lenses, volume_panel_size, volume_slider_value,
};
use dokka_web_canvas::{
    Demo, Input, Response, centered, paint_lifted, paint_wallpaper, run, site_is_dark,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct VolumeDemo {
    theme: Theme,
    /// Tema de la página con el que se armaron `theme` e `icons`.
    dark: bool,
    icons: VolumePanelIcons,
    outputs: Vec<AudioOutput>,
    level: f32,
    muted: bool,
    hovered: Option<VolumePanelHit>,
    dragging: bool,
    swell: Swell,
    mute_switch: Lens,
    last_frame: Option<f64>,
}

impl VolumeDemo {
    fn bounds(&self, size: (f32, f32)) -> dokka_scene::Rect {
        centered(volume_panel_size(self.outputs.len()), size)
    }
}

impl Demo for VolumeDemo {
    fn panel(&self, size: (f32, f32)) -> Option<dokka_scene::Rect> {
        Some(self.bounds(size))
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = glass::theme(self.dark);
            self.icons = VolumePanelIcons::new(&self.theme);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let props = VolumePanelProps {
            level: self.level,
            is_muted: self.muted,
            hovered: self.hovered,
            swell: self.swell,
            mute_switch: self.mute_switch,
        };
        let overlay = volume_panel(
            &self.theme,
            &self.icons,
            self.bounds(size),
            &props,
            &self.outputs,
        );
        glass::paint(ctx, overlay)?;
        for (lens, lift) in
            volume_panel_lenses(&self.theme, self.bounds(size), &props, &self.outputs)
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
        let moved = self.mute_switch.tick(seconds);
        self.swell.tick(seconds) || moved
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        match input {
            Input::Down { x, y } => {
                match volume_panel_hit(bounds, x, y, &self.outputs) {
                    Some(VolumePanelHit::Slider(value)) => {
                        self.level = value;
                        self.muted = false;
                        self.mute_switch.set(false);
                        self.dragging = true;
                        self.swell.press();
                    }
                    Some(VolumePanelHit::Mute) => self.mute_switch.press(),
                    Some(VolumePanelHit::Output(index)) => {
                        for (i, output) in self.outputs.iter_mut().enumerate() {
                            output.is_default = i == index;
                        }
                    }
                    _ => return Response::default(),
                }
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Move { x, y } => {
                if self.dragging {
                    self.level = volume_slider_value(bounds, x);
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                let hit = volume_panel_hit(bounds, x, y, &self.outputs);
                let changed = hit != self.hovered;
                self.hovered = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some(),
                }
            }
            Input::Up { .. } => {
                self.dragging = false;
                self.swell.release();
                self.muted = self.mute_switch.release();
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            Input::Leave => {
                self.dragging = false;
                self.swell.release();
                self.muted = self.mute_switch.release();
                Response {
                    redraw: self.hovered.take().is_some(),
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }
}

/// La demo lista para pintar, sola o dentro de otra.
pub fn demo() -> Result<impl dokka_web_canvas::Demo, JsValue> {
    let dark = site_is_dark();
    let theme = glass::theme(dark);
    let output = |name: &str, is_default: bool| AudioOutput {
        id: name.to_string(),
        name: name.to_string(),
        is_default,
    };
    Ok(VolumeDemo {
        icons: VolumePanelIcons::new(&theme),
        theme,
        dark,
        outputs: vec![
            output("Altavoces", true),
            output("Auriculares", false),
            output("Monitor HDMI", false),
        ],
        level: 0.55,
        muted: false,
        hovered: None,
        dragging: false,
        swell: Swell::default(),
        mute_switch: Lens::at(false),
        last_frame: None,
    })
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(demo()?)
}
