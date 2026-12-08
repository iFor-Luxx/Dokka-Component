use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

/// Fondo de escritorio de colores, para ver cómo deja pasar el cristal: un
/// degradado con dos bandas curvas. `dark` lo apaga.
pub fn paint_wallpaper(
    ctx: &CanvasRenderingContext2d,
    width: f32,
    height: f32,
    dark: bool,
) -> Result<(), JsValue> {
    if crate::embedded::is_embedded() {
        return Ok(());
    }
    let (w, h) = (f64::from(width), f64::from(height));
    let colors = if dark {
        ["#2a1d3d", "#4a2b33", "#16222f"]
    } else {
        ["#7d5a4a", "#c9965a", "#5b6f8f"]
    };
    let sky = ctx.create_linear_gradient(0.0, 0.0, w, h);
    for (stop, color) in [0.0, 0.5, 1.0].into_iter().zip(colors) {
        sky.add_color_stop(stop, color)?;
    }
    ctx.set_fill_style_canvas_gradient(&sky);
    ctx.fill_rect(0.0, 0.0, w, h);

    let bands = if dark {
        ["rgba(190, 150, 220, 0.30)", "rgba(240, 170, 120, 0.22)"]
    } else {
        ["rgba(255, 238, 214, 0.75)", "rgba(240, 150, 90, 0.55)"]
    };
    let curves = [(0.15, 0.95, 46.0), (0.80, 0.15, 90.0)];
    ctx.save();
    ctx.set_line_cap("round");
    for ((from, to, thick), color) in curves.into_iter().zip(bands) {
        ctx.begin_path();
        ctx.move_to(-40.0, h * from);
        ctx.bezier_curve_to(
            w * 0.35,
            h * (from - 0.55),
            w * 0.6,
            h * (to + 0.6),
            w + 40.0,
            h * to,
        );
        ctx.set_stroke_style_str(color);
        ctx.set_line_width(thick);
        ctx.stroke();
    }
    ctx.restore();
    Ok(())
}
