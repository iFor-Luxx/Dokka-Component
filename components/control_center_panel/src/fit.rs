//! Ajuste del texto de las cápsulas a su ancho: primero se reduce un poco la
//! letra y, si aún no cabe, se corta con "…". El ancho se estima por letra,
//! porque el componente no sabe con qué fuente se pintará.

/// Ancho aproximado de una letra, en proporción al tamaño.
fn advance(letter: char) -> f32 {
    match letter {
        'i' | 'l' | 'j' | 'I' | '.' | ',' | ':' | ';' | '\'' | '!' | '|' => 0.27,
        'f' | 't' | 'r' | ' ' | '-' | '(' | ')' => 0.37,
        'm' | 'w' | 'M' | 'W' | '…' => 0.84,
        _ if letter.is_uppercase() => 0.66,
        _ => 0.55,
    }
}

fn width(text: &str, size: f32, bold: bool) -> f32 {
    let weight = if bold { 1.04 } else { 1.0 };
    text.chars().map(advance).sum::<f32>() * size * weight
}

/// El texto y el tamaño con que cabe en `space`, sin bajar de `smallest`.
pub(crate) fn fit(text: &str, space: f32, size: f32, smallest: f32, bold: bool) -> (String, f32) {
    let natural = width(text, size, bold);
    if natural <= space {
        return (text.to_owned(), size);
    }
    let smaller = (size * space / natural).max(smallest);
    if width(text, smaller, bold) <= space + 0.5 {
        return (text.to_owned(), smaller);
    }
    let mut kept = text.to_owned();
    while !kept.is_empty() && width(&format!("{kept}…"), smaller, bold) > space {
        kept.pop();
    }
    kept.truncate(kept.trim_end().len());
    kept.push('…');
    (kept, smaller)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_shrinks_before_cutting() {
        let (whole, size) = fit("Preferencias", 68.0, 12.0, 11.0, true);
        assert_eq!(whole, "Preferencias");
        assert!((11.0..12.0).contains(&size));
        let (cut, _) = fit("Red de la casa de campo", 68.0, 12.0, 11.0, true);
        assert!(cut.ends_with('…'));
    }
}
