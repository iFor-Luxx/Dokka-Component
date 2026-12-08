//! Apps en segundo plano, en un solo cristal como el resto de menús de la
//! barra: título, una fila por app (icono real y nombre) con su X para salir
//! de ella y, sin apps, el mensaje de vacío.
//!
//! No abre ni cierra nada: devuelve qué se pulsó.

mod hit;
mod layout;
mod props;
mod view;

pub use hit::{background_hit, background_next};
pub use layout::{BACKGROUND_PANEL_RADIUS, background_size};
pub use props::{BackgroundApp, BackgroundHit};
pub use view::background_panel;
