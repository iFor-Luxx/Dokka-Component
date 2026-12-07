use dokka_scene::Color;

/// Color de la escena como texto `rgba(...)` que entiende el canvas.
pub fn css_color(color: Color) -> String {
    format!(
        "rgba({}, {}, {}, {})",
        color.red,
        color.green,
        color.blue,
        f32::from(color.alpha) / 255.0
    )
}
