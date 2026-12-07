use std::cell::Cell;

use dokka_scene::{Color, Panel};

/// Ajustes del material de cristal que el sitio puede cambiar en vivo.
/// Ningún componente los tiene: son del pintor, no de `Panel` ni de `Theme`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// Desenfoque del fondo bajo el cristal, en píxeles lógicos.
    pub blur: f64,
    /// Multiplicador del alfa del tinte de cada panel de cristal (1.0 = el del tema).
    pub tint_opacity: f32,
    /// Color que sustituye al RGB del tinte; `None` deja el del tema.
    pub tint_color: Option<(u8, u8, u8)>,
}

/// Valores por defecto: el desenfoque aproximado y el tinte del tema, sin tocar.
pub const DEFAULT_MATERIAL: Material = Material {
    blur: 24.0,
    tint_opacity: 1.0,
    tint_color: None,
};

thread_local! {
    static CURRENT: Cell<Material> = const { Cell::new(DEFAULT_MATERIAL) };
}

/// Material en uso.
pub fn material() -> Material {
    CURRENT.with(Cell::get)
}

/// Cambia el material en uso; el siguiente fotograma ya lo aplica.
pub fn set_material(material: Material) {
    CURRENT.with(|current| current.set(material));
}

/// El panel con el tinte que pide el material (color y opacidad).
pub(crate) fn tinted(panel: &Panel) -> Panel {
    let material = material();
    let base = panel.tint;
    let (red, green, blue) = material
        .tint_color
        .unwrap_or((base.red, base.green, base.blue));
    let alpha = (f32::from(base.alpha) * material.tint_opacity)
        .round()
        .clamp(0.0, 255.0) as u8;
    Panel {
        tint: Color::rgba(red, green, blue, alpha),
        ..*panel
    }
}
