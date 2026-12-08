//! Cabecera de una página de ajustes: tarjeta con icono, título y dos líneas de
//! ayuda, y una X opcional en la esquina para quien no quiera verla.

mod view;

pub use dokka_button::{Liquid, RoundButtonProps, round_button_hit};
pub use view::{
    PageHeader, PageHeaderParts, page_header, page_header_close_bounds, page_header_height,
};
