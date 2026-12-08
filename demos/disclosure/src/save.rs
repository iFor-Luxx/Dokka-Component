//! El botón: el diálogo Guardar, que se amplía para elegir la carpeta.

use dokka_disclosure::{BUTTON_SIDE, Glide, Liquid, disclosure_button};
use dokka_scene::{Color, Rect, Shadow, TextAlign};
use dokka_text_field::{TextEdit, TextFieldProps, text_field};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Input, Response, clip_rounded, contains, paint_drop, paint_icon, paint_panel, paint_shadow,
    paint_text, text_width,
};
use lucide_icons::Icon as Lucide;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::draw::{FULL, capsule, fill, frame, glyph, text};

const SMALL: (f32, f32) = (430.0, 206.0);
const LARGE: (f32, f32) = (620.0, 430.0);
const PLACES: [(Lucide, &str); 5] = [
    (Lucide::Monitor, "Escritorio"),
    (Lucide::FileText, "Documentos"),
    (Lucide::Download, "Descargas"),
    (Lucide::Image, "Imágenes"),
    (Lucide::Cloud, "Mi nube"),
];
const FOLDERS: [&str; 5] = ["Proyectos", "Facturas", "Diseño", "Recibos", "Archivo"];
const ROW: f32 = 30.0;

pub(crate) struct Save {
    open: bool,
    shown: Glide,
    liquid: Liquid,
    name: TextEdit,
    typing: bool,
    place: usize,
    folder: usize,
}

impl Default for Save {
    fn default() -> Self {
        Self {
            open: false,
            shown: Glide::at(0.0),
            liquid: Liquid::default(),
            name: TextEdit::new("Sin título"),
            typing: false,
            place: 1,
            folder: 0,
        }
    }
}

/// Dónde está cada cosa con la ventana abierta en `open`.
struct Layout {
    window: Rect,
    name: Rect,
    popup: Rect,
    button: Rect,
    browser: Rect,
    cancel: Rect,
    save: Rect,
}

fn layout(size: (f32, f32), open: f32) -> Layout {
    let mix = |a: f32, b: f32| a + (b - a) * open;
    let width = mix(SMALL.0, LARGE.0).min(size.0 - 16.0);
    let height = mix(SMALL.1, LARGE.1);
    let window = Rect {
        x: ((size.0 - width) / 2.0).round(),
        y: ((size.1 - height) / 2.0).round(),
        width,
        height,
    };
    let column = window.x + window.width / 2.0 - 100.0;
    let name = Rect {
        x: column,
        y: window.y + 64.0,
        width: 250.0,
        height: 28.0,
    };
    let popup = Rect {
        y: name.y + 40.0,
        width: 250.0 - BUTTON_SIDE - 10.0,
        ..name
    };
    let button = Rect {
        x: popup.x + popup.width + 10.0,
        y: popup.y + 1.0,
        width: BUTTON_SIDE,
        height: BUTTON_SIDE,
    };
    let bottom = window.y + window.height - 46.0;
    let action = |right: f32| Rect {
        x: window.x + window.width - right - 92.0,
        y: bottom,
        width: 92.0,
        height: 28.0,
    };
    Layout {
        window,
        name,
        popup,
        button,
        browser: Rect {
            x: window.x + 12.0,
            y: popup.y + 44.0,
            width: window.width - 24.0,
            height: (bottom - popup.y - 58.0).max(0.0),
        },
        cancel: action(118.0),
        save: action(18.0),
    }
}

fn place_row(browser: Rect, row: usize) -> Rect {
    Rect {
        x: browser.x + 8.0,
        y: browser.y + 8.0 + ROW * row as f32,
        width: 144.0,
        height: ROW,
    }
}

fn folder_row(browser: Rect, row: usize) -> Rect {
    Rect {
        x: browser.x + 168.0,
        y: browser.y + 8.0 + ROW * row as f32,
        width: (browser.width - 176.0).max(0.0),
        height: ROW,
    }
}

