//! Los componentes que lleva el programa y cómo se resuelven sus dependencias.

/// Un componente tal como está en el repositorio.
pub(crate) struct Component {
    pub(crate) name: &'static str,
    /// Crates del núcleo que hay que añadir al proyecto.
    pub(crate) core: &'static [&'static str],
    /// Otros componentes que usa; se copian con él.
    pub(crate) uses: &'static [&'static str],
    /// Ruta dentro de `src/` y contenido de cada archivo.
    pub(crate) files: &'static [(&'static str, &'static str)],
}

include!(concat!(env!("OUT_DIR"), "/components.rs"));

/// Busca por nombre; admite `search-field` y `search_field`.
pub(crate) fn find(name: &str) -> Option<&'static Component> {
    let name = name.replace('-', "_");
    COMPONENTS.iter().find(|c| c.name == name)
}

/// Los pedidos y todos los que ellos usan, sin repetir.
pub(crate) fn resolve(names: &[String]) -> Result<Vec<&'static Component>, String> {
    let mut found: Vec<&'static Component> = Vec::new();
    let mut pending: Vec<String> = names.iter().rev().cloned().collect();
    while let Some(name) = pending.pop() {
        let component = find(&name).ok_or_else(|| {
            format!("No existe el componente «{name}». Mira los nombres con: dokka list")
        })?;
        if found.iter().all(|c| c.name != component.name) {
            found.push(component);
            pending.extend(component.uses.iter().map(|u| (*u).to_owned()));
        }
    }
    Ok(found)
}
