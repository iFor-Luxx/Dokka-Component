//! El contenido de las ventanas de muestra: en Windows es la imagen real.

use dokka_scene::{Color, Rect, Text, TextAlign};
use dokka_web_canvas::paint_text;
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

fn fill(ctx: &CanvasRenderingContext2d, color: &str, x: f32, y: f32, width: f32, height: f32) {
    ctx.set_fill_style_str(color);
    ctx.fill_rect(x.into(), y.into(), width.into(), height.into());
}

fn circle(
    ctx: &CanvasRenderingContext2d,
    color: &str,
    x: f32,
    y: f32,
    radius: f32,
) -> Result<(), JsValue> {
    ctx.begin_path();
    ctx.arc(
        x.into(),
        y.into(),
        radius.into(),
        0.0,
        std::f64::consts::TAU,
    )?;
    ctx.set_fill_style_str(color);
    ctx.fill();
    Ok(())
}

fn write(
    ctx: &CanvasRenderingContext2d,
    content: &str,
    x: f32,
    y: f32,
    size: f32,
    bold: bool,
    color: (u8, u8, u8),
) -> Result<(), JsValue> {
    paint_text(
        ctx,
        &Text {
            x,
            center_y: y,
            content: content.to_owned(),
            size,
            is_bold: bold,
            color: Color::rgba(color.0, color.1, color.2, 255),
            align: TextAlign::Left,
        },
    )
}

/// La ventana `id` ocupando `area`.
pub(crate) fn paint(ctx: &CanvasRenderingContext2d, id: u64, area: Rect) -> Result<(), JsValue> {
    let (x, y, w, h) = (area.x, area.y, area.width, area.height);
    match id {
        // Un artículo de viaje.
        1 => {
            fill(ctx, "#f6f1ea", x, y, w, h);
            fill(ctx, "#e4ddd2", x, y, w, 20.0);
            write(
                ctx,
                "Cuatro días",
                x + 16.0,
                y + 52.0,
                21.0,
                true,
                (30, 30, 40),
            )?;
            write(
                ctx,
                "en Lisboa",
                x + 16.0,
                y + 76.0,
                21.0,
                true,
                (30, 30, 40),
            )?;
            for row in 0..4 {
                for column in 0..4 {
                    let at = (
                        x + 160.0 + column as f32 * 28.0,
                        y + 46.0 + row as f32 * 28.0,
                    );
                    circle(ctx, "#2f55a4", at.0, at.1, 12.0)?;
                }
            }
            for (index, color) in ["#e8b53c", "#4f7fc4", "#58a66a", "#d9604f"]
                .iter()
                .enumerate()
            {
                fill(
                    ctx,
                    color,
                    x + 16.0 + index as f32 * 62.0,
                    y + 148.0,
                    54.0,
                    36.0,
                );
            }
        }
        // Una muestra de tipografía, oscura.
        2 => {
            fill(ctx, "#1c1c20", x, y, w, h);
            fill(ctx, "#2b2b31", x, y, w, 20.0);
            write(ctx, "Aa", x + 18.0, y + 82.0, 76.0, true, (226, 208, 168))?;
            write(
                ctx,
                "Grotesk No. 4",
                x + 138.0,
                y + 56.0,
                16.0,
                true,
                (240, 240, 244),
            )?;
            for (index, weight) in ["Light", "Regular", "Medium", "Bold"].iter().enumerate() {
                let at = y + 82.0 + index as f32 * 17.0;
                write(
                    ctx,
                    weight,
                    x + 138.0,
                    at,
                    12.0,
                    index == 3,
                    (210, 210, 216),
                )?;
            }
            write(
                ctx,
                "El veloz murciélago hindú",
                x + 18.0,
                y + 166.0,
                16.0,
                false,
                (240, 240, 244),
            )?;
        }
        // Una receta.
        3 => {
            fill(ctx, "#eef3e6", x, y, w, h);
            fill(ctx, "#dce4d0", x, y, w, 20.0);
            circle(ctx, "#ffffff", x + 74.0, y + 108.0, 54.0)?;
            circle(ctx, "#f0d77a", x + 74.0, y + 108.0, 40.0)?;
            for (dx, dy) in [(-16.0, -8.0), (12.0, -16.0), (18.0, 14.0), (-8.0, 18.0)] {
                circle(ctx, "#6fa650", x + 74.0 + dx, y + 108.0 + dy, 7.0)?;
            }
            write(
                ctx,
                "Orzo al limón",
                x + 142.0,
                y + 54.0,
                17.0,
                true,
                (35, 50, 30),
            )?;
            for row in 0..7 {
                let width = 90.0 + (row % 3) as f32 * 14.0;
                fill(
                    ctx,
                    "#b9c6aa",
                    x + 142.0,
                    y + 76.0 + row as f32 * 15.0,
                    width,
                    6.0,
                );
            }
        }
        // Dos terminales.
        4 | 5 => {
            fill(ctx, "#101418", x, y, w, h);
            fill(ctx, "#1d242b", x, y, w, 20.0);
            let lines: [&str; 8] = if id == 4 {
                [
                    "$ cargo build --release",
                    "   Compiling dokka-core",
                    "   Compiling dokka-theme",
                    "   Compiling mi-app",
                    "    Finished in 8.4s",
                    "$ cargo test",
                    "running 24 tests",
                    "test result: ok. 24 passed",
                ]
            } else {
                [
                    "$ git status",
                    "On branch main",
                    "Changes not staged:",
                    "  modified: src/main.rs",
                    "  modified: Cargo.toml",
                    "$ git diff --stat",
                    " 2 files changed",
                    "$",
                ]
            };
            for (index, line) in lines.iter().enumerate() {
                let color = if line.starts_with('$') {
                    (122, 220, 150)
                } else {
                    (190, 200, 210)
                };
                write(
                    ctx,
                    line,
                    x + 14.0,
                    y + 38.0 + index as f32 * 19.0,
                    11.5,
                    false,
                    color,
                )?;
            }
        }
        // El reproductor de música.
        _ => {
            fill(ctx, "#40206b", x, y, w, h);
            circle(ctx, "#ff7a59", x + 70.0, y + 60.0, 90.0)?;
            circle(ctx, "#ffd166", x + 214.0, y + 126.0, 70.0)?;
            circle(ctx, "#7b4fd6", x + 150.0, y + 44.0, 46.0)?;
            write(
                ctx,
                "Marea baja",
                x + 16.0,
                y + 62.0,
                18.0,
                true,
                (255, 255, 255),
            )?;
        }
    }
    Ok(())
}
