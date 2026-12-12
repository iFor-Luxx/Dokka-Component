//! Ajusta las rutas de un componente para que compile dentro del proyecto de otra persona.

use crate::catalog::COMPONENTS;

/// `crate::` pasa a ser la carpeta del componente y `dokka_otro::` la del otro componente.
/// Los crates del núcleo no se tocan: siguen siendo dependencias.
pub(crate) fn rewrite(source: &str, name: &str) -> String {
    let mut text = replace_path(
        source,
        "crate::",
        &format!("crate::components::ui::{name}::"),
    );
    for other in COMPONENTS {
        let from = format!("dokka_{}::", other.name);
        let to = format!("crate::components::ui::{}::", other.name);
        text = replace_path(&text, &from, &to);
    }
    text
}

/// Sustituye `from` solo cuando empieza una ruta, no a mitad de otro nombre.
fn replace_path(text: &str, from: &str, to: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(from) {
        out.push_str(&rest[..at]);
        let inside_name = out
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '$');
        out.push_str(if inside_name { from } else { to });
        rest = &rest[at + from.len()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::rewrite;

    #[test]
    fn moves_own_and_sibling_paths() {
        let source = "use crate::props::A;\nuse dokka_slider::B;\nuse dokka_scene::C;";
        assert_eq!(
            rewrite(source, "volume_panel"),
            "use crate::components::ui::volume_panel::props::A;\n\
             use crate::components::ui::slider::B;\n\
             use dokka_scene::C;"
        );
    }

    #[test]
    fn keeps_visibility_and_longer_names() {
        let source = "pub(crate) fn a() { my_crate::b() }";
        assert_eq!(rewrite(source, "switch"), source);
    }
}
