use std::sync::Arc;

use dokka_scene::{
    Bitmap, Color, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Text, TextAlign,
};
use dokka_theme::{Theme, music_panel as measures};

use crate::layout::{Layout, layout};
use crate::{
    MusicPanelHit, MusicPanelIcons, MusicPanelParts, MusicPanelState, MusicStyle, MusicTrack,
};

const SMALL_TEXT: f32 = 12.5;
const TIME_TEXT: f32 = 11.0;
/// Aleatorio y repetir son más pequeños que el resto.
const SIDE_GLYPH: f32 = 18.0;
/// Cuánto encoge un botón al pulsarlo.
const PRESSED_SCALE: f32 = 0.84;
/// Colores según se pinte sobre cristal o sobre la carátula.
struct Ink {
    strong: Color,
    soft: Color,
}

fn ink(theme: &Theme, on_artwork: bool) -> Ink {
    if on_artwork {
        Ink {
            strong: Color::rgba(255, 255, 255, 255),
            soft: Color::rgba(255, 255, 255, 180),
        }
    } else {
        Ink {
            strong: theme.tray.text,
            soft: theme.tray.secondary,
        }
    }
}

/// El reproductor entero.
pub fn music_panel(
    theme: &Theme,
    icons: &MusicPanelIcons,
    style: MusicStyle,
    bounds: Rect,
    track: Option<&MusicTrack>,
    artwork: Option<&Arc<Bitmap>>,
    state: MusicPanelState,
) -> MusicPanelParts {
    let place = layout(style, bounds);
    // Sobre la carátula la letra va en blanco; sin imagen, como en el cristal.
    let on_artwork = style == MusicStyle::Cover && artwork.is_some();
    let ink = ink(theme, on_artwork);
    let card = Panel {
        bounds,
        corner_radius: place.radius,
        border_width: 1.0,
        tint: theme.tray.panel,
        border: theme.tray.panel_border,
    };
    let mut flat = Vec::new();
    let mut texts = song(&place, &ink, track);
    if let (Some(bar), Some(track)) = (place.track, track) {
        progress(&place, &ink, bar, track, state, &mut flat, &mut texts);
    }
    let buttons = controls(icons, on_artwork, &place, &ink, track, state, &mut flat);
    let clear = theme.tray.clear;
    let art = place.artwork;
    MusicPanelParts {
        card,
        artwork: Icon {
            x: art.x,
            y: art.y,
            side: art.width,
            image: artwork.map(|bitmap| IconImage::Pixels(Arc::clone(bitmap))),
            placeholder: theme.tray.circle,
            placeholder_radius: place.artwork_radius,
        },
        artwork_radius: place.artwork_radius,
        content: Overlay {
            panel: Panel {
                tint: clear,
                border: clear,
                ..card
            },
            tiles: Vec::new(),
            panel_shadow: Some(dokka_scene::DROP_SHADOW),
            tile_shadow: None,
            lift_shadow: None,
            glass: Some(dokka_glass::presets::DROP),
            tile_glass: None,
            pill: None,
            highlight: None,
            flat_panels: flat,
            dividers: Vec::new(),
            cursors: Vec::new(),
            dots: Vec::new(),
            pointer: None,
            texts,
            icons: buttons,
            thumbnails: Vec::new(),
            controls: None,
            owners: PieceOwners::default(),
            opacity: 1.0,
            scale: 1.0,
            origin: (0.0, 0.0),
            liquid: Vec::new(),
            fused: Vec::new(),
            content_clip: None,
        },
    }
}

fn filled(bounds: Rect, radius: f32, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: Color { alpha: 0, ..tint },
    }
}

fn song(place: &Layout, ink: &Ink, track: Option<&MusicTrack>) -> Vec<Text> {
    let (x, first, second) = place.text;
    let line = |content: String, center_y, size, is_bold, color| Text {
        x,
        center_y,
        content,
        size,
        is_bold,
        color,
        align: TextAlign::Left,
    };
    let Some(track) = track else {
        let empty = shorten(measures::EMPTY_TEXT, place.characters);
        return vec![line(empty, first, SMALL_TEXT, false, ink.soft)];
    };
    // Sin barra apenas hay sitio: la segunda línea es solo el artista.
    let by = if track.album.is_empty() || place.track.is_none() {
        track.artist.clone()
    } else {
        format!("{} — {}", track.artist, track.album)
    };
    let title = shorten(&track.title, place.characters);
    let by = shorten(&by, place.characters);
    vec![
        line(title, first, place.title_size, true, ink.strong),
        line(by, second, SMALL_TEXT, false, ink.soft),
    ]
}

