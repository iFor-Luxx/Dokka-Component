use dokka_scene::{Text, TextAlign};
use dokka_theme::{Theme, installer as measures};

/// El texto del enlace, centrado en (`center_x`, `center_y`).
pub fn link(theme: &Theme, center_x: f32, center_y: f32, label: &str) -> Text {
    Text {
        x: center_x,
        center_y,
        content: label.to_owned(),
        size: measures::LINK_TEXT_SIZE,
        is_bold: false,
        color: theme.installer.secondary,
        align: TextAlign::Center,
    }
}

/// `true` si el punto cae sobre el enlace. `text_width` es el ancho del texto
/// ya medido por tu renderizador; se deja un margen alrededor.
pub fn link_hit(center_x: f32, center_y: f32, text_width: f32, x: f32, y: f32) -> bool {
    let half_width = text_width / 2.0 + measures::LINK_HIT_PAD;
    let half_height = measures::LINK_TEXT_SIZE / 2.0 + measures::LINK_HIT_PAD;
    (x - center_x).abs() <= half_width && (y - center_y).abs() <= half_height
}
