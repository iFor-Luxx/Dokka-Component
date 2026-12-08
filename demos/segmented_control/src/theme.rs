//! Colores de la demo en claro y oscuro.

use dokka_scene::Color;
use dokka_theme::Theme;

pub(crate) fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    let white = |alpha| Color::rgba(255, 255, 255, alpha);
    if dark {
        theme.settings.row_text = white(255);
        theme.settings.segment_track = white(34);
        theme.tray.panel = Color::rgba(40, 38, 44, 150);
        theme.tray.panel_border = white(70);
    } else {
        theme.settings.segment_track = Color::rgba(0, 0, 0, 24);
        theme.tray.panel = white(160);
        theme.tray.panel_border = white(235);
    }
    theme
}