fn progress(
    place: &Layout,
    ink: &Ink,
    bar: Rect,
    track: &MusicTrack,
    state: MusicPanelState,
    flat: &mut Vec<Panel>,
    texts: &mut Vec<Text>,
) {
    let done = if track.duration > 0.0 {
        (track.position / track.duration).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // Al señalarla o arrastrarla, la barra engorda.
    let seeking = |hit| matches!(hit, Some(MusicPanelHit::Seek(_)));
    let grow = if seeking(state.hovered) || seeking(state.pressed) {
        2.0
    } else {
        0.0
    };
    let area = Rect {
        y: bar.y - grow,
        height: bar.height + grow * 2.0,
        ..bar
    };
    let radius = area.height / 2.0;
    let faded = |alpha| Color {
        alpha,
        ..ink.strong
    };
    flat.push(filled(area, radius, faded(55)));
    let played = Rect {
        width: (area.width * done).max(area.height),
        ..area
    };
    flat.push(filled(played, radius, faded(220)));
    let time = |x, content, align| Text {
        x,
        center_y: place.times,
        content,
        size: TIME_TEXT,
        is_bold: false,
        color: ink.soft,
        align,
    };
    texts.push(time(bar.x, clock(track.position), TextAlign::Left));
    let left = format!("−{}", clock(track.duration - track.position));
    texts.push(time(bar.x + bar.width, left, TextAlign::Right));
}

fn controls(
    icons: &MusicPanelIcons,
    on_artwork: bool,
    place: &Layout,
    ink: &Ink,
    track: Option<&MusicTrack>,
    state: MusicPanelState,
    flat: &mut Vec<Panel>,
) -> Vec<Icon> {
    let (strong, soft) = if on_artwork {
        (&icons.white, &icons.white_soft)
    } else {
        (&icons.strong, &icons.soft)
    };
    let playing = track.is_some_and(|track| track.is_playing);
    place
        .buttons
        .iter()
        .map(|&(hit, x, y)| {
            let on = match hit {
                MusicPanelHit::Shuffle => track.is_some_and(|track| track.shuffle),
                MusicPanelHit::Repeat => track.is_some_and(|track| track.repeat),
                _ => false,
            };
            let secondary = matches!(hit, MusicPanelHit::Shuffle | MusicPanelHit::Repeat);
            // Atenuados: sin canción, y aleatorio o repetir apagados.
            let set = if track.is_none() || (secondary && !on) {
                soft
            } else {
                strong
            };
            let drawing = match hit {
                MusicPanelHit::Previous => &set.previous,
                MusicPanelHit::Next => &set.next,
                MusicPanelHit::Shuffle => &set.shuffle,
                MusicPanelHit::Repeat => &set.repeat,
                _ if playing => &set.pause,
                _ => &set.play,
            };
            let rest = if secondary { SIDE_GLYPH } else { place.glyph };
            if on || state.hovered == Some(hit) {
                let round = place.glyph * 1.5;
                let area = Rect {
                    x: x - round / 2.0,
                    y: y - round / 2.0,
                    width: round,
                    height: round,
                };
                let tint = Color {
                    alpha: if on { 45 } else { 28 },
                    ..ink.strong
                };
                flat.push(filled(area, round / 2.0, tint));
            }
            let side = if state.pressed == Some(hit) {
                rest * PRESSED_SCALE
            } else {
                rest
            };
            Icon {
                x: x - side / 2.0,
                y: y - side / 2.0,
                side,
                image: Some(IconImage::Drawing(Arc::clone(drawing))),
                placeholder: Color::rgba(0, 0, 0, 0),
                placeholder_radius: 0.0,
            }
        })
        .collect()
}

/// Segundos como "1:26".
fn clock(seconds: f32) -> String {
    let all = seconds.max(0.0) as u32;
    format!("{}:{:02}", all / 60, all % 60)
}

fn shorten(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_owned();
    }
    let kept: String = value.chars().take(limit.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}
