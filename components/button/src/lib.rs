//! Botón en forma de píldora: principal, secundario o destructivo.
//!
//! Recibe su zona y si el cursor está encima o pulsando; devuelve la píldora y su
//! etiqueta. No guarda estado ni sabe qué hace al pulsarlo.

mod props;
mod view;

pub use props::{ButtonProps, ButtonSize, ButtonStyle};
pub use view::{button, button_height, button_hit};
