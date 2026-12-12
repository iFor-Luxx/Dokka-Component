use std::sync::Arc;

use dokka_scene::{
    Color, Divider, Dot, Drawing, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Text,
    TextAlign,
};
use dokka_switch::{Lens, SwitchProps, switch_animate, switch_panels};
use dokka_theme::{Theme, tray_glass};

use crate::icons::{ALERT, CABLE, LINK, OFFLINE, VPN, WIFI};
use crate::layout::{CIRCLE, CIRCLE_GAP, NETWORK_PANEL_RADIUS, SIDE, network_switch_touch, placed};
use crate::rows::Row;
use crate::{Hotspot, Network, NetworkIcons, NetworkPanelData};

const TITLE_SIZE: f32 = 14.0;
const SECTION_SIZE: f32 = 12.5;
const ROW_SIZE: f32 = 14.0;
const CIRCLE_ICON: f32 = 15.0;
/// Separación del centro de la fila a cada línea cuando lleva nota.
const NOTE_LINE: f32 = 8.0;
const LOCK_SIDE: f32 = 12.5;
/// Margen y radio del resaltado de una fila.
const HIGHLIGHT_MARGIN: f32 = 6.0;
const HIGHLIGHT_RADIUS: f32 = 10.0;
const MAX_CHARACTERS: usize = 28;

/// El interruptor del menú es azul, como el de la barra de macOS.
fn blue_switch(theme: &Theme) -> Theme {
    let mut theme = theme.clone();
    theme.settings.switch_on = theme.settings.selection;
    theme
}

/// Mueve el interruptor de un menú ya dibujado según su lente. Devuelve el
/// tirador abierto, para pintarlo encima de todo.
pub fn network_animate_switch(
    theme: &Theme,
    overlay: &mut Overlay,
    bounds: Rect,
    lens: &Lens,
) -> Option<Panel> {
    switch_animate(
        &blue_switch(theme),
        &mut overlay.flat_panels,
        network_switch_touch(bounds),
        lens,
    )
}

/// El menú entero sobre un solo cristal.
pub fn network_panel(
    theme: &Theme,
    icons: &NetworkIcons,
    bounds: Rect,
    data: &NetworkPanelData,
) -> Overlay {
    let mut menu = Menu {
        theme,
        icons,
        data,
        flat: Vec::new(),
        dividers: Vec::new(),
        dots: Vec::new(),
        texts: Vec::new(),
        drawings: Vec::new(),
    };
    let mut highlight = None;
    for (row, area) in placed(bounds, data) {
        if row.hit().is_some() && row.hit() == data.highlighted {
            highlight = Some(menu.highlight(area));
        }
        menu.row(row, area);
    }
    if !data.is_wired() {
        let props = SwitchProps { on: data.wifi_on };
        let touch = network_switch_touch(bounds);
        menu.flat
            .extend(switch_panels(&blue_switch(theme), touch, &props));
    }
    Overlay {
        panel: Panel {
            bounds,
            corner_radius: NETWORK_PANEL_RADIUS.min(bounds.height / 2.0),
            border_width: 1.0,
            tint: theme.tray.panel,
            border: theme.tray.panel_border,
        },
        tiles: Vec::new(),
        panel_shadow: Some(dokka_scene::DROP_SHADOW),
        tile_shadow: None,
        lift_shadow: None,
        glass: Some(dokka_glass::presets::DROP),
        tile_glass: None,
        pill: None,
        highlight,
        flat_panels: menu.flat,
        dividers: menu.dividers,
        cursors: Vec::new(),
        dots: menu.dots,
        pointer: None,
        texts: menu.texts,
        icons: menu.drawings,
        thumbnails: Vec::new(),
        controls: None,
        owners: PieceOwners::default(),
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
        liquid: Vec::new(),
        fused: Vec::new(),
        content_clip: None,
    }
}

