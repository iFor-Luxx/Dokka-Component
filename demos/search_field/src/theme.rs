//! Colores de la demo en claro y oscuro.

use dokka_scene::Color;
use dokka_theme::Theme;

pub(crate) fn theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    let white = |alpha| Color::rgba(255, 255, 255, alpha);
    if dark {
        theme.settings.row_text = white(255);
        theme.settings.search_text = white(240);
        theme.settings.search_icon = white(170);
        theme.settings.search_background = white(26);
        theme.settings.search_border = white(40);
        theme.tray.panel = Color::rgba(34, 32, 40, 170);
        theme.tray.panel_border = white(60);
    } else {
        theme.settings.search_text = Color::rgba(30, 30, 34, 255);
        theme.settings.search_background = Color::rgba(0, 0, 0, 18);
        theme.settings.search_border = Color::rgba(0, 0, 0, 26);
        theme.tray.panel = white(170);
        theme.tray.panel_border = white(235);
    }
    theme
}
