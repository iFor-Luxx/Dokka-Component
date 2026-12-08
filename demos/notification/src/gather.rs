//! El fondo recogiéndose: se fotografía una vez y se mueven sus píxeles según
//! `NotificationRipple`. Sin WebGL: todo se calcula aquí.

use dokka_notification::{NOTIFICATION_RIPPLE_REACH, NotificationRippleFrame};
use dokka_web_canvas::paint_text;
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};

/// Resolución del efecto respecto al lienzo: dura poco y va casi todo
/// desenfocado, y así cuesta la mitad.
const DETAIL: f32 = 0.7;
/// Radios de las copias desenfocadas; entre ellas se mezcla.
const LEVELS: [usize; 3] = [3, 8, 18];

/// Mezcla dos píxeles; `mix` va de 0 a 256.
#[inline]
fn blend(from: u32, to: u32, mix: u32) -> u32 {
    const PAIR: u32 = 0x00ff_00ff;
    let keep = 256 - mix;
    let even = (((from & PAIR) * keep + (to & PAIR) * mix) >> 8) & PAIR;
    let odd = (((from >> 8) & PAIR) * keep + ((to >> 8) & PAIR) * mix) & !PAIR;
    even | odd
}

/// Qué dos copias se mezclan para un radio de desenfoque.
#[derive(Clone, Copy)]
struct Softness {
    copy: usize,
    mix: u32,
}

impl Softness {
    fn of(radius: f32) -> Self {
        let mut below = 0.0;
        for (copy, &level) in LEVELS.iter().enumerate() {
            let level = level as f32;
            if radius <= level {
                let mix = ((radius - below) / (level - below)).clamp(0.0, 1.0);
                return Self {
                    copy,
                    mix: (mix * 256.0) as u32,
                };
            }
            below = level;
        }
        Self {
            copy: LEVELS.len(),
            mix: 0,
        }
    }
}

/// La foto del fondo, reducida a `DETAIL`, nítida y desenfocada.
pub(crate) struct Picture {
    size: (f32, f32),
    width: usize,
    height: usize,
    /// Cada píxel en un entero, para mezclar los tres colores de una vez.
    copies: Vec<Vec<u32>>,
    layer: HtmlCanvasElement,
}

fn layer(width: usize, height: usize) -> Result<HtmlCanvasElement, JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| JsValue::from_str("no hay documento"))?;
    let canvas: HtmlCanvasElement = document.create_element("canvas")?.unchecked_into();
    canvas.set_width(width as u32);
    canvas.set_height(height as u32);
    Ok(canvas)
}

fn context(canvas: &HtmlCanvasElement) -> Result<CanvasRenderingContext2d, JsValue> {
    canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("sin contexto 2d"))?
        .dyn_into()
        .map_err(|_| JsValue::from_str("contexto 2d inválido"))
}

/// Media de caja en una dirección: `step` entre vecinos, `count` en cada línea.
fn smear(
    from: &[u8],
    to: &mut [u8],
    lines: usize,
    count: usize,
    line: usize,
    step: usize,
    radius: usize,
) {
    let window = (radius * 2 + 1) as u32;
    for row in 0..lines {
        let start = row * line;
        let at = |index: isize| {
            let index = index.clamp(0, count as isize - 1) as usize;
            start + index * step
        };
        for channel in 0..3 {
            let read = |index: isize| u32::from(from[at(index) + channel]);
            let mut sum: u32 = (-(radius as isize)..=radius as isize).map(read).sum();
            for index in 0..count as isize {
                to[at(index) + channel] = (sum / window) as u8;
                sum += read(index + radius as isize + 1);
                sum -= read(index - radius as isize);
            }
        }
    }
}

fn blurred(sharp: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut across = sharp.to_vec();
    let mut down = sharp.to_vec();
    smear(sharp, &mut across, height, width, width * 4, 4, radius);
    smear(&across, &mut down, width, height, 4, width * 4, radius);
    down
}

impl Picture {
    /// Fotografía lo que ya hay pintado en el lienzo de `ctx`.
    pub(crate) fn take(ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<Self, JsValue> {
        let source = ctx
            .canvas()
            .ok_or_else(|| JsValue::from_str("sin lienzo"))?
            .unchecked_into::<HtmlCanvasElement>();
        let (width, height) = (
            (size.0 * DETAIL).max(1.0) as usize,
            (size.1 * DETAIL).max(1.0) as usize,
        );
        let layer = layer(width, height)?;
        let small = context(&layer)?;
        small.draw_image_with_html_canvas_element_and_dw_and_dh(
            &source,
            0.0,
            0.0,
            width as f64,
            height as f64,
        )?;
        let sharp = small
            .get_image_data(0.0, 0.0, width as f64, height as f64)?
            .data()
            .0;
        let mut copies: Vec<Vec<u8>> = LEVELS
            .iter()
            .map(|&radius| blurred(&sharp, width, height, radius))
            .collect();
        copies.insert(0, sharp);
        let copies = copies
            .iter()
            .map(|bytes| {
                bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|&pixel| u32::from_le_bytes(pixel))
                    .collect()
            })
            .collect();
        Ok(Self {
            size,
            width,
            height,
            copies,
            layer,
        })
    }

    pub(crate) fn fits(&self, size: (f32, f32)) -> bool {
        self.size == size
    }

