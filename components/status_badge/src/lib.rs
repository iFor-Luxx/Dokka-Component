//! Insignia de estado: círculo verde con un check o naranja con un aviso.
//!
//! Es un solo icono dibujado con formas, para pantallas de "listo" o de error.

mod glyphs;
mod props;
mod view;

pub use props::StatusKind;
pub use view::{status_badge, status_badge_side};
