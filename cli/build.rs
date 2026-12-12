//! Mete el código de `components/` dentro del programa: así `dokka add` copia
//! exactamente los mismos archivos que se previsualizan, sin una segunda copia.

use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let components = Path::new(&env::var("CARGO_MANIFEST_DIR")?).join("../components");
    println!("cargo::rerun-if-changed={}", components.display());

    let mut table = String::from("pub(crate) const COMPONENTS: &[Component] = &[\n");
    for dir in sorted(&components)? {
        let name = file_name(&dir)?;
        let manifest = fs::read_to_string(dir.join("Cargo.toml"))?;
        let (core, uses) = dependencies(&manifest, &name);
        writeln!(
            table,
            "    Component {{ name: {name:?}, core: &{core:?}, uses: &{uses:?}, files: &["
        )?;
        let src = dir.join("src");
        for file in rust_files(&src)? {
            let relative = file
                .strip_prefix(&src)?
                .to_string_lossy()
                .replace('\\', "/");
            let absolute = file.to_string_lossy();
            writeln!(table, "        ({relative:?}, include_str!({absolute:?})),")?;
        }
        table.push_str("    ] },\n");
    }
    table.push_str("];\n");

    fs::write(
        Path::new(&env::var("OUT_DIR")?).join("components.rs"),
        table,
    )?;
    Ok(())
}

/// Dependencias del `Cargo.toml` de un componente: crates del núcleo y otros componentes.
fn dependencies(manifest: &str, name: &str) -> (Vec<String>, Vec<String>) {
    const CORE: [&str; 6] = [
        "dokka-scene",
        "dokka-theme",
        "dokka-model",
        "dokka-icons",
        "dokka-liquid",
        "dokka-glass",
    ];
    let (mut core, mut uses) = (Vec::new(), Vec::new());
    let mut inside = false;
    for line in manifest.lines() {
        if line.starts_with('[') {
            inside = line.trim() == "[dependencies]";
            continue;
        }
        if !inside || !line.starts_with("dokka-") {
            continue;
        }
        let end = line.find(|c: char| !c.is_ascii_lowercase() && c != '-');
        let krate = &line[..end.unwrap_or(line.len())];
        if CORE.contains(&krate) {
            core.push(krate.to_owned());
        } else if let Some(other) = krate.strip_prefix("dokka-") {
            let other = other.replace('-', "_");
            if other != name {
                uses.push(other);
            }
        }
    }
    (core, uses)
}

fn sorted(dir: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut entries = fs::read_dir(dir)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()?;
    entries.sort();
    Ok(entries)
}

fn rust_files(dir: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut files = Vec::new();
    for path in sorted(dir)? {
        if path.is_dir() {
            files.extend(rust_files(&path)?);
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    Ok(files)
}

fn file_name(path: &Path) -> Result<String, Box<dyn Error>> {
    let name = path.file_name().ok_or("carpeta sin nombre")?;
    Ok(name.to_string_lossy().into_owned())
}
