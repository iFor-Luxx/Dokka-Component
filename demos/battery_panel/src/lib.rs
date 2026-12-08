//! Demo del panel de batería: el sitio alterna entre lista y anillos; los
//! modos de energía, las apps y los ajustes se pulsan.

mod glass;

use dokka_battery_panel::{
    BatteryHit, BatteryPanelIcons, BatteryPanelProps, EnergyApp, EnergyMode, battery_hit,
    battery_next, battery_panel, battery_panel_size,
};
use dokka_liquid::Glide;
use dokka_model::{BatteryKind, BatteryPanelStyle, DeviceBattery};
use dokka_scene::{Bitmap, Rect, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, load_bitmap, paint_text, paint_wallpaper, run, site_is_dark,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Alto del marco: cabe el menú en lista con su aviso.
const FRAME_HEIGHT: f32 = 500.0;
const NOTICE_SECONDS: f32 = 1.6;
const NOTICE_GAP: f32 = 22.0;

/// El icono de la app, que llega más tarde.
type Loaded = Rc<RefCell<Option<Arc<Bitmap>>>>;

struct BatteryDemo {
    theme: Theme,
    icons: BatteryPanelIcons,
    dark: bool,
    devices: Vec<DeviceBattery>,
    apps: Vec<EnergyApp>,
    loaded: Loaded,
    style: BatteryPanelStyle,
    mode: EnergyMode,
    highlighted: Option<BatteryHit>,
    height: Glide,
    notice: Option<(String, f32)>,
    last_frame: Option<f64>,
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
    fn props(&self) -> BatteryPanelProps<'_> {
        BatteryPanelProps {
            devices: &self.devices,
            style: self.style,
            plugged: true,
            minutes_to_full: Some(70),
            mode: self.mode,
            apps: &self.apps,
            highlighted: self.highlighted,
        }
    }

    /// Centrado según el alto que lleva en este momento.
    fn bounds(&self, size: (f32, f32)) -> Rect {
        let wanted = battery_panel_size(&self.props());
        Rect {
            x: ((size.0 - wanted.width) / 2.0).round(),
            y: ((size.1 - self.height.value()) / 2.0).round(),
            width: wanted.width,
            height: wanted.height,
        }
    }

    fn choose(&mut self, hit: BatteryHit) {
        let message = match hit {
            BatteryHit::Mode(mode) => {
                self.mode = mode;
                return;
            }
            BatteryHit::App(index) => match self.apps.get(index) {
                Some(app) => format!("Abriendo {}…", app.name),
                None => return,
            },
            BatteryHit::Settings => "Abriendo Ajustes de Batería…".to_owned(),
        };
        self.notice = Some((message, NOTICE_SECONDS));
        self.last_frame = None;
    }
}

impl Demo for BatteryDemo {
    fn panel(&self, size: (f32, f32)) -> Option<dokka_scene::Rect> {
        Some(dokka_scene::Rect {
            height: self.height.value(),
            ..self.bounds(size)
        })
    }

    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(FRAME_HEIGHT)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        if site_is_dark() != self.dark {
            self.dark = site_is_dark();
            self.theme = glass::theme(self.dark);
            self.icons = BatteryPanelIcons::new(&self.theme);
        }
        paint_wallpaper(ctx, size.0, size.1, self.dark)?;
        let bounds = self.bounds(size);
        let overlay = battery_panel(&self.theme, &self.icons, bounds, &self.props());
        glass::paint(ctx, overlay, self.height.value())?;
        let Some((message, _)) = &self.notice else {
            return Ok(());
        };
        paint_text(
            ctx,
            &Text {
                x: size.0 / 2.0,
                center_y: bounds.y + self.height.value() + NOTICE_GAP,
                content: message.clone(),
                size: 13.0,
                is_bold: false,
                color: self.theme.tray.text,
                align: TextAlign::Center,
            },
        )
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.style = match id {
            "anillos" => BatteryPanelStyle::Rings,
            "lista" => BatteryPanelStyle::List,
            _ => return false,
        };
        self.highlighted = None;
        let height = battery_panel_size(&self.props()).height;
        self.height.set_target(height);
        self.last_frame = None;
        true
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        self.last_frame = Some(now_ms);
        let mut waiting = false;
        if let Some(app) = self.apps.first_mut()
            && app.icon.is_none()
        {
            app.icon = self.loaded.borrow().clone();
            waiting = true;
        }
        if let Some((_, left)) = &mut self.notice {
            *left -= seconds;
            waiting = true;
            if *left <= 0.0 {
                self.notice = None;
            }
        }
        self.height.tick(seconds) || waiting
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.bounds(size);
        let redraw = Response {
            redraw: true,
            pointer: true,
        };
        match input {
            Input::Move { x, y } => {
                let hit = battery_hit(bounds, x, y, &self.props());
                let changed = hit != self.highlighted;
                self.highlighted = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some(),
                }
            }
            Input::Down { x, y } => match battery_hit(bounds, x, y, &self.props()) {
                Some(hit) => {
                    self.choose(hit);
                    redraw
                }
                None => Response::default(),
            },
            Input::Leave => Response {
                redraw: self.highlighted.take().is_some(),
                pointer: false,
            },
            Input::Key { key } => {
                match (key.as_str(), self.highlighted) {
                    ("ArrowDown", current) => {
                        self.highlighted = battery_next(bounds, &self.props(), current, 1);
                    }
                    ("ArrowUp", current) => {
                        self.highlighted = battery_next(bounds, &self.props(), current, -1);
                    }
                    ("Enter" | " ", Some(hit)) => self.choose(hit),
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
    let loaded: Loaded = Rc::new(RefCell::new(None));
    let slot = Rc::clone(&loaded);
    load_bitmap("../iconos/google-chrome.svg", 128, move |bitmap| {
        *slot.borrow_mut() = Some(bitmap);
    })?;
    let dark = site_is_dark();
    let theme = glass::theme(dark);
    let mut keyboard = device("Teclado", BatteryKind::Keyboard, 15, false);
    keyboard.stale_minutes = Some(12);
    let mut demo = BatteryDemo {
        icons: BatteryPanelIcons::new(&theme),
        theme,
        dark,
        devices: vec![
            device("Portátil", BatteryKind::Computer, 82, true),
            device("Ratón", BatteryKind::Mouse, 64, false),
            keyboard,
            device("Auriculares", BatteryKind::Headset, 100, false),
        ],
        apps: vec![EnergyApp {
            name: "Google Chrome".to_owned(),
            icon: None,
        }],
        loaded,
        style: BatteryPanelStyle::List,
        mode: EnergyMode::Automatic,
        highlighted: None,
        height: Glide::at(0.0),
        notice: None,
        last_frame: None,
    };
    demo.height = Glide::at(battery_panel_size(&demo.props()).height);
    Ok(demo)
}

#[cfg_attr(not(feature = "embedded"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    run(demo()?)
}
