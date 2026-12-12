//! Demo de la ventana de ajustes: navegación, buscador, interruptores,
//! deslizadores, lista ordenable y casillas, todo en memoria.

use dokka_liquid::lens_panel;
use dokka_model::{DOCK_ICON_SCALE_RANGE, DOCK_MAGNIFICATION_RANGE, DockPosition};
use dokka_scene::Rect;
use dokka_settings_window::{
    Lens, Liquid, SegmentedGlide, SettingsControl, SettingsPage, SettingsValues, SettingsWindow,
    SettingsWindowProps, StorageItem, Swell, segmented_animate, segmented_position,
    settings_window, settings_window_size, switch_animate,
};
use dokka_slider::{slider_knob_bounds, slider_track_bounds, slider_value_at};
use dokka_theme::settings;
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_lifted, paint_scene, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const MARGIN: f32 = 24.0;
const MAX_CHARACTERS: usize = 24;
const ROW_HEIGHT: f32 = 44.0;
const WHEEL_STEP: f32 = 40.0;

#[derive(Clone, Copy)]
struct Segment {
    touch: Rect,
    count: usize,
    control: fn(usize) -> SettingsControl,
    glide: SegmentedGlide,
}

struct SettingsDemo {
    /// General con su cabecera grande, hasta que se cierre con la X.
    header: bool,
    theme: SiteTheme,
    values: SettingsValues,
    page: SettingsPage,
    back: Vec<SettingsPage>,
    forward: Vec<SettingsPage>,
    query: String,
    searching: bool,
    scroll: f32,
    hovered: Option<SettingsControl>,
    sliding: Option<SettingsControl>,
    swells: [Swell; 2],
    /// Segmentado en movimiento: su zona, cuántas opciones tiene y a qué ajusta.
    segment: Option<Segment>,
    /// Interruptores en movimiento.
    switches: Vec<(SettingsControl, Lens)>,
    last_frame: Option<f64>,
    nav: Liquid,
    date_press: Liquid,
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
                header: self.header,
                values: &self.values,
                query: &self.query,
                search_focused: self.searching,
                scroll: self.scroll,
                hovered: self.hovered,
                can_back: !self.back.is_empty(),
                can_forward: !self.forward.is_empty(),
                swells: self.swells,
                nav: self.nav,
                date_press: self.date_press,
            },
        )
    }

    /// Los tiradores abiertos en lente, encima de la ventana.
    fn paint_lenses(
        &self,
        ctx: &CanvasRenderingContext2d,
        window: &SettingsWindow,
    ) -> Result<(), JsValue> {
        let controls = [SettingsControl::IconScale, SettingsControl::Strength];
        let values = [
            (self.values.dock.icon_scale, DOCK_ICON_SCALE_RANGE),
            (
                self.values.dock.magnification_strength,
                DOCK_MAGNIFICATION_RANGE,
            ),
        ];
        for ((control, (value, (low, high))), swell) in
            controls.into_iter().zip(values).zip(self.swells)
        {
            if swell.lift() > 0.0
                && let Some(area) = window.bounds_of(control)
            {
                let track = slider_track_bounds(area);
                let rest = slider_knob_bounds(track, (value - low) / (high - low));
                let knob = self.theme.settings.switch_knob;
                let grown = (settings::SLIDER_LENS_WIDTH, settings::SLIDER_LENS_HEIGHT);
                let lens = lens_panel(rest, grown, swell.lift(), knob, knob);
                paint_lifted(ctx, &lens, swell.lift())?;
            }
        }
        Ok(())
    }

    /// Cómo está el interruptor de `control`, si es uno.
    fn is_on(&self, control: SettingsControl) -> Option<bool> {
        let values = &self.values;
        Some(match control {
            SettingsControl::Magnification => values.dock.magnification,
            SettingsControl::AutoHide => values.dock.auto_hide,
            SettingsControl::AnimateLaunch => values.dock.animate_launch,
            SettingsControl::Indicators => values.dock.show_indicators,
            SettingsControl::Previews => values.dock.previews,
            SettingsControl::MenubarSwitch(index) => values.menubar.get(index)?.1,
            SettingsControl::AutoTime => values.auto_time,
            SettingsControl::Hour24 => values.hour_24,
            SettingsControl::AutoZone => values.auto_zone,
            SettingsControl::AutoUpdate => values.auto_update,
            SettingsControl::TestVersions => values.test_versions,
            _ => return None,
        })
    }

    fn press_switch(&mut self, control: SettingsControl, on: bool) {
        self.switches.retain(|(known, _)| *known != control);
        let mut lens = Lens::at(on);
        lens.press();
        self.switches.push((control, lens));
    }

    fn release_switches(&mut self, window: &SettingsWindow) -> bool {
        let changed: Vec<_> = self
            .switches
            .iter_mut()
            .filter(|(_, lens)| lens.is_pressed())
            .map(|(control, lens)| (*control, lens.release()))
            .collect();
        for &(control, on) in &changed {
            if self.is_on(control) != Some(on) {
                self.click(control, 0.0, 0.0, window);
            }
        }
        !changed.is_empty()
    }

    /// Pulsa un segmentado: la lente va a la opción. `false` si no lo es.
    fn press_segment(&mut self, control: SettingsControl, x: f32, window: &SettingsWindow) -> bool {
        let (make, count, current): (fn(usize) -> SettingsControl, usize, usize) = match control {
            SettingsControl::Position(_) => (
                SettingsControl::Position,
                3,
                match self.values.dock.position {
                    DockPosition::Left => 0,
                    DockPosition::Bottom => 1,
                    DockPosition::Right => 2,
                },
            ),
            SettingsControl::BatteryStyle(_) => {
                (SettingsControl::BatteryStyle, 2, self.values.battery_style)
            }
            SettingsControl::WeekStart(_) => (
                SettingsControl::WeekStart,
                2,
                usize::from(self.values.monday),
            ),
            _ => return false,
        };
        let Some(first) = window.bounds_of(make(0)) else {
            return false;
        };
        let touch = Rect {
            width: first.width * count as f32,
            ..first
        };
        let mut glide = SegmentedGlide::at(current, count);
        glide.press(segmented_position(touch, count, x));
        self.segment = Some(Segment {
            touch,
            count,
            control: make,
            glide,
        });
        true
    }

    fn show(&mut self, page: SettingsPage) {
        self.segment = None;
        self.page = page;
        self.switches.clear();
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
        let fraction = slider_value_at(slider_track_bounds(area), x);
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
            SettingsControl::CloseHeader => self.header = false,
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
            SettingsControl::ClearSearch => {
                self.query.clear();
                self.searching = true;
            }
            SettingsControl::IconScale | SettingsControl::Strength => {
                self.sliding = Some(control);
                self.swells[usize::from(control == SettingsControl::Strength)].press();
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
            SettingsControl::DateField(field) => values.date_editor.select(field),
            SettingsControl::DateStep(step) => {
                if let Some(date) = &mut values.manual {
                    values.date_editor.press(date, step);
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
        if !self.searching
            && self.values.server_draft.is_none()
            && self.page == SettingsPage::DateTime
            && let Some(date) = &mut self.values.manual
        {
            return self.values.date_editor.key(date, key);
        }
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
            _ if key == "Escape" && !text.is_empty() => {
                text.clear();
                true
            }
            _ => false,
        }
    }
}

impl Demo for SettingsDemo {
    fn preferred_height(&self, width: f32) -> Option<f32> {
        Some((settings_window_size().height + MARGIN * 2.0) * Self::scale(width))
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32);
        self.last_frame = Some(now_ms);
        let [first, second] = &mut self.swells;
        let moved = first.tick(seconds);
        let mut moving = second.tick(seconds) || moved;
        moving |= self.nav.tick(seconds.min(0.05));
        moving |= self.date_press.tick(seconds.min(0.05));
        if let Some(date) = &mut self.values.manual {
            moving |= self.values.date_editor.tick(seconds.min(0.05), date);
            moving |= self.values.date_editor.held().is_some();
        }
        if let Some(segment) = &mut self.segment {
            moving |= segment.glide.tick(seconds.min(0.05));
        }
        self.switches.retain_mut(|(_, lens)| {
            let moved = lens.tick(seconds);
            moving |= moved;
            moved || lens.is_pressed()
        });
        moving
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.theme.sync();
        paint_backdrop(ctx, size.0, size.1);
        let k = f64::from(Self::scale(size.0));
        let window = self.window(size);
        ctx.save();
        ctx.scale(k, k)?;
        let mut scene = window.scene.clone();
        let lenses: Vec<_> = self
            .switches
            .iter()
            .filter_map(|(control, lens)| {
                let touch = window.bounds_of(*control)?;
                let knob = switch_animate(&self.theme, &mut scene.flat_panels, touch, lens)?;
                Some((knob, lens.lift()))
            })
            .collect();
        let pill = self.segment.and_then(|segment| {
            segmented_animate(
                &self.theme,
                &mut scene.flat_panels,
                segment.touch,
                segment.count,
                &segment.glide,
            )
            .map(|pill| (pill, segment.glide.lift()))
        });
        let painted = paint_scene(ctx, &scene)
            .and_then(|()| self.paint_lenses(ctx, &window))
            .and_then(|()| {
                lenses
                    .iter()
                    .chain(pill.iter())
                    .try_for_each(|(knob, lift)| paint_lifted(ctx, knob, *lift))
            });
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
                let before_nav = self.nav;
                self.nav.hover(matches!(
                    self.hovered,
                    Some(SettingsControl::Back | SettingsControl::Forward)
                ));
                self.nav.drag(x, y);
                redraw |= before_nav != self.nav;
                if let Some(control) = self.sliding
                    && let Some(area) = window.bounds_of(control)
                {
                    self.slide(area, x);
                    redraw = true;
                }
                if let Some(segment) = &mut self.segment
                    && segment.glide.is_pressed()
                {
                    let at = segmented_position(segment.touch, segment.count, x);
                    segment.glide.drag(at);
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
                    if matches!(control, SettingsControl::Back | SettingsControl::Forward) {
                        self.nav.press(x, y);
                    }
                    if matches!(control, SettingsControl::DateStep(_)) {
                        self.date_press.press(x, y);
                    }
                    match self.is_on(control) {
                        Some(on) => self.press_switch(control, on),
                        None => {
                            if !self.press_segment(control, x, &window) {
                                self.click(control, x, y, &window);
                            }
                        }
                    }
                }
                redraw = true;
            }
            Input::Up { .. } | Input::Leave => {
                redraw = self.sliding.take().is_some() || self.values.drag.is_some();
                self.swells.iter_mut().for_each(Swell::release);
                self.nav.cancel();
                self.date_press.cancel();
                self.values.date_editor.release();
                redraw |= self.release_switches(&window);
                if let Some(segment) = &mut self.segment
                    && segment.glide.is_pressed()
                {
                    let chosen = (segment.control)(segment.glide.release());
                    self.click(chosen, 0.0, 0.0, &window);
                    redraw = true;
                }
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
        header: true,
        theme: SiteTheme::new(),
        values: sample(),
        page: SettingsPage::General,
        back: Vec::new(),
        forward: Vec::new(),
        query: String::new(),
        searching: false,
        scroll: 0.0,
        hovered: None,
        sliding: None,
        swells: Default::default(),
        switches: Vec::new(),
        segment: None,
        last_frame: None,
        nav: Liquid::default(),
        date_press: Liquid::default(),
    })
}
