//! Dock: la barra de apps con lupa al pasar el cursor, puntos de app abierta,
//! separador, ventanas minimizadas y la etiqueta del icono señalado.
//!
//! Al ocultarse el dock queda una línea en el borde (`home_line`).
//!
//! No guarda estado ni anima: tu aplicación le da los iconos, dónde está el
//! cursor y, si quiere el salto al abrir, cuánto sube cada uno.

mod dot;
mod home_line;
mod icon;
mod magnifier;
mod props;
mod separator;
mod thumbnail;
mod view;

pub use home_line::{home_line, home_line_bounds, home_line_touch};

pub use props::{DockItem, DockLayout, DockProps};
pub use view::{dock, dock_hit, dock_layout};
