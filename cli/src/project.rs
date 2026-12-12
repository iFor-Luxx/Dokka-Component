//! El proyecto donde se ejecuta `dokka`: sus dependencias y su carpeta `src/components/`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use crate::catalog::Component;
use crate::rewrite::rewrite;

const REPOSITORY: &str = "https://github.com/iFor-Luxx/Dokka-Component";

pub(crate) struct Project {
    root: PathBuf,
    /// `src/lib.rs` si existe; si no, `src/main.rs`.
    entry: PathBuf,
}

impl Project {
    /// Abre la carpeta actual y comprueba todo antes de escribir nada.
    pub(crate) fn open() -> Result<Self, String> {
        let root = env::current_dir().map_err(|e| e.to_string())?;
        let manifest = fs::read_to_string(root.join("Cargo.toml"))
            .map_err(|_| "Aquí no hay un Cargo.toml. Entra en la carpeta de tu proyecto.")?;
        if !manifest.contains("[package]") {
            return Err(
                "Ese Cargo.toml es de un workspace. Entra en la carpeta de un crate.".into(),
            );
        }
        let modern = manifest.lines().any(|line| {
            let line = line.trim();
            line.starts_with("edition") && (line.contains("2024") || line.contains("workspace"))
        });
        if !modern {
            return Err("Los componentes necesitan edition = \"2024\" en tu Cargo.toml.".into());
        }
        let entry = ["src/lib.rs", "src/main.rs"]
            .iter()
            .map(|file| root.join(file))
            .find(|file| file.is_file())
            .ok_or("No encuentro src/lib.rs ni src/main.rs.")?;
        if root.join("src/components.rs").exists() {
            return Err(
                "Ya tienes src/components.rs; dokka necesita la carpeta src/components/.".into(),
            );
        }
        Ok(Self { root, entry })
    }

    /// Añade al `Cargo.toml` los crates del núcleo.
    pub(crate) fn add_crates(&self, crates: &[&str]) -> Result<(), String> {
        let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let status = Command::new(cargo)
            .current_dir(&self.root)
            .args(["add", "--quiet", "--git", REPOSITORY])
            .args(crates)
            .status()
            .map_err(|e| format!("No pude ejecutar cargo: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err("«cargo add» falló; no se ha copiado ningún componente.".into())
        }
    }

    /// Crea `src/components/ui/` y declara los módulos, si aún no están.
    pub(crate) fn prepare(&self) -> Result<(), String> {
        let folder = self.root.join("src/components");
        let ui = folder.join("ui");
        fs::create_dir_all(&ui).map_err(|e| e.to_string())?;
        let index = folder.join("mod.rs");
        if !index.exists() {
            write(&index, "//! Carpeta de componentes del proyecto.\n")?;
        }
        let ui_index = ui.join("mod.rs");
        if !ui_index.exists() {
            write(
                &ui_index,
                "//! Componentes de Dokka Components UI, añadidos con `dokka add`.\n\
                 //! No se editan, no se crean otros aquí y no se borran: se usan tal cual.\n",
            )?;
        }
        let rules = self.root.join("AGENTS.md");
        if !rules.exists() {
            write(&rules, include_str!("../reglas.md"))?;
            println!("+ AGENTS.md (las reglas de uso, para tu asistente de IA)");
        }
        declare(&index, "ui", "pub mod ui;\n")?;
        declare(&self.entry, "components", "mod components;\n")
    }

    /// Copia un componente. Devuelve `false` si ya estaba y no se pidió reemplazarlo.
    pub(crate) fn copy(&self, component: &Component, overwrite: bool) -> Result<bool, String> {
        let folder = self.root.join("src/components/ui").join(component.name);
        let copied = overwrite || !folder.exists();
        if copied {
            for (path, source) in component.files {
                let path = if *path == "lib.rs" { "mod.rs" } else { path };
                let target = folder.join(path);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                write(&target, &rewrite(source, component.name))?;
            }
        }
        // El código sin usar todavía no debe llenar tu compilación de avisos.
        let line = format!(
            "#[allow(dead_code, unused_imports)]\npub mod {};\n",
            component.name
        );
        declare(
            &self.root.join("src/components/ui/mod.rs"),
            component.name,
            &line,
        )?;
        Ok(copied)
    }
}

/// Añade `text` al final del archivo salvo que el módulo `name` ya esté declarado.
fn declare(file: &Path, name: &str, text: &str) -> Result<(), String> {
    let mut content = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let wanted = format!("mod {name};");
    let declared = content
        .lines()
        .map(str::trim)
        .any(|line| !line.starts_with("//") && line.ends_with(&wanted));
    if declared {
        return Ok(());
    }
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(text);
    write(file, &content)
}

fn write(file: &Path, content: &str) -> Result<(), String> {
    fs::write(file, content).map_err(|e| format!("{}: {e}", file.display()))
}
