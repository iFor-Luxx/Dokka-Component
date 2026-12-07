//! Demo de la ventana de ajustes: navegación, buscador, interruptores,
//! deslizadores, lista ordenable y casillas, todo en memoria.

use dokka_model::{DOCK_ICON_SCALE_RANGE, DOCK_MAGNIFICATION_RANGE, DockPosition};
use dokka_scene::Rect;
use dokka_settings_window::{
    SettingsControl, SettingsPage, SettingsValues, SettingsWindow, SettingsWindowProps,
    StorageItem, settings_window, settings_window_size,
};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_scene, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const MARGIN: f32 = 24.0;
const MAX_CHARACTERS: usize = 24;
const ROW_HEIGHT: f32 = 44.0;
const WHEEL_STEP: f32 = 40.0;

struct SettingsDemo {
    theme: Theme,
    values: SettingsValues,
    page: SettingsPage,
    back: Vec<SettingsPage>,
    forward: Vec<SettingsPage>,
    query: String,
    searching: bool,
    scroll: f32,
    hovered: Option<SettingsControl>,
    sliding: Option<SettingsControl>,
}

impl SettingsDemo {
    fn scale(width: f32) -> f32 {
        (width / (settings_window_size().width + MARGIN * 2.0)).min(1.0)
    }

    fn window(&self, size: (f32, f32)) -> SettingsWindow {
        let k = Self::scale(size.0);
        let left = (size.0 / k - settings_window_size().width) / 2.0;
        settings_window(
            &self.theme,
            left,
            MARGIN,
            &SettingsWindowProps {
                app_name: "Mi app",
                page: self.page,
                values: &self.values,
                query: &self.query,
                search_focused: self.searching,
                scroll: self.scroll,
                hovered: self.hovered,
                can_back: !self.back.is_empty(),
                can_forward: !self.forward.is_empty(),
            },
        )
    }

    fn show(&mut self, page: SettingsPage) {
        self.page = page;
        self.scroll = 0.0;
        self.hovered = None;
        self.values.zone_open = false;
    }

    fn open(&mut self, page: SettingsPage) {
        if page != self.page {
            self.back.push(self.page);
            self.forward.clear();
            self.show(page);
        }
    }

    /// Mueve el deslizador que se arrastra según la posición del cursor.
    fn slide(&mut self, area: Rect, x: f32) {
        let fraction = ((x - area.x) / area.width).clamp(0.0, 1.0);
        let within = |(low, high): (f32, f32)| low + (high - low) * fraction;
        match self.sliding {
            Some(SettingsControl::IconScale) => {
                self.values.dock.icon_scale = within(DOCK_ICON_SCALE_RANGE);
            }
            Some(SettingsControl::Strength) => {
                self.values.dock.magnification_strength = within(DOCK_MAGNIFICATION_RANGE);
            }
            _ => {}
        }
    }

