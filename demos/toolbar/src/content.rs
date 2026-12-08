//! Lo que hay dentro de la ventana y pasa por debajo de la barra.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_search_field::search_matches;
use dokka_web_canvas::{paint_drawing, paint_panel, paint_text};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::groups::{self, Window};

const FILES: [&str; 20] = [
    "Informes",
    "Fotos",
    "Proyectos",
    "Facturas",
    "Viaje",
    "Diseño",
    "Música",
    "Recetas",
    "Contratos",
    "Bocetos",
    "Clases",
    "Archivo",
    "Plantillas",
    "Escaneos",
    "Vídeos",
    "Apuntes",
    "Copias",
    "Descargas",
    "Capturas",
    "Libros",
];
const INSIDE: [&str; 6] = ["Marzo", "Abril", "Mayo", "Junio", "Julio", "Agosto"];
const TINTS: [Color; 4] = [
    Color::rgba(90, 170, 250, 255),
    Color::rgba(255, 150, 90, 255),
    Color::rgba(120, 200, 130, 255),
    Color::rgba(190, 130, 240, 255),
];
const NOTE: [(&str, bool); 22] = [
    ("Paseos entre árboles", true),
    ("El jardín abre a las nueve.", false),
    ("Puente, estanque y ladera de arces.", false),
    ("Arce rojo", true),
    ("Pequeño y de crecimiento lento.", false),
    ("Prefiere sombra por la tarde.", false),
    ("Arce de luna llena", true),
    ("En otoño pasa al amarillo.", false),
    ("Llega a los seis metros.", false),
    ("Para llevar", true),
    ("Cuaderno, agua y la cámara.", false),
    ("Calzado que aguante el barro.", false),
    ("Pendiente", true),
    ("Preguntar por la visita del sábado.", false),
    ("Anotar los nombres que falten.", false),
    ("Comparar con las fotos del año.", false),
    ("Después", true),
    ("Comer junto al río.", false),
    ("Volver por el camino alto.", false),
    ("Colores", true),
    ("Del verde al rojo en tres semanas.", false),
    ("La mejor luz es a las cinco.", false),
];
const ROW: f32 = 34.0;
const CELL: f32 = 96.0;
const LINE: f32 = 30.0;

fn flat(bounds: Rect, radius: f32, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint: color,
        border: color,
    }
}

/// Lo que hay que saber para pintar el contenido.
pub(crate) struct Content<'a> {
    pub window: Window,
    /// La ventana, sin recortar.
    pub area: Rect,
    /// Cuánto se ha desplazado.
    pub scroll: f32,
    pub as_list: bool,
    pub deeper: bool,
    pub query: &'a str,
    pub text: Color,
}

impl Content<'_> {
    fn names(&self) -> Vec<&'static str> {
        let all: &[&str] = if self.deeper { &INSIDE } else { &FILES };
        all.iter()
            .copied()
            .filter(|name| search_matches(name, self.query))
            .collect()
    }

    fn columns(&self) -> usize {
        (((self.area.width - 40.0) / 100.0) as usize).max(2)
    }

    /// Hasta dónde se puede desplazar.
    pub(crate) fn furthest(&self) -> f32 {
        let length = match self.window {
            Window::Files if self.as_list => self.names().len() as f32 * ROW,
            Window::Files => self.names().len().div_ceil(self.columns()) as f32 * CELL,
            Window::Notes => NOTE.len() as f32 * LINE + 130.0,
        };
        (length + 90.0 - self.area.height).max(0.0)
    }

    /// `true` si en el punto hay una carpeta que se puede abrir.
    pub(crate) fn folder_at(&self, x: f32, y: f32) -> bool {
        self.window == Window::Files
            && !self.deeper
            && (0..self.names().len()).any(|index| {
                let b = self.slot(index);
                x >= b.x && x < b.x + b.width && y >= b.y && y < b.y + b.height
            })
    }

    fn slot(&self, index: usize) -> Rect {
        let top = self.area.y + 66.0 - self.scroll;
        if self.as_list {
            return Rect {
                x: self.area.x + 16.0,
                y: top + index as f32 * ROW,
                width: self.area.width - 32.0,
                height: ROW - 2.0,
            };
        }
        let columns = self.columns();
        let width = (self.area.width - 40.0) / columns as f32;
        Rect {
            x: self.area.x + 20.0 + (index % columns) as f32 * width,
            y: top + (index / columns) as f32 * CELL,
            width,
            height: CELL - 4.0,
        }
    }

    fn label(
        &self,
        ctx: &CanvasRenderingContext2d,
        (x, y): (f32, f32),
        content: &str,
        size: f32,
        is_bold: bool,
        align: TextAlign,
    ) -> Result<(), JsValue> {
        paint_text(
            ctx,
            &Text {
                x,
                center_y: y,
                content: content.to_owned(),
                size,
                is_bold,
                color: self.text,
                align,
            },
        )
    }

    pub(crate) fn paint(&self, ctx: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        match self.window {
            Window::Files => self.files(ctx),
            Window::Notes => self.notes(ctx),
        }
    }

    fn files(&self, ctx: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        for (index, name) in self.names().into_iter().enumerate() {
            let b = self.slot(index);
            let tint = TINTS.get(index % TINTS.len()).copied().unwrap_or(self.text);
            if self.as_list {
                if index % 2 == 0 {
                    let stripe = Color {
                        alpha: 12,
                        ..self.text
                    };
                    paint_panel(ctx, &flat(b, 8.0, stripe))?;
                }
                paint_drawing(ctx, &groups::folder(tint), b.x + 10.0, b.y + 7.0, 18.0)?;
                let at = (b.x + 38.0, b.y + b.height / 2.0);
                self.label(ctx, at, name, 13.0, false, TextAlign::Left)?;
            } else {
                let center = b.x + b.width / 2.0;
                let tile = Rect {
                    x: center - 28.0,
                    y: b.y + 6.0,
                    width: 56.0,
                    height: 52.0,
                };
                paint_panel(ctx, &flat(tile, 12.0, tint))?;
                let white = Color::rgba(255, 255, 255, 220);
                let icon = groups::folder(white);
                paint_drawing(ctx, &icon, center - 13.0, tile.y + 13.0, 26.0)?;
                let at = (center, b.y + 74.0);
                self.label(ctx, at, name, 12.0, false, TextAlign::Center)?;
            }
        }
        Ok(())
    }

    fn notes(&self, ctx: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        let left = self.area.x + 28.0;
        let mut y = self.area.y + 76.0 - self.scroll;
        for (index, (line, heading)) in NOTE.into_iter().enumerate() {
            // Una lámina de color a mitad de la nota, para ver el cristal.
            if index == 3 && self.query.is_empty() {
                let width = (self.area.width - 48.0) / 4.0;
                for (i, tint) in TINTS.into_iter().enumerate() {
                    let tile = Rect {
                        x: left + i as f32 * width,
                        y,
                        width: width - 8.0,
                        height: 104.0,
                    };
                    paint_panel(ctx, &flat(tile, 14.0, tint))?;
                }
                y += 128.0;
            }
            if !search_matches(line, self.query) {
                continue;
            }
            let size = if heading { 18.0 } else { 13.0 };
            self.label(ctx, (left, y), line, size, heading, TextAlign::Left)?;
            y += LINE;
        }
        Ok(())
    }
}
