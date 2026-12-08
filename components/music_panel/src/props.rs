//! Propiedades del reproductor, sin saber de dónde viene la música.

use dokka_scene::{Icon, Overlay, Panel};

/// Forma del reproductor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MusicStyle {
    /// Barra apaisada con carátula pequeña, avance y todos los controles.
    #[default]
    MiniPlayer,
    /// La carátula llena la tarjeta y los controles van encima.
    Cover,
    /// Cuadro pequeño del Centro de control: sin barra de avance.
    Square,
}

/// Canción en curso.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MusicTrack {
    /// Título.
    pub title: String,
    /// Artista.
    pub artist: String,
    /// Disco; puede ir vacío.
    pub album: String,
    /// Está sonando.
    pub is_playing: bool,
    /// Segundos reproducidos.
    pub position: f32,
    /// Duración en segundos; con 0 no se sabe y la barra queda vacía.
    pub duration: f32,
    /// Orden aleatorio activado.
    pub shuffle: bool,
    /// Repetición activada.
    pub repeat: bool,
}

/// Qué se pulsó.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MusicPanelHit {
    /// Canción anterior.
    Previous,
    /// Reproducir o pausar.
    Toggle,
    /// Canción siguiente.
    Next,
    /// Orden aleatorio.
    Shuffle,
    /// Repetición.
    Repeat,
    /// La barra de avance, con el punto elegido de 0 a 1.
    Seek(f32),
}

/// Lo que hace el cursor sobre el reproductor.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MusicPanelState {
    /// Control bajo el cursor.
    pub hovered: Option<MusicPanelHit>,
    /// Control que se está pulsando o arrastrando.
    pub pressed: Option<MusicPanelHit>,
}

/// Lo que hay que pintar, en este orden.
#[derive(Debug, Clone)]
pub struct MusicPanelParts {
    /// El cristal de la tarjeta.
    pub card: Panel,
    /// La carátula, o su hueco si no hay imagen.
    pub artwork: Icon,
    /// Radio al que se recorta la carátula.
    pub artwork_radius: f32,
    /// Textos, barra y botones. Su fondo es transparente.
    pub content: Overlay,
}
