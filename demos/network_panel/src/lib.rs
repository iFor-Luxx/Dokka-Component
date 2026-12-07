//! Demo del panel de red: el botón de ajustes cambia el tipo de conexión.

use dokka_network_panel::{
    NetworkHit, NetworkIcons, NetworkPanelData, NetworkType, network_hit, network_panel,
    network_size,
};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct NetworkDemo {
    theme: Theme,
    icons: NetworkIcons,
    kind: NetworkType,
    highlighted: Option<NetworkHit>,
}

const VPN: Option<&str> = Some("VPN del trabajo");

impl NetworkDemo {
    fn bounds(size: (f32, f32)) -> dokka_scene::Rect {
        centered(network_size(true), size)
    }

    fn name(&self) -> &'static str {
        match self.kind {
            NetworkType::Wifi => "Casa-5G",
            NetworkType::Ethernet => "Cable",
            _ => "Sin conexión",
        }
    }
}

impl Demo for NetworkDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let data = NetworkPanelData {
            name: self.name(),
            kind: self.kind,
            has_internet: self.kind != NetworkType::Offline,
            vpn: VPN,
            highlighted: self.highlighted,
        };
        let overlay = network_panel(&self.theme, &self.icons, Self::bounds(size), &data);
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = Self::bounds(size);
        match input {
            Input::Move { x, y } => {
                let hit = network_hit(bounds, x, y, true);
                let changed = hit != self.highlighted;
                self.highlighted = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some(),
                }
            }
            Input::Down { x, y } if network_hit(bounds, x, y, true).is_some() => {
                self.kind = match self.kind {
                    NetworkType::Wifi => NetworkType::Ethernet,
                    NetworkType::Ethernet => NetworkType::Offline,
                    _ => NetworkType::Wifi,
                };
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Leave => Response {
                redraw: self.highlighted.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    run(NetworkDemo {
        icons: NetworkIcons::new(&theme),
        theme,
        kind: NetworkType::Wifi,
        highlighted: None,
    })
}
