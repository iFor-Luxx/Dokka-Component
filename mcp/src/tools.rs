//! Las tres funciones que se le ofrecen a la IA.

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use crate::docs;

pub(crate) fn list() -> Value {
    json!([
        {
            "name": "crear_proyecto",
            "description": "Paso 1. Crea una app de Windows nueva que ya compila, con la \
                            componente de ejemplo instalado en src/components/ui/. Úsala en vez de escribir el proyecto a mano.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "carpeta": {
                        "type": "string",
                        "description": "Ruta completa de una carpeta nueva o vacía."
                    }
                },
                "required": ["carpeta"]
            }
        },
        {
            "name": "listar_componentes",
            "description": "Paso 2. Lista los componentes que hay y para qué sirve cada uno.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "ver_componente",
            "description": "Paso 3. Da el comando de instalación, el ejemplo que compila y las firmas de un componente. \
                            Llámala antes de usarlo: no inventes funciones.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "nombre": {
                        "type": "string",
                        "description": "El nombre que da listar_componentes, como switch."
                    }
                },
                "required": ["nombre"]
            }
        }
    ])
}

/// El texto de la respuesta, o el motivo del fallo.
pub(crate) fn call(name: &str, arguments: &Value) -> Result<String, String> {
    let argument = |key: &str| {
        arguments
            .get(key)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| format!("Falta `{key}`."))
    };
    match name {
        "crear_proyecto" => create_project(Path::new(argument("carpeta")?)),
        "listar_componentes" => Ok(list_components()),
        "ver_componente" => show_component(argument("nombre")?),
        _ => Err(format!("No existe la función `{name}`.")),
    }
}

fn list_components() -> String {
    let lines: Vec<String> = docs::components()
        .iter()
        .map(|c| format!("- `{}`: {}", c.slug, c.summary))
        .collect();
    format!(
        "Componentes (usa el nombre con ver_componente):\n\n{}",
        lines.join("\n")
    )
}

fn show_component(wanted: &str) -> Result<String, String> {
    // Se acepta "Segmented Control", "segmented-control" o "segmented_control".
    let slug = wanted.trim().to_lowercase().replace([' ', '-'], "_");
    let components = docs::components();
    let Some(found) = components.iter().find(|c| c.slug == slug) else {
        let near: Vec<&str> = components
            .iter()
            .filter(|c| c.slug.contains(&slug) || c.name.to_lowercase().contains(wanted))
            .map(|c| c.slug.as_str())
            .collect();
        return Err(if near.is_empty() {
            format!("No hay un componente `{wanted}`. Mira listar_componentes y no lo inventes.")
        } else {
            format!("No hay `{wanted}`. Parecidos: {}.", near.join(", "))
        });
    };
    Ok(format!(
        "Cómo ponerlo:\n1. Instálalo: `dokka add {slug}`.\n2. Guarda el ejemplo en \
         `src/{slug}.rs`.\n3. Añade `mod {slug};` en `src/main.rs`.\n4. En `src/ui.rs`, dentro de \
         `scene`, llama a `crate::{slug}::ejemplo(theme, &mut scene);`.\n5. Ejecuta `cargo \
         build`.\n\nEl componente queda en `src/components/ui/{slug}/`: no lo edites, no lo \
         copies ni lo borres.\n\n{}",
        found.text
    ))
}

/// Nombre de paquete válido a partir del nombre de la carpeta.
fn package_name(folder: &Path) -> String {
    let name: String = folder
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let name = name.trim_matches('-');
    if name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        name.to_owned()
    } else {
        "mi-app".to_owned()
    }
}

fn create_project(folder: &Path) -> Result<String, String> {
    if !folder.is_absolute() {
        return Err("Da la ruta completa de la carpeta.".to_owned());
    }
    // Nunca se escribe encima de algo que ya existe.
    if folder.exists() && fs::read_dir(folder).map_or(true, |mut entries| entries.next().is_some())
    {
        return Err(format!(
            "`{}` ya tiene archivos. Da una carpeta nueva o vacía.",
            folder.display()
        ));
    }
    let files = docs::base_project(&package_name(folder));
    let fail = |error: std::io::Error| format!("No se pudo escribir: {error}");
    fs::create_dir_all(folder.join("src")).map_err(fail)?;
    for (path, text) in files {
        fs::write(folder.join(path), text).map_err(fail)?;
    }
    // El componente del ejemplo lo instala el comando `dokka`, si está en el equipo.
    let dokka = |args: &[&str]| {
        Command::new("dokka")
            .current_dir(folder)
            .args(args)
            .status()
            .is_ok_and(|status| status.success())
    };
    let next = if dokka(&["init"]) && dokka(&["add", "switch"]) {
        "Ya está instalado el componente `switch` en `src/components/ui/`.".to_owned()
    } else {
        "Falta instalar el comando `dokka` (`cargo install --git \
         https://github.com/iFor-Luxx/Dokka-Component.git dokka`). Después, en esa carpeta: \
         `dokka init` y `dokka add switch`."
            .to_owned()
    };
    Ok(format!(
        "Proyecto creado en `{}`.\n\n{next}\n\nEjecuta `cargo run` en esa carpeta: abre una \
         ventana con un interruptor.\n\n- `src/app_core.rs`: la lógica. Aquí no se importa nada \
         de `components::ui`.\n- `src/ui.rs`: la interfaz, solo con componentes de la librería.\n\
         - `src/main.rs`: las conecta.\n- `src/components/ui/`: los componentes. No se editan, no \
         se crean otros ni se borran; cada uno nuevo se instala con `dokka add <nombre>`.",
        folder.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_component_however_it_is_written() {
        for name in [
            "segmented_control",
            "Segmented Control",
            "segmented-control",
        ] {
            assert!(show_component(name).is_ok(), "{name}");
        }
        assert!(show_component("inventado").is_err());
    }

    #[test]
    fn never_writes_over_a_folder_with_files() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(create_project(here).is_err());
        assert!(create_project(Path::new("relativa")).is_err());
    }
}
