use web_sys::CanvasRenderingContext2d;

use crate::site_theme::site_is_dark;

/// Lado de cada celda de la cuadrícula, en píxeles lógicos.
const CELL: f64 = 32.0;

/// Fondo de la vista previa, como los escenarios de la referencia visual:
/// "Navy" (azul marino) en modo oscuro y "Paper" (papel claro) en modo claro,
/// los dos con una cuadrícula fina y tenue. Sigue el tema del sitio.
pub fn paint_backdrop(ctx: &CanvasRenderingContext2d, width: f32, height: f32) {
    paint_backdrop_in(ctx, width, height, site_is_dark());
}

/// El fondo oscuro ("Navy") sea cual sea el tema del sitio: para piezas pensadas sobre un
/// escritorio oscuro, como el Launchpad (texto claro sobre un velo negro).
pub fn paint_backdrop_dark(ctx: &CanvasRenderingContext2d, width: f32, height: f32) {
    paint_backdrop_in(ctx, width, height, true);
}

fn paint_backdrop_in(ctx: &CanvasRenderingContext2d, width: f32, height: f32, dark: bool) {
    let (w, h) = (f64::from(width), f64::from(height));
    let (fill, lines) = if dark {
        ("#040e1c", "rgba(110, 160, 255, 0.09)")
    } else {
        ("#f3efe8", "rgba(60, 50, 30, 0.10)")
    };
    ctx.set_fill_style_str(fill);
    ctx.fill_rect(0.0, 0.0, w, h);

    ctx.set_stroke_style_str(lines);
    ctx.set_line_width(1.0);
    ctx.begin_path();
    let mut x = CELL;
    while x < w {
        ctx.move_to(x.round() + 0.5, 0.0);
        ctx.line_to(x.round() + 0.5, h);
        x += CELL;
    }
    let mut y = CELL;
    while y < h {
        ctx.move_to(0.0, y.round() + 0.5);
        ctx.line_to(w, y.round() + 0.5);
        y += CELL;
    }
    ctx.stroke();
}

/// Color liso del fondo según el tema del sitio, para lavados que deben fundirse con él.
pub fn backdrop_color() -> dokka_scene::Color {
    if site_is_dark() {
        dokka_scene::Color::rgba(0x04, 0x0e, 0x1c, 255)
    } else {
        dokka_scene::Color::rgba(0xf3, 0xef, 0xe8, 255)
    }
}
