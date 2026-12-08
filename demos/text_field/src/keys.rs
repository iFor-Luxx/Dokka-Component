//! De la tecla al texto.

use dokka_text_field::TextEdit;

const MAX_CHARACTERS: usize = 80;

/// Aplica la tecla; `false` si no era para el campo.
pub(crate) fn apply(edit: &mut TextEdit, key: &str) -> bool {
    let (extend, name) = match key.strip_prefix("Shift+") {
        Some(name) => (true, name),
        None => (false, key),
    };
    match name {
        "Backspace" => edit.backspace(),
        "Delete" => edit.delete(),
        "ArrowLeft" => edit.left(extend),
        "ArrowRight" => edit.right(extend),
        "Home" => edit.home(extend),
        "End" => edit.end(extend),
        "Ctrl+a" | "Ctrl+A" => edit.select_all(),
        _ if name.chars().count() == 1 => {
            if edit.text().chars().count() < MAX_CHARACTERS || edit.selection().is_some() {
                edit.insert(name);
            }
        }
        _ => return false,
    }
    true
}
