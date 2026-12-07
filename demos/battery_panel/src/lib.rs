//! Demo del panel de batería: pulsa el panel para alternar entre lista y anillos.

use dokka_battery_panel::{
    BatteryPanelIcons, BatteryPanelProps, battery_panel, battery_panel_size,
};
use dokka_model::{BatteryKind, BatteryPanelStyle, DeviceBattery};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, centered, contains, paint_overlay, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct BatteryDemo {
    theme: Theme,
    icons: BatteryPanelIcons,
    devices: Vec<DeviceBattery>,
    style: BatteryPanelStyle,
}

fn device(name: &str, kind: BatteryKind, percent: u8, charging: bool) -> DeviceBattery {
    DeviceBattery {
        id: name.to_string(),
        name: name.to_string(),
        kind,
        percent,
        charging,
        stale_minutes: None,
    }
}

impl BatteryDemo {
    fn bounds(&self, size: (f32, f32)) -> dokka_scene::Rect {
        centered(battery_panel_size(self.style, self.devices.len()), size)
    }
}

impl Demo for BatteryDemo {
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        dokka_web_canvas::paint_backdrop(ctx, size.0, size.1);
        let props = BatteryPanelProps {
            devices: &self.devices,
            style: self.style,
        };
        let overlay = battery_panel(&self.theme, &self.icons, self.bounds(size), &props);
        paint_overlay(ctx, &overlay)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        match input {
            Input::Down { x, y } if contains(&bounds, x, y) => {
                self.style = match self.style {
                    BatteryPanelStyle::List => BatteryPanelStyle::Rings,
                    BatteryPanelStyle::Rings => BatteryPanelStyle::List,
                };
                Response {
                    redraw: true,
                    pointer: true,
                }
            }
            Input::Move { x, y } => Response {
                redraw: false,
                pointer: contains(&bounds, x, y),
            },
            _ => Response::default(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    run(BatteryDemo {
        icons: BatteryPanelIcons::new(&theme),
        theme,
        devices: vec![
            device("Portátil", BatteryKind::Computer, 82, true),
            device("Ratón", BatteryKind::Mouse, 64, false),
            device("Teclado", BatteryKind::Keyboard, 15, false),
            device("Auriculares", BatteryKind::Headset, 100, false),
        ],
        style: BatteryPanelStyle::List,
    })
}
