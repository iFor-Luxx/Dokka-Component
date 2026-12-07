//! Ventana de actualización: buscando, novedades, descarga, instalación, al día
//! y error.
//!
//! Recibe el estado y el nombre de tu aplicación; no busca ni descarga nada.

mod props;
mod texts;
mod view;

pub use props::{UpdateState, UpdateWindowProps};
pub use view::{update_window, update_window_footer, update_window_size};
