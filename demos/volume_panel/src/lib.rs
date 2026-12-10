//! Demo del panel de volumen: arrastra la barra, silencia o elige la salida.
//! Con mezclador, además, cada app lleva su volumen y su salida.

mod apps;
mod glass;
mod menu;
mod mixing;

use dokka_model::AudioOutput;
use dokka_scene::Rect;
use dokka_theme::Theme;
use dokka_volume_panel::{
    Lens, Swell, VolumePanelHit, VolumePanelIcons, VolumePanelProps, volume_app_value,
    volume_mixer, volume_panel, volume_panel_hit, volume_panel_lenses, volume_panel_size,
    volume_slider_value,
};
use dokka_web_canvas::{Demo, Input, Response, paint_lifted, paint_wallpaper, run, site_is_dark};
use mixing::Mixing;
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
    dragging: Option<Drag>,
    mixing: Mixing,
    /// Cuánto la ha corrido quien la aloja, si va dentro de otra demo.
    offset: (f32, f32),
    swell: Swell,
    mute_switch: Lens,
    last_frame: Option<f64>,
}

/// Qué barra se está arrastrando.
#[derive(Debug, Clone, Copy)]
enum Drag {
    Main,
    App(usize),
}

/// Del borde de arriba al panel con mezclador: se despliega hacia abajo.
const TOP: f32 = 30.0;

impl VolumeDemo {
    fn bounds(&self, size: (f32, f32)) -> Rect {
        let held = self.held();
        let mixer = self.mixing.mixer(held);
        let wanted = volume_panel_size(&self.outputs, mixer.as_ref());
        Rect {
            x: (size.0 - wanted.width) / 2.0,
            y: if mixer.is_some() {
                TOP
            } else {
                (size.1 - wanted.height) / 2.0
            },
            width: wanted.width,
            height: wanted.height,
        }
    }

    /// La pantalla en las coordenadas de esta demo.
    fn screen(&self, size: (f32, f32)) -> Rect {
        Rect {
            x: -self.offset.0,
            y: -self.offset.1,
            width: size.0,
            height: size.1,
        }
    }

    fn held(&self) -> Option<usize> {
        match self.dragging {
            Some(Drag::App(index)) => Some(index),
            _ => None,
        }
    }

    fn props(&self) -> VolumePanelProps<'_> {
        VolumePanelProps {
            level: self.level,
            is_muted: self.muted,
            hovered: self.hovered,
            swell: self.swell,
            mute_switch: self.mute_switch,
            mixer: self.mixing.mixer(self.held()),
        }
    }

    fn hit(&self, bounds: Rect, x: f32, y: f32) -> Option<VolumePanelHit> {
        let mixer = self.mixing.mixer(self.held());
        volume_panel_hit(bounds, x, y, &self.outputs, mixer.as_ref())
    }

    /// Pulsa lo que haya bajo el cursor; `false` si no había nada.
    fn press(&mut self, hit: Option<VolumePanelHit>, at: (f32, f32)) -> bool {
        match hit {
            Some(VolumePanelHit::Slider(value)) => {
                self.level = value;
                self.muted = false;
                self.mute_switch.set(false);
                self.dragging = Some(Drag::Main);
                self.swell.press();
            }
            Some(VolumePanelHit::Mute) => self.mute_switch.press(),
            Some(VolumePanelHit::Output(index)) => {
                for (i, output) in self.outputs.iter_mut().enumerate() {
                    output.is_default = i == index;
                }
            }
            Some(VolumePanelHit::Advanced) => self.mixing.toggle(),
            Some(VolumePanelHit::AppMute(index)) => self.mixing.mute(index),
            Some(VolumePanelHit::AppSlider(index, value)) => {
                self.mixing.set_level(index, value);
                self.dragging = Some(Drag::App(index));
                self.swell.press();
            }
            Some(VolumePanelHit::AppOutputs(index)) => self.mixing.pick(index, at),
            _ => return false,
        }
        true
    }

    /// El menú de salidas abierto se queda con la entrada.
    fn menu_input(&mut self, input: &Input, bounds: Rect, screen: Rect) -> Option<Response> {
        let place = self.mixing.placed(bounds, screen, &self.outputs)?;
        let menu = self
            .mixing
            .menu
            .as_mut()
            .filter(|menu| menu.drop.is_open())?;
        let app = menu.app;
        let choice = menu.input(input, &place);
        let pointer = menu.hovering();
        if let Some(output) = choice {
            self.mixing.choose(app, output);
        }
        self.hovered = None;
        Some(Response {
            redraw: true,
            pointer,
        })
    }

    fn release(&mut self) {
        self.dragging = None;
        self.swell.release();
        self.muted = self.mute_switch.release();
    }
}

