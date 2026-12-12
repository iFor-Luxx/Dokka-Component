//! Menú desplegable: un botón se convierte en una lista corta de acciones, con
//! separadores y acciones de peligro, en dos estilos (ver [`DropdownStyle`]).
//!
//! No guarda estado: tu aplicación le da las acciones y cuál está resaltada,
//! decide cuándo abrirlo y qué hace cada una.
//!
//! La apertura del estilo compacto (el botón que se convierte en gota y cae como menú) se calcula
//! con [`DropdownDrop`] y se convierte en escena con [`dropdown_morph`]: el cristal con su
//! contorno y las acciones con su escala y opacidad. La app solo las coloca.

mod drop;
mod layout;
mod morph;
mod props;
mod view;

pub use drop::{DropFrame, DropdownDrop};
pub use layout::{dropdown_menu_bounds, dropdown_menu_hit, dropdown_menu_next, dropdown_menu_size};
pub use morph::{DropdownMorph, dropdown_morph};
pub use props::{DropdownItem, DropdownRow, DropdownStyle, IconBuilder};
pub use view::dropdown_menu;
