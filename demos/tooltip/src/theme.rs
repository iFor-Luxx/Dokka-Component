//! Colores de cada estilo en claro y oscuro.

use dokka_scene::Color;
use dokka_theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Style {
    Help,
    Tip,
    Dock,
}

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::rgba(r, g, b, a)
}

pub(crate) fn theme(style: Style, dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    let (tint, border, text) = match (style, dark) {
        (Style::Help, false) => (
            rgba(227, 228, 230, 250),
            rgba(200, 201, 204, 255),
            rgba(66, 66, 70, 255),
        ),
        (Style::Help, true) => (
            rgba(58, 58, 63, 250),
            rgba(96, 96, 102, 255),
            rgba(228, 228, 232, 255),
        ),
        (Style::Tip, false) => (
            rgba(249, 249, 251, 218),
            rgba(255, 255, 255, 255),
            rgba(20, 20, 22, 255),
        ),
        (Style::Tip, true) => (
            rgba(40, 38, 44, 205),
            rgba(255, 255, 255, 90),
            rgba(255, 255, 255, 255),
        ),
        (Style::Dock, false) => (
            rgba(246, 246, 248, 165),
            rgba(255, 255, 255, 230),
            rgba(20, 20, 22, 255),
        ),
        (Style::Dock, true) => (
            rgba(36, 34, 40, 170),
            rgba(255, 255, 255, 85),
            rgba(255, 255, 255, 255),
        ),
    };
    theme.tooltip.tint = tint;
    theme.tooltip.border = border;
    theme.tooltip.text = text;
    theme
}
