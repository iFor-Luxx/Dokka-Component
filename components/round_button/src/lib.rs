//! Botón redondo translúcido para cerrar o volver.
//!
//! Recibe su zona y si el cursor está encima o pulsando; devuelve el círculo y su
//! dibujo. No sabe qué cierra ni a dónde vuelve.

mod glyphs;
mod props;
mod view;

pub use props::{RoundButtonProps, RoundGlyph};
pub use view::{round_button, round_button_hit, round_button_side};
