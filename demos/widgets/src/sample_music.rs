//! Canciones de muestra.

use dokka_scene::{Color, Rect};
use dokka_widgets::{MusicWidgetProps, music_widget};
use dokka_widgets::{WidgetLook, WidgetParts, WidgetSize};

type Song = (&'static str, &'static str, [Color; 3]);

pub(crate) const SONGS: [Song; 3] = [
    (
        "Marea alta",
        "Los Faros",
        [
            Color::rgba(236, 112, 99, 255),
            Color::rgba(255, 220, 140, 255),
            Color::rgba(96, 48, 96, 255),
        ],
    ),
    (
        "Luz de norte",
        "Ana Vela",
        [
            Color::rgba(64, 132, 190, 255),
            Color::rgba(230, 244, 255, 255),
            Color::rgba(30, 66, 100, 255),
        ],
    ),
    (
        "Verde abril",
        "Cumbre",
        [
            Color::rgba(150, 196, 120, 255),
            Color::rgba(255, 246, 180, 255),
            Color::rgba(52, 100, 72, 255),
        ],
    ),
];

pub(crate) fn music(
    look: &WidgetLook,
    bounds: Rect,
    size: WidgetSize,
    (song, playing, progress): (usize, bool, f32),
) -> WidgetParts {
    let (title, artist, art) = SONGS[song % SONGS.len()];
    let props = MusicWidgetProps {
        title,
        artist,
        playing,
        progress,
        art,
    };
    music_widget(look, bounds, size, &props)
}
