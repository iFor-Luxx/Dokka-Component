//! Dock: la barra de apps con lupa al pasar el cursor, puntos de app abierta,
//! separador, ventanas minimizadas y la etiqueta del icono señalado.
//!
//! No guarda estado ni anima: tu aplicación le da los iconos, dónde está el
//! cursor y, si quiere el salto al abrir, cuánto sube cada uno.

mod magnifier;
mod props;
mod view;

pub use props::{DockItem, DockLayout, DockProps};
pub use view::{dock, dock_hit, dock_layout};
