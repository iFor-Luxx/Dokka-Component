//! Reproductor de música, como los de macOS Tahoe, en tres estilos: la barra
//! del MiniPlayer, la carátula grande con los controles encima y el cuadro del
//! Centro de control.
//!
//! No reproduce nada: recibe la canción y su avance, y devuelve qué se pulsó.
//! Se pinta en orden: el cristal, la carátula recortada a su radio y, encima,
//! el contenido. Sin canción, los controles salen atenuados.
//!
//! Al estilo grande pásale la carátula preparada con [`music_panel_cover`].

mod cover;
mod icons;
mod layout;
mod props;
mod view;

pub use cover::music_panel_cover;
pub use icons::MusicPanelIcons;
pub use layout::{music_panel_hit, music_panel_progress, music_panel_size};
pub use props::{MusicPanelHit, MusicPanelParts, MusicPanelState, MusicStyle, MusicTrack};
pub use view::music_panel;