    fn click(&mut self, control: SettingsControl, x: f32, y: f32, window: &SettingsWindow) {
        let values = &mut self.values;
        match control {
            SettingsControl::Section(section) => self.open(SettingsPage::from_section(section)),
            SettingsControl::Open(page) => self.open(page),
            SettingsControl::Back => {
                if let Some(page) = self.back.pop() {
                    self.forward.push(self.page);
                    self.show(page);
                }
            }
            SettingsControl::Forward => {
                if let Some(page) = self.forward.pop() {
                    self.back.push(self.page);
                    self.show(page);
                }
            }
            SettingsControl::Search => self.searching = true,
            SettingsControl::IconScale | SettingsControl::Strength => {
                self.sliding = Some(control);
                if let Some(area) = window.bounds_of(control) {
                    self.slide(area, x);
                }
            }
            SettingsControl::Magnification => values.dock.magnification ^= true,
            SettingsControl::AutoHide => values.dock.auto_hide ^= true,
            SettingsControl::AnimateLaunch => values.dock.animate_launch ^= true,
            SettingsControl::Indicators => values.dock.show_indicators ^= true,
            SettingsControl::Previews => values.dock.previews ^= true,
            SettingsControl::Position(index) => {
                values.dock.position = match index {
                    0 => DockPosition::Left,
                    1 => DockPosition::Bottom,
                    _ => DockPosition::Right,
                };
            }
            SettingsControl::MenubarRow(index) => values.drag = Some((index, y)),
            SettingsControl::MenubarSwitch(index) => {
                if let Some((_, on)) = values.menubar.get_mut(index) {
                    *on = !*on;
                }
            }
            SettingsControl::BatteryStyle(index) => values.battery_style = index,
            SettingsControl::AutoTime => {
                values.auto_time ^= true;
                values.manual = None;
            }
            SettingsControl::EditServer => values.server_draft = Some(values.server.clone()),
            SettingsControl::ApplyServer => {
                if let Some(draft) = values.server_draft.take() {
                    values.server = draft;
                }
            }
            SettingsControl::CancelServer => values.server_draft = None,
            SettingsControl::EditDate => values.manual = Some([7, 12, 26, 9, 30]),
            SettingsControl::DateStep(field, step) => {
                if let Some(date) = &mut values.manual
                    && let Some(value) = date.get_mut(field)
                {
                    *value = value.saturating_add_signed(i16::from(step));
                }
            }
            SettingsControl::Hour24 => values.hour_24 ^= true,
            SettingsControl::AutoZone => values.auto_zone ^= true,
            SettingsControl::ZoneList => values.zone_open ^= true,
            SettingsControl::Zone(index) => {
                values.zone = index;
                values.zone_open = false;
            }
            SettingsControl::WeekStart(index) => values.monday = index == 1,
            SettingsControl::AutoUpdate => values.auto_update ^= true,
            SettingsControl::TestVersions => values.test_versions ^= true,
            SettingsControl::CheckUpdates => {
                values.new_version ^= true;
                values.update_status = if values.new_version {
                    "Hay una versión nueva: 1.1.0".to_owned()
                } else {
                    "Al día".to_owned()
                };
            }
            // Abren cosas del sistema: en una demo no hacen nada.
            SettingsControl::Traffic(_)
            | SettingsControl::LanguageSettings
            | SettingsControl::DateSettings
            | SettingsControl::DisplaySettings
            | SettingsControl::StorageSettings
            | SettingsControl::SystemReport
            | SettingsControl::EmptyTrash
            | SettingsControl::ViewUpdate
            | SettingsControl::Uninstall => {}
        }
    }

    /// Deja la fila arrastrada donde está el cursor.
    fn drop_row(&mut self, window: &SettingsWindow) {
        let first = window.bounds_of(SettingsControl::MenubarRow(0));
        if let Some((index, y)) = self.values.drag.take()
            && let Some(first) = first
            && index < self.values.menubar.len()
        {
            let last = self.values.menubar.len() - 1;
            let target = (((y - first.y) / ROW_HEIGHT).max(0.0) as usize).min(last);
            let row = self.values.menubar.remove(index);
            self.values.menubar.insert(target, row);
        }
    }

    fn key(&mut self, key: &str) -> bool {
        let text = match &mut self.values.server_draft {
            Some(draft) if !self.searching => draft,
            _ if self.searching => &mut self.query,
            _ => return false,
        };
        let mut chars = key.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if !c.is_control() && text.chars().count() < MAX_CHARACTERS => {
                text.push(c);
                true
            }
            _ if key == "Backspace" => text.pop().is_some(),
            _ => false,
        }
    }
}

impl Demo for SettingsDemo {
    fn preferred_height(&self, width: f32) -> Option<f32> {
        Some((settings_window_size().height + MARGIN * 2.0) * Self::scale(width))
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let k = f64::from(Self::scale(size.0));
        let window = self.window(size);
        ctx.save();
        ctx.scale(k, k)?;
        let painted = paint_scene(ctx, &window.scene);
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let k = Self::scale(size.0);
        let window = self.window(size);
        let before = self.hovered;
        let mut redraw = false;
        match input {
            Input::Move { x, y } => {
                let (x, y) = (x / k, y / k);
                self.hovered = window.hit(x, y);
                if let Some(control) = self.sliding
                    && let Some(area) = window.bounds_of(control)
                {
                    self.slide(area, x);
                    redraw = true;
                }
                if let Some((_, pointer)) = &mut self.values.drag {
                    *pointer = y;
                    redraw = true;
                }
            }
            Input::Down { x, y } => {
                let (x, y) = (x / k, y / k);
                self.searching = false;
                if let Some(control) = window.hit(x, y) {
                    self.click(control, x, y, &window);
                }
                redraw = true;
            }
            Input::Up { .. } | Input::Leave => {
                redraw = self.sliding.take().is_some() || self.values.drag.is_some();
                self.drop_row(&window);
                if matches!(input, Input::Leave) {
                    self.hovered = None;
                }
            }
            Input::Wheel { delta, .. } => {
                let next =
                    (self.scroll + delta.signum() * WHEEL_STEP).clamp(0.0, window.max_scroll);
                redraw = next != self.scroll;
                self.scroll = next;
            }
            Input::Key { key } => redraw = self.key(&key),
        }
        Response {
            redraw: redraw || before != self.hovered,
            pointer: self.hovered.is_some(),
        }
    }

