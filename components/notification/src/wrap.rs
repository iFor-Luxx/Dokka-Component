//! Reparto de un texto en líneas.

use crate::Measure;

/// Parte `text` en líneas de `width` como mucho; si pasa de `lines`, la última
/// acaba en puntos suspensivos.
pub(crate) fn wrap(
    text: &str,
    width: f32,
    lines: usize,
    size: f32,
    bold: bool,
    measure: &Measure,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let longer = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if line.is_empty() || measure(&longer, size, bold) <= width {
            line = longer;
        } else {
            out.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    let cut = out.len() > lines;
    out.truncate(lines);
    let count = out.len();
    for (index, line) in out.iter_mut().enumerate() {
        let last_cut = cut && index + 1 == count;
        if !last_cut && measure(line, size, bold) <= width {
            continue;
        }
        while !line.is_empty() && measure(&format!("{line}…"), size, bold) > width {
            line.pop();
        }
        line.truncate(line.trim_end().len());
        line.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ten(text: &str, _: f32, _: bool) -> f32 {
        text.chars().count() as f32 * 10.0
    }

    #[test]
    fn long_text_ends_with_an_ellipsis() {
        let lines = wrap("uno dos tres cuatro cinco", 80.0, 2, 13.0, false, &ten);
        assert_eq!(lines, vec!["uno dos", "tres…"]);
    }
}
