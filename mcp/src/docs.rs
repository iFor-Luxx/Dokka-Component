//! La documentación que sirve el MCP. Sale de `public/llms.txt` y del ejemplo
//! `separado`, los mismos que publica el sitio: aquí no se escribe nada a mano.

const LLMS: &str = include_str!("../../public/llms.txt");
const APP_CORE: &str = include_str!("../../dokka-ui/examples/separado/app_core.rs");
const UI: &str = include_str!("../../dokka-ui/examples/separado/ui.rs");
const MAIN: &str = include_str!("../../dokka-ui/examples/separado/main.rs");

pub(crate) struct Component {
    pub(crate) slug: String,
    pub(crate) name: String,
    pub(crate) summary: String,
    pub(crate) text: String,
}

fn llms() -> String {
    LLMS.replace("\r\n", "\n")
}

/// Un bloque `## título` completo, sin el título.
fn section(text: &str, title: &str) -> String {
    let marker = format!("\n## {title}\n");
    let Some((_, rest)) = text.split_once(&marker) else {
        return String::new();
    };
    // Dentro de un bloque de código no hay líneas que empiecen por "## ".
    rest.split("\n## ").next().unwrap_or(rest).trim().to_owned()
}

/// Las reglas que una IA no debe saltarse.
pub(crate) fn rules() -> String {
    let text = llms();
    let usage = section(&text, "Cómo se usa");
    let usage = usage
        .split("Estructura recomendada")
        .next()
        .unwrap_or(&usage)
        .trim();
    format!("{usage}\n\n{}", section(&text, "Notas para generar código"))
}

pub(crate) fn components() -> Vec<Component> {
    let text = llms();
    let mut found = Vec::new();
    for block in text.split("\n### ").skip(1) {
        // El último componente de una familia acaba donde empieza la siguiente.
        let block = block.split("\n## ").next().unwrap_or(block).trim();
        let Some(slug) = block.lines().find_map(|line| {
            line.strip_prefix("`use crate::components::ui::")?
                .strip_suffix(";`")
        }) else {
            continue;
        };
        let mut lines = block.lines().filter(|line| !line.is_empty());
        let name = lines.next().unwrap_or(slug).to_owned();
        let summary = lines.next().unwrap_or_default().to_owned();
        found.push(Component {
            slug: slug.to_owned(),
            name,
            summary,
            text: format!("### {block}"),
        });
    }
    found
}

/// El código de la librería, escrito para un proyecto con los componentes instalados:
/// la base son sus crates y cada componente vive en `components/ui/`.
fn to_project(code: &str) -> String {
    let mut text = code.replace("\r\n", "\n");
    for (from, to) in [
        ("dokka_ui::win::composition", "dokka_win_composition"),
        ("dokka_ui::win::surface", "dokka_win_surface"),
        ("dokka_ui::win::text", "dokka_win_text"),
        ("dokka_ui::scene", "dokka_scene"),
        ("dokka_ui::theme", "dokka_theme"),
        ("dokka_ui::icons", "dokka_icons"),
        ("dokka_ui::model", "dokka_model"),
        ("dokka_ui::liquid", "dokka_liquid"),
        ("dokka_ui::", "crate::components::ui::"),
        ("`dokka_ui`", "`components::ui`"),
    ] {
        text = text.replace(from, to);
    }
    text
}

/// Los archivos de una app nueva: ruta y contenido. Las dependencias y el componente de
/// ejemplo los añade `dokka` después.
pub(crate) fn base_project(name: &str) -> [(&'static str, String); 4] {
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n\n[workspace]\n"
    );
    [
        ("Cargo.toml", manifest),
        ("src/app_core.rs", to_project(APP_CORE)),
        ("src/ui.rs", to_project(UI)),
        ("src/main.rs", to_project(MAIN)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_component_comes_with_its_example() {
        let all = components();
        assert!(all.len() >= 50, "solo {}", all.len());
        for component in &all {
            assert!(
                component.text.contains("pub fn ejemplo"),
                "{} no trae ejemplo",
                component.slug
            );
            assert!(!component.summary.is_empty(), "{}", component.slug);
        }
    }

    #[test]
    fn rules_and_project_are_complete() {
        let rules = rules();
        assert!(rules.contains("No edites, crees ni borres componentes"));
        assert!(rules.contains("Reglas"));
        let files = base_project("mi-app");
        assert!(files[2].1.contains("crate::components::ui::switch"));
        assert!(files.iter().all(|(_, text)| !text.contains("dokka_ui")));
    }
}
