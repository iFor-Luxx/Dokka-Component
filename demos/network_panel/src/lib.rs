//! Demo del menú de red: apaga el Wi-Fi, elige una red o despliega las demás.

mod glass;

use dokka_liquid::Glide;
use dokka_network_panel::{
    Hotspot, Lens, Network, NetworkHit, NetworkIcons, NetworkPanelData, NetworkType,
    network_animate_switch, network_hit, network_next, network_panel, network_size,
};
use dokka_scene::Rect;
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_lifted, paint_wallpaper, run, site_is_dark};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const VPN: &str = "VPN del trabajo";
const HOME: &str = "Casa-5G";
const HOTSPOT: Hotspot = Hotspot {
    name: "iPhone de Alex",
    signal: 3,
    technology: "5G",
    battery: 0.7,
};
const fn network(name: &'static str, secure: bool) -> Network<'static> {
    Network { name, secure }
}
const KNOWN: [Network; 3] = [
    network(HOME, true),
    network("Oficina", true),
    network("Cafetería", false),
];
const OTHERS: [Network; 3] = [
    network("Vecinos_2.4G", true),
    network("Invitados", false),
    network("Biblioteca", true),
];
/// Aire entre el borde de la demo y el menú más alto.
const MARGIN: f32 = 24.0;

struct NetworkDemo {
    theme: Theme,
    /// Tema de la página con el que se armaron `theme` e `icons`.
    dark: bool,
    icons: NetworkIcons,
    wired: bool,
    /// El estilo "Sin internet": no hay ninguna red a la que entrar.
    offline: bool,
    wifi: Lens,
    wifi_on: bool,
    connected: &'static str,
    expanded: bool,
    highlighted: Option<NetworkHit>,
    height: Glide,
    last_frame: Option<f64>,
}

impl NetworkDemo {
    fn data(&self) -> NetworkPanelData<'static> {
        let (kind, name) = match (self.wired, self.wifi_on && !self.offline) {
            (true, _) => (NetworkType::Ethernet, "Cable"),
            (false, true) => (NetworkType::Wifi, self.connected),
            (false, false) => (NetworkType::Offline, ""),
        };
        // Sin internet no hay a qué entrar: ni redes, ni teléfono, ni VPN.
        let reachable = !self.offline;
        NetworkPanelData {
            kind,
            name,
            has_internet: reachable,
            wifi_on: self.wifi_on,
            hotspot: reachable.then_some(HOTSPOT),
            known: if reachable { &KNOWN } else { &[] },
            others: if reachable { &OTHERS } else { &[] },
            expanded: self.expanded,
            vpn: reachable.then_some(VPN),
            highlighted: self.highlighted,
        }
    }

    /// Alto del menú de Wi-Fi con todo desplegado.
    fn tallest(&self) -> f32 {
        network_size(&NetworkPanelData {
            kind: NetworkType::Wifi,
            wifi_on: true,
            hotspot: Some(HOTSPOT),
            known: &KNOWN,
            others: &OTHERS,
            vpn: Some(VPN),
            expanded: true,
            ..self.data()
        })
        .height
    }

    /// Centrado según el alto que lleva en este momento: al crecer no salta.
    fn bounds(&self, size: (f32, f32)) -> Rect {
        let wanted = network_size(&self.data());
        Rect {
            x: (size.0 - wanted.width) / 2.0,
            y: ((size.1 - self.height.value()) / 2.0).max(8.0),
            width: wanted.width,
            height: wanted.height,
        }
    }

    fn retarget(&mut self) {
        self.height.set_target(network_size(&self.data()).height);
    }

    fn choose(&mut self, hit: NetworkHit) {
        match hit {
            NetworkHit::Hotspot => self.connected = HOTSPOT.name,
            NetworkHit::Known(index) => {
                if let Some(network) = KNOWN.get(index) {
                    self.connected = network.name;
                }
            }
            NetworkHit::Other(index) => {
                if let Some(network) = OTHERS.get(index) {
                    self.connected = network.name;
                }
            }
            NetworkHit::OtherNetworks => self.expanded = !self.expanded,
            NetworkHit::Switch | NetworkHit::Settings => {}
        }
        self.retarget();
    }
}

impl Demo for NetworkDemo {
    fn panel(&self, size: (f32, f32)) -> Option<dokka_scene::Rect> {
        Some(dokka_scene::Rect {
            height: self.height.value(),
            ..self.bounds(size)
        })
    }

    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(self.tallest() + MARGIN * 2.0)
    }

    fn set_variant(&mut self, id: &str) -> bool {
        (self.wired, self.offline) = match id {
            "wifi" => (false, false),
            "ethernet" => (true, false),
            "sin_internet" => (false, true),
            _ => return false,
        };
        self.highlighted = None;
        self.height = Glide::at(network_size(&self.data()).height);
        true
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = glass::theme(self.dark);
            self.icons = NetworkIcons::new(&self.theme);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let bounds = self.bounds(size);
        let mut overlay = network_panel(&self.theme, &self.icons, bounds, &self.data());
        let knob = network_animate_switch(&self.theme, &mut overlay, bounds, &self.wifi);
        glass::paint(ctx, overlay, self.height.value())?;
        if let Some(knob) = knob.filter(|_| !self.wired) {
            paint_lifted(ctx, &knob, self.wifi.lift())?;
        }
        Ok(())
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let moved = self.wifi.tick(seconds);
        self.height.tick(seconds) || moved
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        let data = self.data();
        let redraw = Response {
            redraw: true,
            pointer: true,
        };
        match input {
            Input::Move { x, y } => {
                let hit = network_hit(bounds, &data, x, y);
                let changed = hit != self.highlighted;
                self.highlighted = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some(),
                }
            }
            Input::Down { x, y } => match network_hit(bounds, &data, x, y) {
                Some(NetworkHit::Switch) => {
                    self.wifi.press();
                    redraw
                }
                Some(hit) => {
                    self.choose(hit);
                    redraw
                }
                None => Response::default(),
            },
            Input::Up { .. } | Input::Leave => {
                if matches!(input, Input::Leave) {
                    self.highlighted = None;
                }
                self.wifi_on = self.wifi.release();
                self.retarget();
                redraw
            }
            Input::Key { key } => {
                match key.as_str() {
                    "ArrowDown" => {
                        self.highlighted = network_next(&data, self.highlighted, 1);
                    }
                    "ArrowUp" => {
                        self.highlighted = network_next(&data, self.highlighted, -1);
                    }
                    "Enter" | " " => match self.highlighted {
                        Some(NetworkHit::Switch) => {
                            self.wifi.press();
                            self.wifi_on = self.wifi.release();
                            self.retarget();
                        }
                        Some(hit) => self.choose(hit),
                        None => return Response::default(),
                    },
                    _ => return Response::default(),
                }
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
    let mut demo = NetworkDemo {
        icons: NetworkIcons::new(&theme),
        theme,
        dark,
        wired: false,
        offline: false,
        wifi: Lens::at(true),
        wifi_on: true,
        connected: HOME,
        expanded: false,
        highlighted: None,
        height: Glide::default(),
        last_frame: None,
    };
    demo.height = Glide::at(network_size(&demo.data()).height);
    Ok(demo)
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(demo()?)
}
