//! Filtrar mientras se escribe, sin distinguir mayúsculas ni tildes.

fn plain(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|letter| match letter {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            other => other,
        })
        .collect()
}

/// `true` si `label` contiene lo escrito; sin nada escrito, siempre.
pub fn search_matches(label: &str, query: &str) -> bool {
    plain(label).contains(&plain(query.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_case_and_accents() {
        assert!(search_matches("Batería", "TERIA"));
        assert!(search_matches("Dock", ""));
        assert!(!search_matches("Dock", "atajo"));
    }
}