    fn set_variant(&mut self, id: &str) -> bool {
        let page = match id {
            "general" => SettingsPage::General,
            "dock" => SettingsPage::Dock,
            "barra" => SettingsPage::Menubar,
            "acerca" => SettingsPage::About,
            "actualizacion" => SettingsPage::Update,
            "almacenamiento" => SettingsPage::Storage,
            "fecha" => SettingsPage::DateTime,
            "idioma" => SettingsPage::Language,
            _ => return false,
        };
        self.back.clear();
        self.forward.clear();
        self.show(page);
        true
    }
}

fn sample() -> SettingsValues {
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    let storage = [
        ("Aplicaciones", "64,2 GB", 0.125),
        ("Documentos", "21,7 GB", 0.042),
        ("Imágenes", "38,5 GB", 0.075),
        ("Música", "9,1 GB", 0.018),
        ("Vídeos", "47,8 GB", 0.093),
        ("Descargas", "12,4 GB", 0.024),
        ("Papelera", "1,3 GB", 0.003),
        ("Sistema", "29,6 GB", 0.058),
        ("Otros", "8,0 GB", 0.016),
    ];
    SettingsValues {
        menubar: [
            "Batería",
            "Volumen",
            "Red",
            "Música",
            "Idioma",
            "Buscar",
            "Centro de control",
        ]
        .into_iter()
        .map(|name| (name.to_owned(), name != "Música"))
        .collect(),
        auto_time: true,
        hour_24: true,
        server: "time.windows.com".to_owned(),
        now: "Lunes, 7 de diciembre de 2026, 09:30".to_owned(),
        zones: [
            "(UTC-06:00) Ciudad de México",
            "(UTC-05:00) Bogotá, Lima",
            "(UTC-03:00) Buenos Aires",
            "(UTC+00:00) Londres",
            "(UTC+01:00) Madrid",
        ]
        .map(str::to_owned)
        .to_vec(),
        zone: 1,
        languages: ["Español (Colombia)", "English (United States)"]
            .map(str::to_owned)
            .to_vec(),
        language_example: "lunes, 7 de diciembre de 2026 · 7/12/2026 · 1.234.567,89".to_owned(),
        formats: vec![
            pair("Región", "Colombia"),
            pair("Calendario", "Gregoriano"),
            pair("Temperatura", "Celsius"),
            pair("Sistema de medida", "Métrico"),
            pair("Formato de fecha", "d/M/yyyy"),
            pair("Formato de número", "1.234.567,89"),
        ],
        monday: true,
        drive: "Disco del sistema (C:)".to_owned(),
        drive_total: "512 GB".to_owned(),
        storage_summary: "232,6 GB usados de 512 GB".to_owned(),
        other_disks: vec![pair("Disco local (D:)", "610 GB libres de 931 GB")],
        storage: storage
            .into_iter()
            .map(|(name, size, fraction)| StorageItem {
                name: name.to_owned(),
                size: size.to_owned(),
                fraction,
            })
            .collect(),
        device: "Equipo de trabajo".to_owned(),
        portable: true,
        specs: vec![
            pair("Nombre", "PORTATIL-01"),
            pair("Procesador", "8 núcleos"),
            pair("Gráfica", "Integrada"),
            pair("Memoria", "16 GB"),
            pair("Número de serie", "No disponible"),
        ],
        os_name: "Windows 11".to_owned(),
        os_version: "Versión de muestra".to_owned(),
        display_name: "Pantalla integrada".to_owned(),
        resolution: "1920 × 1080".to_owned(),
        disk_free: "279,4 GB libres de 512 GB (C:)".to_owned(),
        version: "1.0.0".to_owned(),
        update_status: "Al día".to_owned(),
        auto_update: true,
        can_uninstall: true,
        ..SettingsValues::default()
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(SettingsDemo {
        theme: dokka_theme::light(),
        values: sample(),
        page: SettingsPage::General,
        back: Vec::new(),
        forward: Vec::new(),
        query: String::new(),
        searching: false,
        scroll: 0.0,
        hovered: None,
        sliding: None,
    })
}
