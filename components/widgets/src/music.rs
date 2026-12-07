use std::sync::Arc;

use crate::{WidgetLook, WidgetParts, WidgetSize, widget_palette};
use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Text, TextAlign};

use crate::music_glyphs::{art, pause, play, skip};
use crate::music_layout::{BUTTONS, MusicHit, layout};

/// Lo que muestra el widget.
#[derive(Debug, Clone, Copy)]
pub struct MusicWidgetProps<'a> {
    /// Canción.
    pub title: &'a str,
    /// Artista.
    pub artist: &'a str,
    /// Está sonando.
    pub playing: bool,
    /// Avance de la canción, de 0 a 1.
    pub progress: f32,
    /// Colores de la carátula: fondo, sol y lomas.
    pub art: [Color; 3],
}

fn icon(x: f32, y: f32, side: f32, drawing: Drawing, placeholder: Color) -> Icon {
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing))),
        placeholder,
        placeholder_radius: side * 0.12,
    }
}

fn flat(bounds: Rect, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: bounds.height / 2.0,
        border_width: 0.0,
        tint: color,
        border: color,
    }
}

/// El contenido del widget dentro de `bounds`.
pub fn music_widget(
    look: &WidgetLook,
    bounds: Rect,
    size: WidgetSize,
    props: &MusicWidgetProps<'_>,
) -> WidgetParts {
    let palette = widget_palette(look);
    let place = layout(bounds, size);
    let mut parts = WidgetParts::default();
    // En los estilos de cristal la carátula pierde sus colores.
    let colors = if palette.colorful {
        props.art
    } else {
        [40, 220, 120].map(|alpha| Color {
            alpha,
            ..palette.primary
        })
    };
    let cover = art(colors);
    parts.icons.push(icon(
        place.art.x,
        place.art.y,
        place.art.width,
        cover,
        colors[0],
    ));
    let (x, y, _) = place.title;
    let align = if place.centered {
        TextAlign::Center
    } else {
        TextAlign::Left
    };
    let title_size = if size == WidgetSize::Small {
        13.0
    } else {
        16.0
    };
    for (content, y, text_size, is_bold, color) in [
        (props.title, y, title_size, true, palette.primary),
        (
            props.artist,
            y + title_size + 4.0,
            title_size - 1.0,
            false,
            palette.secondary,
        ),
    ] {
        parts.texts.push(Text {
            x,
            center_y: y,
            content: content.to_owned(),
            size: text_size,
            is_bold,
            color,
            align,
        });
    }
    if let Some(track) = place.progress {
        parts.panels.push(flat(track, palette.line));
        let done = Rect {
            width: (track.width * props.progress.clamp(0.0, 1.0)).max(track.height),
            ..track
        };
        parts.panels.push(flat(done, palette.primary));
    }
    let (center, middle, gap) = place.controls;
    for (index, button) in BUTTONS.into_iter().enumerate() {
        let (side, drawing) = match button {
            MusicHit::Previous => (22.0, skip(palette.primary, false)),
            MusicHit::Next => (22.0, skip(palette.primary, true)),
            MusicHit::PlayPause if props.playing => (24.0, pause(palette.primary)),
            MusicHit::PlayPause => (24.0, play(palette.primary)),
        };
        let at = center + (index as f32 - 1.0) * gap;
        parts.icons.push(icon(
            at - side / 2.0,
            middle - side / 2.0,
            side,
            drawing,
            Color::rgba(0, 0, 0, 0),
        ));
    }
    parts
}
