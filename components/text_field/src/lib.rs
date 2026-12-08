//! Campo de texto de una línea al estilo macOS: texto de ayuda, anillo de foco,
//! selección y botón para borrar.
//!
//! [`TextEdit`] guarda lo escrito, el cursor y la selección; [`text_field`] lo
//! dibuja. Tu aplicación decide quién tiene el foco y le pasa las teclas.

mod edit;
mod view;

pub use edit::TextEdit;
pub use view::{
    TextFieldHit, TextFieldParts, TextFieldProps, text_field, text_field_hit, text_field_index,
};
