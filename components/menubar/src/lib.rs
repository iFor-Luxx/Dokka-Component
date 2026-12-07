//! Barra superior completa: logo y nombre de la app a la izquierda; a la
//! derecha el aviso de actualización, los iconos de estado y la hora.
//!
//! No guarda estado ni abre paneles: tu aplicación le dice qué hay bajo el
//! cursor y decide qué colgar de cada icono.

mod battery;
mod clock;
mod item;
mod language;
mod menu;
mod props;
mod update;
mod view;

pub use props::{MenubarEntry, MenubarHit, MenubarProps};
pub use view::{menubar, menubar_cells, menubar_hit, menubar_size};
