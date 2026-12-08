//! Las tres apps del Dock de la demo y sus ventanas.

use dokka_preview_card::PreviewWindow;

pub(crate) struct App {
    pub(crate) letter: &'static str,
    pub(crate) color: (u8, u8, u8),
    pub(crate) windows: Vec<PreviewWindow>,
    pub(crate) has_music: bool,
}

fn window(id: u64, title: &str) -> PreviewWindow {
    PreviewWindow {
        window: id,
        title: title.to_owned(),
    }
}

pub(crate) fn windows_of(app: usize) -> Vec<PreviewWindow> {
    match app {
        0 => vec![
            window(1, "Cuatro días en Lisboa"),
            window(2, "Grotesk No. 4"),
            window(3, "Orzo al limón"),
        ],
        1 => vec![window(4, "Compilación"), window(5, "Cambios")],
        _ => vec![window(6, "Marea baja · Costa Norte")],
    }
}

pub(crate) fn apps() -> Vec<App> {
    [
        ("N", (24, 132, 246), false),
        (">_", (40, 44, 52), false),
        ("♫", (240, 70, 100), true),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (letter, color, has_music))| App {
        letter,
        color,
        windows: windows_of(index),
        has_music,
    })
    .collect()
}
