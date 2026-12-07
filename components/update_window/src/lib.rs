//! Ventana de actualización: buscando, novedades, descarga, instalación, al día
//! y error.
//!
//! Recibe el estado y el nombre de tu aplicación; no busca ni descarga nada.

mod app_mark;
mod footer;
mod notes;
mod props;
mod texts;
mod view;

pub use footer::{FooterControl, FooterProps, window_footer_hit};
pub use notes::{release_notes_max_scroll, release_notes_scroll_step};
pub use props::{UpdateState, UpdateWindowProps};
pub use view::{update_window, update_window_footer, update_window_size};
