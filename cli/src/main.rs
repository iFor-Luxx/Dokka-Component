//! `dokka`: copia componentes de Dokka Components UI al proyecto actual.

mod catalog;
mod project;
mod rewrite;

use std::env;
use std::process::ExitCode;

use catalog::COMPONENTS;
use project::Project;

/// La base que todo proyecto necesita: la escena, el tema, los iconos, los modelos, el motor
/// líquido, el cristal y el pintor de Windows (compositor, ventana y texto).
const BASE: [&str; 9] = [
    "dokka-scene",
    "dokka-theme",
    "dokka-icons",
    "dokka-model",
    "dokka-liquid",
    "dokka-glass",
    "dokka-win-composition",
    "dokka-win-surface",
    "dokka-win-text",
];

const HELP: &str = "dokka: añade componentes de Dokka Components UI a tu proyecto

  dokka add <componente>...   copia componentes a src/components/ui/ y añade sus bases
  dokka add --all             copia todos
  dokka init                  prepara el proyecto y deja AGENTS.md con las reglas
  dokka list                  muestra los componentes

  --overwrite                 reemplaza un componente que ya copiaste (pierdes tus cambios)";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args.split_first() {
        Some((command, rest)) if command == "add" => add(rest),
        Some((command, [])) if command == "init" => init(),
        Some((command, [])) if command == "list" => {
            for component in COMPONENTS {
                println!("{}", component.name);
            }
            Ok(())
        }
        None => {
            println!("{HELP}");
            Ok(())
        }
        Some((command, _)) if command == "--help" || command == "-h" => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(HELP.into()),
    }
}

fn init() -> Result<(), String> {
    let project = Project::open()?;
    project.add_crates(&BASE)?;
    project.prepare()?;
    println!("Listo. Ahora añade componentes: dokka add switch");
    Ok(())
}

fn add(args: &[String]) -> Result<(), String> {
    let (flags, mut names): (Vec<String>, Vec<String>) =
        args.iter().cloned().partition(|a| a.starts_with('-'));
    if let Some(unknown) = flags.iter().find(|f| *f != "--all" && *f != "--overwrite") {
        return Err(format!("Opción desconocida: {unknown}"));
    }
    if flags.iter().any(|f| f == "--all") {
        names = COMPONENTS.iter().map(|c| c.name.to_owned()).collect();
    }
    if names.is_empty() {
        return Err("Di qué componente quieres, por ejemplo: dokka add switch".into());
    }
    let overwrite = flags.iter().any(|f| f == "--overwrite");

    let components = catalog::resolve(&names)?;
    let project = Project::open()?;
    let mut crates: Vec<&str> = BASE.to_vec();
    crates.extend(components.iter().flat_map(|c| c.core.iter().copied()));
    crates.sort_unstable();
    crates.dedup();
    project.add_crates(&crates)?;
    project.prepare()?;
    for component in &components {
        if project.copy(component, overwrite)? {
            println!("+ src/components/ui/{}", component.name);
        } else {
            println!(
                "= src/components/ui/{} ya existe, no lo toco",
                component.name
            );
        }
    }
    Ok(())
}
