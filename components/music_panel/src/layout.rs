//! Posiciones de cada estilo, compartidas por el dibujo y el hit.

use dokka_scene::{Rect, Size};

use crate::{MusicPanelHit, MusicStyle, MusicTrack};

/// Dónde va cada cosa.
pub(crate) struct Layout {
    pub(crate) radius: f32,
    pub(crate) artwork: Rect,
    pub(crate) artwork_radius: f32,
    /// Izquierda del texto y altura del título y de la segunda línea.
    pub(crate) text: (f32, f32, f32),
    pub(crate) title_size: f32,
    /// Letras que caben en cada línea.
    pub(crate) characters: usize,
    /// Barra de avance, si el estilo la tiene.
    pub(crate) track: Option<Rect>,
    /// Altura de los tiempos.
    pub(crate) times: f32,
    /// Botones con su centro.
    pub(crate) buttons: Vec<(MusicPanelHit, f32, f32)>,
    /// Lado del dibujo de anterior, pausa y siguiente.
    pub(crate) glyph: f32,
}

/// Tamaño de la tarjeta en cada estilo.
pub fn music_panel_size(style: MusicStyle) -> Size {
    let (width, height) = match style {
        MusicStyle::MiniPlayer => (420.0, 116.0),
        MusicStyle::Cover => (320.0, 320.0),
        MusicStyle::Square => (172.0, 172.0),
    };
    Size { width, height }
}

pub(crate) fn layout(style: MusicStyle, bounds: Rect) -> Layout {
    let rect = |x: f32, y: f32, width: f32, height: f32| Rect {
        x: bounds.x + x,
        y: bounds.y + y,
        width,
        height,
    };
    let center = bounds.x + bounds.width / 2.0;
    // Anterior, pausa y siguiente centrados; aleatorio y repetir en los bordes.
    let transport = |y: f32, gap: f32, edge: Option<f32>| {
        let y = bounds.y + y;
        let mut all = vec![
            (MusicPanelHit::Previous, center - gap, y),
            (MusicPanelHit::Toggle, center, y),
            (MusicPanelHit::Next, center + gap, y),
        ];
        if let Some(edge) = edge {
            all.push((MusicPanelHit::Shuffle, bounds.x + edge, y));
            all.push((MusicPanelHit::Repeat, bounds.x + bounds.width - edge, y));
        }
        all
    };
    match style {
        MusicStyle::MiniPlayer => Layout {
            radius: 18.0,
            artwork: rect(14.0, 12.0, 40.0, 40.0),
            artwork_radius: 8.0,
            text: (bounds.x + 64.0, bounds.y + 23.0, bounds.y + 41.0),
            title_size: 14.0,
            characters: 42,
            track: Some(rect(14.0, 61.0, bounds.width - 28.0, 5.0)),
            times: bounds.y + 77.0,
            buttons: transport(94.0, 78.0, Some(30.0)),
            glyph: 22.0,
        },
        MusicStyle::Cover => Layout {
            radius: 22.0,
            artwork: bounds,
            artwork_radius: 22.0,
            text: (bounds.x + 18.0, bounds.y + 212.0, bounds.y + 232.0),
            title_size: 16.0,
            characters: 32,
            track: Some(rect(18.0, 249.0, bounds.width - 36.0, 5.0)),
            times: bounds.y + 266.0,
            buttons: transport(292.0, 62.0, Some(32.0)),
            glyph: 26.0,
        },
        // Medidas del cuadro de música del Centro de control de Tahoe.
        MusicStyle::Square => Layout {
            radius: 40.0,
            artwork: rect(18.0, 18.0, 52.0, 52.0),
            artwork_radius: 15.0,
            text: (bounds.x + 18.0, bounds.y + 90.0, bounds.y + 109.0),
            title_size: 14.0,
            characters: 18,
            track: None,
            times: 0.0,
            buttons: transport(140.0, 48.0, None),
            glyph: 22.0,
        },
    }
}

/// Punto de la barra (0 a 1) que corresponde a `x`; sirve al arrastrar.
pub fn music_panel_progress(style: MusicStyle, bounds: Rect, x: f32) -> Option<f32> {
    let track = layout(style, bounds).track?;
    Some(((x - track.x) / track.width).clamp(0.0, 1.0))
}

/// Qué hay en el punto, si hay canción (atenuados no responden).
pub fn music_panel_hit(
    style: MusicStyle,
    bounds: Rect,
    x: f32,
    y: f32,
    track: Option<&MusicTrack>,
) -> Option<MusicPanelHit> {
    track?;
    let place = layout(style, bounds);
    if let Some(bar) = place.track
        && x >= bar.x
        && x <= bar.x + bar.width
        && (y - bar.y - bar.height / 2.0).abs() <= 8.0
    {
        return music_panel_progress(style, bounds, x).map(MusicPanelHit::Seek);
    }
    let half = place.glyph * 0.8;
    place
        .buttons
        .into_iter()
        .find(|(_, cx, cy)| (x - cx).abs() <= half && (y - cy).abs() <= half)
        .map(|(hit, ..)| hit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_plays_from_its_middle_button() {
        let song = MusicTrack::default();
        for style in [
            MusicStyle::MiniPlayer,
            MusicStyle::Cover,
            MusicStyle::Square,
        ] {
            let size = music_panel_size(style);
            let bounds = Rect {
                x: 0.0,
                y: 0.0,
                width: size.width,
                height: size.height,
            };
            let (_, x, y) = layout(style, bounds).buttons[1];
            let hit = music_panel_hit(style, bounds, x, y, Some(&song));
            assert_eq!(hit, Some(MusicPanelHit::Toggle));
            assert_eq!(music_panel_hit(style, bounds, x, y, None), None);
        }
    }
}
