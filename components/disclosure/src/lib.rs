//! Mostrar y ocultar detalles, como en macOS.
//!
//! - [`disclosure_triangle`]: una flecha con su texto, que gira al abrir.
//! - [`disclosure_button`]: un cuadrado redondeado de cristal junto al control
//!   que amplía.
//! - [`disclosure_group`]: una tarjeta que se abre por su título.
//!
//! Todas reciben `open`, de 0 (cerrado) a 1 (abierto): tu aplicación lo anima
//! (por ejemplo con `Glide`) y recorta el contenido a lo que haya salido.

mod view;

pub use dokka_liquid::{Glide, Liquid};
pub use view::{
    BUTTON_SIDE, GROUP_HEADER, GroupParts, disclosure_button, disclosure_group, disclosure_triangle,
};
