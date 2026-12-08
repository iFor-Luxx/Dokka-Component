//! Menú de opciones al estilo macOS (el "pop-up button"): la casilla muestra la
//! opción elegida y al pulsarla el menú se abre encima, con esa opción justo en
//! su sitio.
//!
//! No guarda estado: tu aplicación le da las opciones, cuál está elegida y cuál
//! resaltada, y decide cuándo abrirlo.

mod layout;
mod view;

pub use layout::{
    DROPDOWN_LIST_HEIGHT, DROPDOWN_LIST_RADIUS, dropdown_list_hit, dropdown_list_menu_bounds,
};
pub use view::{DropdownListProps, dropdown_list_button, dropdown_list_menu};
