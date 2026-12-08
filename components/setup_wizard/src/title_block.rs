//! Título grande con subtítulo, centrados: la cabecera de la bienvenida.

use dokka_scene::{Text, TextAlign};
use dokka_theme::{Theme, installer as measures};

/// Título y subtítulo centrados en `center_x`, empezando en `top`.
pub(crate) fn title_block(
    theme: &Theme,
    center_x: f32,
    top: f32,
    title: &str,
    subtitle: &str,
) -> [Text; 2] {
    let line = |content: &str, center_y, size, is_bold, color| Text {
        x: center_x,
        center_y,
        content: content.to_owned(),
        size,
        is_bold,
        color,
        align: TextAlign::Center,
    };
    [
        line(
            title,
            top + measures::TITLE_SIZE / 2.0,
            measures::TITLE_SIZE,
            true,
            theme.installer.text,
        ),
        line(
            subtitle,
            top + measures::TITLE_SIZE + measures::TITLE_GAP + measures::SUBTITLE_SIZE / 2.0,
            measures::SUBTITLE_SIZE,
            false,
            theme.installer.secondary,
        ),
    ]
}
