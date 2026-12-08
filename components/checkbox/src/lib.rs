//! Casilla de verificación y botón de opción como los de macOS, con su texto
//! a la derecha. La casilla es cuadrada y puede quedar a medias; el botón de
//! opción es redondo y de un grupo solo se elige uno.

mod state;
mod view;

pub use state::{CheckState, check_group_state};
pub use view::{checkbox, checkbox_hit, radio_button};
