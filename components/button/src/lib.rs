//! Botón de esquinas suaves (principal, secundario o destructivo) y botón
//! redondo translúcido para cerrar o volver (`round_button`).
//!
//! Recibe su zona y si el cursor está encima o pulsando; devuelve la píldora y su
//! etiqueta, o el círculo y su dibujo. No guarda estado ni sabe qué hace al pulsarlo.

mod props;
mod round_glyphs;
mod round_props;
mod round_view;
mod view;

pub use props::{ButtonProps, ButtonSize, ButtonStyle};
pub use round_props::{RoundButtonProps, RoundGlyph};
pub use round_view::{round_button, round_button_hit, round_button_side};
pub use view::{button, button_height, button_hit};
