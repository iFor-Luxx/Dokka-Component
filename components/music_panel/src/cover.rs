//! La carátula del estilo grande, como en macOS: nítida arriba, se desenfoca
//! poco a poco hacia abajo y se tiñe con su propio color para que el texto se
//! lea.

use std::sync::Arc;

use dokka_scene::Bitmap;

/// Desde qué altura (0 a 1) empieza a desenfocarse y dónde llega al máximo.
const BLUR_FROM: f32 = 0.46;
const BLUR_FULL: f32 = 0.84;
/// Radios de cada nivel, como parte del ancho.
const RADII: [f32; 4] = [0.008, 0.022, 0.045, 0.08];
/// El tinte: desde dónde entra, cuánto cubre abajo y cuánto oscurece el color.
const TINT_FROM: f32 = 0.5;
const TINT_ALPHA: f32 = 0.7;
const TINT_SHADE: f32 = 0.38;

/// Transición suave de 0 a 1 entre `from` y `to`.
fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Promedia cada píxel con sus vecinos a lo largo de las filas de `side`
/// píxeles y devuelve la imagen girada, lista para la otra dirección. En los
/// bordes se repite el último píxel, sin traer nada de fuera.
fn smear(source: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut out = vec![0; source.len()];
    let window = (radius * 2 + 1) as u32;
    let last = width.saturating_sub(1) as isize;
    for y in 0..height {
        let row = &source[y * width * 4..(y + 1) * width * 4];
        let at = |x: isize, channel: usize| u32::from(row[x.clamp(0, last) as usize * 4 + channel]);
        for channel in 0..4 {
            let reach = radius as isize;
            let mut sum: u32 = (-reach..=reach).map(|x| at(x, channel)).sum();
            for x in 0..width {
                out[(x * height + y) * 4 + channel] = ((sum + window / 2) / window) as u8;
                let next = x as isize;
                sum = sum + at(next + reach + 1, channel) - at(next - reach, channel);
            }
        }
    }
    out
}

/// Tres pasadas en cada dirección: casi un desenfoque gaussiano.
fn blurred(bitmap: &Bitmap, radius: usize) -> Vec<u8> {
    let (width, height) = (bitmap.width as usize, bitmap.height as usize);
    let mut pixels = bitmap.pixels.clone();
    for _ in 0..3 {
        let turned = smear(&pixels, width, height, radius);
        pixels = smear(&turned, height, width, radius);
    }
    pixels
}

/// Color medio del tercio de abajo, oscurecido.
fn tint(bitmap: &Bitmap) -> [f32; 3] {
    let all = bitmap.pixels.as_chunks::<4>().0;
    let mut sum = [0_u64; 3];
    let mut count = 0_u64;
    for pixel in all[all.len() * 2 / 3..].iter().step_by(7) {
        for (total, &value) in sum.iter_mut().zip(pixel) {
            *total += u64::from(value);
        }
        count += 1;
    }
    sum.map(|total| total as f32 / count.max(1) as f32 * TINT_SHADE)
}

/// Prepara la carátula para el estilo grande. Cuesta: hazlo una vez por canción
/// y guarda el resultado. Si la imagen está incompleta, la devuelve igual.
pub fn music_panel_cover(artwork: &Arc<Bitmap>) -> Arc<Bitmap> {
    let (width, height) = (artwork.width as usize, artwork.height as usize);
    if width == 0 || height == 0 || artwork.pixels.len() != width * height * 4 {
        return Arc::clone(artwork);
    }
    let mut levels = vec![artwork.pixels.clone()];
    levels.extend(RADII.iter().map(|part| {
        let radius = (width as f32 * part).round().max(1.0) as usize;
        blurred(artwork, radius)
    }));
    let wash = tint(artwork);
    let deepest = RADII.len() as f32;
    let mut pixels = Vec::with_capacity(artwork.pixels.len());
    for y in 0..height {
        let down = (y as f32 + 0.5) / height as f32;
        let level = smooth(BLUR_FROM, BLUR_FULL, down) * deepest;
        let below = level.floor() as usize;
        let above = (below + 1).min(RADII.len());
        let part = level - below as f32;
        let cover = smooth(TINT_FROM, 1.0, down) * TINT_ALPHA;
        for index in y * width * 4..(y + 1) * width * 4 {
            let channel = index % 4;
            let near = f32::from(levels[below][index]);
            let far = f32::from(levels[above][index]);
            let mut value = near + (far - near) * part;
            // El cuarto canal es la transparencia: no se tiñe.
            if channel < 3 {
                value += (wash[channel] - value) * cover;
            }
            pixels.push(value.round() as u8);
        }
    }
    Arc::new(Bitmap {
        width: artwork.width,
        height: artwork.height,
        pixels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_stays_sharp_and_the_bottom_blurs() {
        // Rayas verticales blancas y negras.
        let side = 64;
        let pixels = (0..side * side)
            .flat_map(|i| {
                let value = if (i % side) / 4 % 2 == 0 { 255 } else { 0 };
                [value, value, value, 255]
            })
            .collect();
        let art = Arc::new(Bitmap {
            width: side,
            height: side,
            pixels,
        });
        let done = music_panel_cover(&art);
        let contrast = |row: u32| {
            let at = |x: u32| i32::from(done.pixels[((row * side + x) * 4) as usize]);
            (at(33) - at(37)).abs()
        };
        assert_eq!(contrast(1), 255);
        assert!(contrast(side - 2) < 60);
    }
}