struct Menu<'a> {
    theme: &'a Theme,
    icons: &'a NetworkIcons,
    data: &'a NetworkPanelData<'a>,
    flat: Vec<Panel>,
    dividers: Vec<Divider>,
    dots: Vec<Dot>,
    texts: Vec<Text>,
    drawings: Vec<Icon>,
}

impl Menu<'_> {
    fn highlight(&self, area: Rect) -> Panel {
        Panel {
            bounds: Rect {
                x: area.x + HIGHLIGHT_MARGIN,
                width: area.width - HIGHLIGHT_MARGIN * 2.0,
                ..area
            },
            corner_radius: HIGHLIGHT_RADIUS,
            border_width: 0.0,
            tint: self.theme.tray.hover,
            border: self.theme.tray.hover,
        }
    }

    fn row(&mut self, row: Row, area: Rect) {
        let (left, right) = (area.x + SIDE, area.x + area.width - SIDE);
        let middle = area.y + area.height / 2.0;
        let (strong, soft) = (self.theme.tray.text, self.theme.tray.secondary);
        let data = self.data;
        let stranded = row.is_stranded(data);
        let note = stranded.then_some("Sin conexión a internet");
        match row {
            Row::Header => {
                let title = if data.is_wired() { "Ethernet" } else { "Wi-Fi" };
                self.text(left, middle, title, TITLE_SIZE, true, strong);
            }
            Row::Line => self.dividers.push(Divider {
                bounds: Rect {
                    x: left,
                    y: middle,
                    width: right - left,
                    height: tray_glass::SEPARATOR_HEIGHT,
                },
                color: self.theme.tray.separator,
            }),
            Row::Title(title) => self.text(left, middle, title, SECTION_SIZE, true, soft),
            Row::Hotspot => {
                if let Some(hotspot) = data.hotspot {
                    let connected = hotspot.name == data.name;
                    self.entry(area, hotspot.name, LINK, connected, note);
                    self.phone(right, middle, &hotspot);
                }
            }
            Row::Known(index) => self.network(area, data.known.get(index), note),
            Row::Other(index) => self.network(area, data.others.get(index), note),
            Row::OtherToggle => {
                self.text(left, middle, "Otras redes", SECTION_SIZE, true, soft);
                let drawing = if data.expanded {
                    &self.icons.chevron_down
                } else {
                    &self.icons.chevron
                };
                let drawing = Arc::clone(drawing);
                self.drawing(right - LOCK_SIDE, middle, LOCK_SIDE, drawing);
            }
            Row::Cable => {
                let name = if data.name.is_empty() {
                    "Cable"
                } else {
                    data.name
                };
                self.entry(area, name, CABLE, true, note);
            }
            Row::Vpn => {
                if let Some(name) = data.vpn_name() {
                    self.entry(area, name, VPN, true, None);
                }
            }
            Row::Empty => {
                let note = Some("No hay redes disponibles");
                self.entry(area, "Sin conexión", OFFLINE, false, note);
            }
            Row::Settings => {
                let label = if data.is_wired() {
                    "Ajustes de red…"
                } else {
                    "Ajustes de Wi-Fi…"
                };
                self.text(left, middle, label, ROW_SIZE, false, strong);
            }
        }
    }

    /// Círculo con su dibujo y el nombre al lado, con una nota debajo si la
    /// hay. Una conexión con nota cambia su dibujo por un signo de aviso.
    fn entry(&mut self, area: Rect, name: &str, icon: usize, connected: bool, note: Option<&str>) {
        let (x, middle) = (area.x + SIDE, area.y + area.height / 2.0);
        let (fill, set) = if connected {
            (self.theme.settings.selection, &self.icons.active)
        } else {
            let faint = Color {
                alpha: 28,
                ..self.theme.tray.text
            };
            (faint, &self.icons.idle)
        };
        let icon = if connected && note.is_some() {
            ALERT
        } else {
            icon
        };
        let drawing = Arc::clone(&set[icon]);
        self.dots.push(Dot {
            x,
            y: middle - CIRCLE / 2.0,
            diameter: CIRCLE,
            color: fill,
        });
        self.drawing(
            x + (CIRCLE - CIRCLE_ICON) / 2.0,
            middle,
            CIRCLE_ICON,
            drawing,
        );
        let (strong, soft) = (self.theme.tray.text, self.theme.tray.secondary);
        let label = x + CIRCLE + CIRCLE_GAP;
        let above = if note.is_some() { NOTE_LINE } else { 0.0 };
        self.text(label, middle - above, &short(name), ROW_SIZE, false, strong);
        if let Some(note) = note {
            self.text(label, middle + above, note, SECTION_SIZE, false, soft);
        }
    }

    fn network(&mut self, area: Rect, network: Option<&Network>, note: Option<&str>) {
        let Some(network) = network else {
            return;
        };
        let connected = network.name == self.data.name;
        self.entry(area, network.name, WIFI, connected, note);
        let (right, middle) = (area.x + area.width - SIDE, area.y + area.height / 2.0);
        if network.secure {
            let lock = Arc::clone(&self.icons.lock);
            self.drawing(right - LOCK_SIDE, middle, LOCK_SIDE, lock);
        }
    }

    /// Batería, tecnología y cobertura del teléfono, pegadas a la derecha.
    fn phone(&mut self, right: f32, middle: f32, hotspot: &Hotspot) {
        let color = self.theme.tray.secondary;
        let faint = Color { alpha: 60, ..color };
        let clear = Color { alpha: 0, ..color };
        let block = |x, y, width, height, radius, tint| Panel {
            bounds: Rect {
                x,
                y,
                width,
                height,
            },
            corner_radius: radius,
            border_width: 0.0,
            tint,
            border: tint,
        };
        let battery = right - 22.0;
        self.flat.push(Panel {
            border_width: 1.0,
            border: color,
            ..block(battery, middle - 5.5, 20.0, 11.0, 3.5, clear)
        });
        let charge = 16.0 * hotspot.battery.clamp(0.0, 1.0);
        self.flat
            .push(block(battery + 2.0, middle - 3.5, charge, 7.0, 1.5, color));
        self.flat
            .push(block(right - 1.5, middle - 2.0, 1.5, 4.0, 0.75, color));
        let label = battery - 6.0;
        self.texts.push(Text {
            x: label,
            center_y: middle,
            content: hotspot.technology.to_owned(),
            size: SECTION_SIZE,
            is_bold: false,
            color,
            align: TextAlign::Right,
        });
        let bars = label - 42.0;
        for bar in 0..4_u8 {
            let height = 4.0 + 2.5 * f32::from(bar);
            let tint = if bar < hotspot.signal { color } else { faint };
            let x = bars + 5.0 * f32::from(bar);
            self.flat
                .push(block(x, middle + 5.5 - height, 3.0, height, 1.0, tint));
        }
    }

    fn text(&mut self, x: f32, middle: f32, content: &str, size: f32, bold: bool, color: Color) {
        self.texts.push(Text {
            x,
            center_y: middle,
            content: content.to_owned(),
            size,
            is_bold: bold,
            color,
            align: TextAlign::Left,
        });
    }

    fn drawing(&mut self, x: f32, middle: f32, side: f32, drawing: Arc<Drawing>) {
        self.drawings.push(Icon {
            x,
            y: middle - side / 2.0,
            side,
            image: Some(IconImage::Drawing(drawing)),
            placeholder: self.theme.tray.panel,
            placeholder_radius: 0.0,
        });
    }
}

fn short(name: &str) -> String {
    if name.chars().count() <= MAX_CHARACTERS {
        return name.to_owned();
    }
    let kept: String = name.chars().take(MAX_CHARACTERS - 1).collect();
    format!("{}…", kept.trim_end())
}