impl Save {
    fn progress(&self) -> f32 {
        (self.shown.value() / FULL).clamp(0.0, 1.0)
    }

    fn toggle(&mut self) {
        self.open = !self.open;
        self.shown.set_target(if self.open { FULL } else { 0.0 });
    }

    pub(crate) fn tick(&mut self, seconds: f32) -> bool {
        let target = if self.open { FULL } else { 0.0 };
        let pending = self.shown.value() != target;
        let gliding = self.shown.tick(seconds);
        let liquid = self.liquid.tick(seconds);
        gliding || pending || liquid
    }

    fn key(&mut self, key: &str) -> bool {
        if !self.typing {
            return false;
        }
        let extend = key.starts_with("Shift+");
        match key.trim_start_matches("Shift+") {
            "Backspace" => self.name.backspace(),
            "Delete" => self.name.delete(),
            "ArrowLeft" => self.name.left(extend),
            "ArrowRight" => self.name.right(extend),
            "Enter" | "Escape" => self.typing = false,
            "Ctrl+a" => self.name.select_all(),
            name if name.chars().count() == 1 => {
                if self.name.text().chars().count() < 30 || self.name.selection().is_some() {
                    self.name.insert(name);
                }
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let at = layout(size, self.progress());
        let open = self.open;
        let places =
            |x, y| (0..PLACES.len()).find(|r| open && contains(&place_row(at.browser, *r), x, y));
        let folders =
            |x, y| (0..FOLDERS.len()).find(|r| open && contains(&folder_row(at.browser, *r), x, y));
        let mut pointer = false;
        let redraw = match input {
            Input::Move { x, y } => {
                let on_button = contains(&at.button, x, y);
                pointer = on_button || places(x, y).is_some() || folders(x, y).is_some();
                let before = self.liquid;
                self.liquid.hover(on_button);
                self.liquid.drag(x, y);
                before != self.liquid
            }
            Input::Down { x, y } => {
                let was = self.typing;
                self.typing = contains(&at.name, x, y);
                if self.typing {
                    self.name.select_all();
                    true
                } else if contains(&at.button, x, y) {
                    self.liquid.press(x, y);
                    true
                } else if let Some(row) = places(x, y) {
                    self.place = row;
                    true
                } else if let Some(row) = folders(x, y) {
                    self.folder = row;
                    true
                } else {
                    was
                }
            }
            Input::Up { x, y } => {
                // Cuenta si se suelta sobre el botón, aunque lo hayan jalado.
                if self.liquid.release(at.button, x, y) {
                    self.toggle();
                }
                true
            }
            Input::Leave => {
                self.liquid.cancel();
                self.liquid.hover(false);
                true
            }
            Input::Key { key } => self.key(&key),
            Input::Wheel { .. } => false,
        };
        Response { redraw, pointer }
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let progress = self.progress();
        let at = layout(size, progress);
        frame(ctx, theme, at.window, "Guardar")?;
        let ink = theme.settings.row_text;
        let soft = Color { alpha: 140, ..ink };
        let label = at.name.x - 10.0;
        let rows = [(at.name, "Guardar como:"), (at.popup, "Dónde:")];
        for (row, content) in rows {
            text(ctx, (label, row.y + 14.0), content, soft, TextAlign::Right)?;
        }
        self.field(ctx, theme, at.name)?;

        fill(ctx, at.popup, 14.0, Color { alpha: 22, ..ink })?;
        let middle = at.popup.y + 14.0;
        let blue = theme.settings.selection;
        glyph(ctx, Lucide::Folder, (at.popup.x + 18.0, middle), blue)?;
        let folder = FOLDERS.get(self.folder).copied().unwrap_or_default();
        text(
            ctx,
            (at.popup.x + 32.0, middle),
            folder,
            ink,
            TextAlign::Left,
        )?;

        let (panel, arrow) = disclosure_button(theme, at.button, progress, self.liquid);
        let glow = self.liquid.glow();
        let shadow = Shadow {
            color: Color::rgba(0, 0, 0, 34 + (30.0 * glow) as u8),
            blur: 5.0 + 10.0 * glow,
            offset: (0.0, 1.0 + 3.0 * glow),
        };
        paint_shadow(ctx, &panel, &shadow)?;
        paint_drop(ctx, &panel)?;
        paint_icon(ctx, &arrow)?;

        self.browser(ctx, theme, at.browser, progress)?;
        capsule(ctx, theme, at.cancel, "Cancelar", false)?;
        capsule(ctx, theme, at.save, "Guardar", true)?;
        if progress > 0.5 {
            let new = Rect {
                x: at.window.x + 18.0,
                width: 116.0,
                ..at.cancel
            };
            ctx.set_global_alpha(f64::from(progress * 2.0 - 1.0));
            let painted = capsule(ctx, theme, new, "Nueva carpeta", false);
            ctx.set_global_alpha(1.0);
            painted?;
        }
        Ok(())
    }

    fn field(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        bounds: Rect,
    ) -> Result<(), JsValue> {
        let parts = text_field(
            theme,
            bounds,
            &self.name,
            &TextFieldProps {
                placeholder: "Nombre",
                focused: self.typing,
                caret_visible: self.typing,
            },
            &|content| text_width(ctx, content, 14.0, false).unwrap_or(0.0),
        );
        if let Some(ring) = &parts.ring {
            paint_panel(ctx, ring)?;
        }
        paint_panel(ctx, &parts.panel)?;
        ctx.save();
        let inner = clip_rounded(ctx, parts.clip, 0.0).and_then(|()| {
            if let Some(selection) = parts.selection.as_ref().filter(|_| self.typing) {
                paint_panel(ctx, selection)?;
            }
            paint_text(ctx, &parts.text)?;
            parts
                .caret
                .as_ref()
                .map_or(Ok(()), |caret| paint_panel(ctx, caret))
        });
        ctx.restore();
        inner
    }

    /// Los sitios a la izquierda y sus carpetas a la derecha.
    fn browser(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        area: Rect,
        progress: f32,
    ) -> Result<(), JsValue> {
        if progress <= 0.01 || area.height <= 4.0 {
            return Ok(());
        }
        let colors = &theme.settings;
        let ink = colors.row_text;
        ctx.save();
        ctx.set_global_alpha(f64::from(progress));
        let painted = clip_rounded(ctx, area, 14.0).and_then(|()| {
            fill(ctx, area, 14.0, colors.card)?;
            let side = Rect {
                width: 160.0,
                ..area
            };
            fill(ctx, side, 0.0, Color { alpha: 12, ..ink })?;
            for (row, (icon, name)) in PLACES.iter().enumerate() {
                let bounds = place_row(area, row);
                if row == self.place {
                    fill(ctx, bounds, 8.0, Color { alpha: 28, ..ink })?;
                }
                let middle = bounds.y + ROW / 2.0;
                glyph(ctx, *icon, (bounds.x + 16.0, middle), colors.selection)?;
                text(ctx, (bounds.x + 32.0, middle), name, ink, TextAlign::Left)?;
            }
            for (row, name) in FOLDERS.iter().enumerate() {
                let bounds = folder_row(area, row);
                let (color, mark) = if row == self.folder {
                    fill(ctx, bounds, 8.0, colors.selection)?;
                    (colors.row_text_selected, colors.row_text_selected)
                } else {
                    (ink, colors.selection)
                };
                let middle = bounds.y + ROW / 2.0;
                glyph(ctx, Lucide::Folder, (bounds.x + 18.0, middle), mark)?;
                text(ctx, (bounds.x + 34.0, middle), name, color, TextAlign::Left)?;
            }
            Ok(())
        });
        ctx.restore();
        painted
    }
}
