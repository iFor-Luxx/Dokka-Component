//! Reparto de un texto en líneas.

use crate::Measure;

/// Parte `text` en líneas de `width` como mucho.
pub(crate) fn wrap(text: &str, width: f32, bold: bool, measure: &Measure) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let longer = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if line.is_empty() || measure(&longer, 13.0, bold) <= width {
            line = longer;
        } else {
            out.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}
