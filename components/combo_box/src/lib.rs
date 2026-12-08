//! Casilla donde se escribe lo que se quiera o se elige de una lista, como el
//! combo box de macOS. Lo escrito a mano no se añade a la lista.
//!
//! [`combo_box`] dibuja la casilla con su botón, [`combo_list`] la lista de
//! debajo, [`combo_matches`] filtra y [`combo_complete`] autocompleta. Lo
//! escrito se guarda en un [`TextEdit`].

mod complete;
mod field;
mod list;

pub use complete::{combo_complete, combo_matches};
pub use dokka_text_field::TextEdit;
pub use field::{COMBO_HEIGHT, ComboHit, ComboParts, ComboProps, combo_box, combo_hit};
pub use list::{COMBO_ROWS, ComboList, combo_list, combo_list_hit, combo_scroll};