    /// El color en (`x`, `y`) de una copia, entre los cuatro píxeles vecinos.
    /// Las coordenadas van en 256 avos de píxel.
    #[inline]
    fn read(&self, copy: usize, x: i32, y: i32) -> u32 {
        let x = x.clamp(0, (self.width as i32 - 1) << 8) as usize;
        let y = y.clamp(0, (self.height as i32 - 1) << 8) as usize;
        let (left, top) = (x >> 8, y >> 8);
        let right = usize::from(left + 1 < self.width);
        let down = if top + 1 < self.height { self.width } else { 0 };
        let pixels = &self.copies[copy.min(self.copies.len() - 1)];
        let at = top * self.width + left;
        let above = blend(pixels[at], pixels[at + right], x as u32 & 255);
        let below = blend(pixels[at + down], pixels[at + down + right], x as u32 & 255);
        blend(above, below, y as u32 & 255)
    }

    /// El color con un desenfoque dado por `soft`.
    #[inline]
    fn soft(&self, x: f32, y: f32, soft: Softness) -> u32 {
        let (x, y) = ((x * 256.0) as i32, (y * 256.0) as i32);
        let sharp = self.read(soft.copy, x, y);
        if soft.mix == 0 {
            sharp
        } else {
            blend(sharp, self.read(soft.copy + 1, x, y), soft.mix)
        }
    }

    /// Pinta sobre `ctx` el fondo movido alrededor de `center`.
    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        frame: &NotificationRippleFrame,
        center: (f32, f32),
    ) -> Result<(), JsValue> {
        let mut out = vec![0_u8; self.width * self.height * 4];
        let reach = NOTIFICATION_RIPPLE_REACH;
        // Es igual en todas direcciones: se calcula una vez por distancia.
        let rings: Vec<_> = (0..=(reach * DETAIL) as usize + 1)
            .map(|distance| {
                let mut ring = frame.at(distance as f32 / DETAIL, 0.0);
                ring.shift.0 *= DETAIL;
                ring.split.0 *= DETAIL;
                (ring, Softness::of(ring.blur * DETAIL))
            })
            .collect();
        let center = (center.0 * DETAIL, center.1 * DETAIL);
        let reach = reach * DETAIL;
        let rows = (center.1 - reach).max(0.0) as usize
            ..((center.1 + reach).max(0.0) as usize).min(self.height);
        let columns = (center.0 - reach).max(0.0) as usize
            ..((center.0 + reach).max(0.0) as usize).min(self.width);
        for y in rows {
            for x in columns.clone() {
                let (px, py) = (x as f32, y as f32);
                let (dx, dy) = (px - center.0, py - center.1);
                let distance = (dx * dx + dy * dy).sqrt();
                let Some(&(ring, soft)) = rings.get((distance + 0.5) as usize) else {
                    continue;
                };
                if ring.shown <= 0.0 {
                    continue;
                }
                let inverse = 1.0 / distance.max(0.001);
                let (ux, uy) = (dx * inverse, dy * inverse);
                // Entre dos anillos, para que no se noten escalones.
                let inner = distance as usize;
                let part = distance - inner as f32;
                let shift = match (rings.get(inner), rings.get(inner + 1)) {
                    (Some(a), Some(b)) => a.0.shift.0 + (b.0.shift.0 - a.0.shift.0) * part,
                    _ => ring.shift.0,
                };
                let (sx, sy) = (px + ux * shift, py + uy * shift);
                let mut color = self.soft(sx, sy, soft);
                let split = ring.split.0;
                if split > 0.3 {
                    let (ox, oy) = (ux * split, uy * split);
                    let red = self.soft(sx + ox, sy + oy, soft);
                    let blue = self.soft(sx - ox, sy - oy, soft);
                    color = (color & 0xff00_ff00) | (red & 0xff) | (blue & 0x00ff_0000);
                }
                let at = (y * self.width + x) * 4;
                let alpha = (ring.shown * 255.0) as u32;
                let pixel = (color & 0x00ff_ffff) | (alpha << 24);
                out[at..at + 4].copy_from_slice(&pixel.to_le_bytes());
            }
        }
        let data = ImageData::new_with_u8_clamped_array_and_sh(
            Clamped(&out),
            self.width as u32,
            self.height as u32,
        )?;
        context(&self.layer)?.put_image_data(&data, 0.0, 0.0)?;
        ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
            &self.layer,
            0.0,
            0.0,
            f64::from(self.size.0),
            f64::from(self.size.1),
        )
    }
}

/// Unas carpetas en el escritorio: sin algo detrás, el efecto no se aprecia.
pub(crate) fn desktop(ctx: &CanvasRenderingContext2d, width: f32) -> Result<(), JsValue> {
    let names = [
        "Proyectos",
        "Fotos",
        "Facturas",
        "Diseño",
        "Viaje",
        "Música",
        "Notas",
        "Informes",
    ];
    for (index, name) in names.iter().enumerate() {
        let (column, row) = (index / 4, index % 4);
        let x = width - 78.0 - 92.0 * column as f32;
        let y = 34.0 + 84.0 * row as f32;
        let part = |dx: f32, dy: f32, w: f32, h: f32, tint: Color| Panel {
            bounds: Rect {
                x: x + dx,
                y: y + dy,
                width: w,
                height: h,
            },
            corner_radius: 5.0,
            border_width: 0.0,
            tint,
            border: tint,
        };
        let blue = Color::rgba(120, 196, 246, 255);
        dokka_web_canvas::paint_panel(ctx, &part(2.0, 0.0, 22.0, 14.0, blue))?;
        dokka_web_canvas::paint_panel(ctx, &part(2.0, 6.0, 48.0, 36.0, blue))?;
        paint_text(
            ctx,
            &Text {
                x: x + 26.0,
                center_y: y + 56.0,
                content: (*name).to_owned(),
                size: 12.0,
                is_bold: true,
                color: Color::rgba(255, 255, 255, 255),
                align: TextAlign::Center,
            },
        )?;
    }
    Ok(())
}