impl Demo for VolumeDemo {
    fn panel(&self, size: (f32, f32)) -> Option<Rect> {
        Some(self.bounds(size))
    }

    fn preferred_height(&self, _width: f32) -> Option<f32> {
        let tallest = self.mixing.tallest(&self.outputs)?;
        Some(tallest + TOP * 2.0)
    }

    fn placed(&mut self, offset: (f32, f32)) {
        self.offset = offset;
    }

    fn covers(&self, x: f32, y: f32, size: (f32, f32)) -> bool {
        let place = self
            .mixing
            .placed(self.bounds(size), self.screen(size), &self.outputs);
        self.mixing
            .menu
            .as_ref()
            .zip(place)
            .is_some_and(|(menu, place)| menu.covers(&place, x, y))
    }

    fn dismiss(&mut self) {
        self.mixing.menu = None;
    }

    fn set_variant(&mut self, id: &str) -> bool {
        let enabled = match id {
            "mezclador" => true,
            "sencillo" => false,
            _ => return false,
        };
        self.mixing.enable(enabled);
        self.hovered = None;
        true
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = glass::theme(self.dark);
            self.icons = VolumePanelIcons::new(&self.theme);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let bounds = self.bounds(size);
        let props = self.props();
        let overlay = volume_panel(&self.theme, &self.icons, bounds, &props, &self.outputs);
        glass::paint(ctx, overlay)?;
        let parts = volume_mixer(&self.theme, &self.icons, bounds, &props, &self.outputs);
        let taken = self.mixing.menu.as_ref().map(|menu| menu.app);
        if let Some(parts) = &parts {
            let buttons = self.mixing.buttons(bounds, &self.outputs);
            let hovered = match self.hovered {
                Some(VolumePanelHit::AppOutputs(index)) => Some(index),
                _ => None,
            };
            mixing::paint(ctx, parts, &buttons, taken, hovered)?;
        }
        for (lens, lift) in volume_panel_lenses(&self.theme, bounds, &props, &self.outputs) {
            paint_lifted(ctx, &lens, lift)?;
        }
        // El menú va encima de todo.
        if let (Some(menu), Some(place)) = (
            &self.mixing.menu,
            self.mixing.placed(bounds, self.screen(size), &self.outputs),
        ) {
            menu.paint(ctx, &place)?;
        }
        Ok(())
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let mixed = self.mixing.tick(seconds, &self.outputs);
        let moved = self.mute_switch.tick(seconds);
        self.swell.tick(seconds) || moved || mixed
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        if let Some(response) = self.menu_input(&input, bounds, self.screen(size)) {
            return response;
        }
        match input {
            Input::Down { x, y } => {
                let hit = self.hit(bounds, x, y);
                if !self.press(hit, (x, y)) {
                    return Response::default();
                }
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Move { x, y } => {
                match self.dragging {
                    Some(Drag::Main) => self.level = volume_slider_value(bounds, x),
                    Some(Drag::App(index)) => {
                        let value = self
                            .mixing
                            .mixer(None)
                            .map(|mixer| volume_app_value(bounds, x, index, &self.outputs, &mixer));
                        if let Some(value) = value {
                            self.mixing.set_level(index, value);
                        }
                    }
                    None => {
                        let hit = self.hit(bounds, x, y);
                        let changed = hit != self.hovered;
                        self.hovered = hit;
                        return Response {
                            redraw: changed,
                            pointer: hit.is_some(),
                        };
                    }
                }
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Up { .. } => {
                self.release();
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            Input::Leave => {
                self.release();
                self.hovered = None;
                Response {
                    redraw: true,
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
        dragging: None,
        mixing: Mixing::new()?,
        offset: (0.0, 0.0),
        swell: Swell::default(),
        mute_switch: Lens::at(false),
        last_frame: None,
    })
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(demo()?)
}
