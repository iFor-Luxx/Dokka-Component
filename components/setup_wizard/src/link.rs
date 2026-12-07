use dokka_scene::{Text, TextAlign};
use dokka_theme::{Theme, installer as measures};

/// Texto pequeño y secundario bajo el botón principal,, centrado en (`center_x`, `center_y`).
pub(crate) fn link(theme: &Theme, center_x: f32, center_y: f32, label: &str) -> Text {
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
