//! Barra superior completa: logo y nombre de la app a la izquierda; a la
//! derecha el aviso de actualización, los iconos de estado y la hora. Es
//! transparente y de cada icono cuelga su panel, uno a la vez.
//!
//! Se instala con los paneles que abre. Tu aplicación guarda un `MenubarOpen`,
//! decide qué panel corresponde a cada icono y lo coloca con `menubar_anchor`.

mod battery;
mod clock;
mod item;
mod language;
mod menu;
mod motion;
mod open;
pub mod panels;
mod props;
mod update;
mod veil;
mod view;

pub use motion::MenubarMotion;
pub use open::{MenubarOpen, menubar_anchor};
pub use props::{MenubarEntry, MenubarHit, MenubarProps};
pub use veil::{MenubarBackdrop, MenubarStyle, menubar_backdrop};
pub use view::{menubar, menubar_cell, menubar_cells, menubar_hit, menubar_size};
