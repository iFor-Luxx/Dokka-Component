//! Buscar en las opciones sin que importen mayúsculas ni acentos.

use dokka_text_field::TextEdit;

fn plain(letter: char) -> char {
    match letter.to_lowercase().next().unwrap_or(letter) {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        other => other,
    }
}

fn fold(text: &str) -> String {
    text.chars().map(plain).collect()
}

/// Las opciones que coinciden con lo escrito: primero las que empiezan así y
/// después las que lo contienen. Sin nada escrito, todas.
pub fn combo_matches(options: &[&str], typed: &str) -> Vec<usize> {
    let typed = fold(typed.trim());
    let folded: Vec<String> = options.iter().map(|option| fold(option)).collect();
    let starts = (0..folded.len()).filter(|&i| folded[i].starts_with(&typed));
    let holds =
        (0..folded.len()).filter(|&i| !folded[i].starts_with(&typed) && folded[i].contains(&typed));
    starts.chain(holds).collect()
}

/// Completa lo escrito con la primera opción que empiece así y deja
/// seleccionado lo añadido, para que seguir escribiendo lo sustituya. Llámalo
/// después de escribir, no después de borrar.
pub fn combo_complete(options: &[&str], edit: &mut TextEdit) {
    let length = edit.text().chars().count();
    if length == 0 || edit.caret() != length || edit.selection().is_some() {
        return;
    }
    let typed = fold(edit.text());
    if let Some(option) = options.iter().find(|o| fold(o).starts_with(&typed)) {
        *edit = TextEdit::new(*option);
        edit.place(length, false);
        edit.end(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CITIES: [&str; 3] = ["Barcelona", "Bogotá", "Córdoba"];

    #[test]
    fn completes_and_selects_what_it_added() {
        let mut edit = TextEdit::new("bog");
        combo_complete(&CITIES, &mut edit);
        assert_eq!((edit.text(), edit.selection()), ("Bogotá", Some((3, 6))));
    }

    #[test]
    fn finds_without_accents_and_inside_words() {
        assert_eq!(combo_matches(&CITIES, "cor"), vec![2]);
        assert_eq!(combo_matches(&CITIES, "o"), vec![0, 1, 2]);
        assert_eq!(combo_matches(&CITIES, "Lima"), Vec::<usize>::new());
    }
}
