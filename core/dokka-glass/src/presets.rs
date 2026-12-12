//! Los ajustes del cristal que usan los componentes, medidos de las demos que
//! existían antes de unificarlas. Un componente elige uno; no escribe cifras.

use crate::Glass;

/// Gota pequeña: desenfoque suave y sin base blanca, se sigue viendo lo de detrás.
/// Paneles de la barra superior, menús y tarjetas sueltas.
pub const DROP: Glass = Glass {
    blur: 7.0,
    saturation: 1.0,
    bend: 0.0,
    magnify: 1.0,
    luminosity: 0.0,
    body: [0.0; 4],
    tone: [1.0; 3],
    shine: 0.0,
    stops: [0.35, 0.75],
    sheen: 0.25,
    thread: [0.0; 2],
    rim: 0.0,
    glow: 0.0,
    band: [0.0; 3],
    rings: [0.0; 2],
};

/// Panel de cristal con la base blanca del acrílico.
pub const PANEL: Glass = Glass {
    blur: 24.0,
    saturation: 1.0,
    bend: 0.0,
    magnify: 1.0,
    luminosity: 0.6,
    body: [0.0; 4],
    tone: [1.0; 3],
    shine: 0.0,
    stops: [0.35, 0.75],
    sheen: 0.0,
    thread: [0.0; 2],
    rim: 0.0,
    glow: 0.0,
    band: [0.0; 3],
    rings: [0.0; 2],
};

/// Cristal rico de una alerta: curva la luz en el borde y aviva el fondo.
pub const ALERT: Glass = Glass {
    blur: 14.0,
    saturation: 1.45,
    bend: 22.0,
    magnify: 1.0,
    luminosity: 0.0,
    body: [0.6, 0.72, 0.68, 0.54],
    tone: [250.0 / 255.0, 250.0 / 255.0, 253.0 / 255.0],
    shine: 1.0,
    stops: [0.35, 0.75],
    sheen: 0.0,
    thread: [0.0; 2],
    rim: 0.0,
    glow: 0.0,
    band: [0.0; 3],
    rings: [14.0, 1.2],
};

/// Cristal rico de una hoja o una barra lateral.
pub const SHEET: Glass = Glass {
    blur: 20.0,
    saturation: 1.45,
    bend: 22.0,
    magnify: 1.0,
    luminosity: 0.0,
    body: [0.64, 0.7, 0.66, 0.56],
    tone: [250.0 / 255.0, 250.0 / 255.0, 253.0 / 255.0],
    shine: 1.0,
    stops: [0.3, 0.75],
    sheen: 0.0,
    thread: [0.0; 2],
    rim: 0.0,
    glow: 0.0,
    band: [0.0; 3],
    rings: [14.0, 1.2],
};

/// Cristal del centro de control: aumenta un poco el fondo y lo aviva más.
pub const CONTROL: Glass = Glass {
    blur: 12.0,
    saturation: 1.6,
    bend: 0.0,
    magnify: 1.0,
    luminosity: 0.0,
    body: [0.48; 4],
    tone: [250.0 / 255.0, 250.0 / 255.0, 253.0 / 255.0],
    shine: 0.0,
    stops: [0.35, 0.75],
    sheen: 0.0,
    thread: [0.0; 2],
    rim: 0.0,
    glow: 1.0,
    band: [16.0, 3.0, 1.07],
    rings: [0.0; 2],
};

/// Cápsula de puntos de página: casi sin desenfoque, curva el borde.
pub const DOTS: Glass = Glass {
    blur: 1.3,
    saturation: 1.12,
    bend: 14.0,
    magnify: 1.0,
    luminosity: 0.0,
    body: [0.34, 0.18, 0.22, 0.52],
    tone: [1.0; 3],
    shine: 0.0,
    stops: [0.25, 0.7],
    sheen: 0.0,
    thread: [0.30, 0.13],
    rim: 1.0,
    glow: 0.0,
    band: [0.0; 3],
    rings: [16.0, 1.0],
};

/// Ventana grande de cristal claro (la ventana Apps de macOS Tahoe): lo de detrás desenfocado y con
/// los colores avivados, bajo un velo blanco a medias: lechoso, pero con el color del fondo.
pub const WINDOW: Glass = Glass {
    blur: 20.0,
    saturation: 1.5,
    bend: 0.0,
    magnify: 1.0,
    luminosity: 0.0,
    body: [0.5, 0.5, 0.46, 0.46],
    tone: [1.0; 3],
    shine: 0.5,
    stops: [0.35, 0.75],
    sheen: 0.0,
    thread: [0.0; 2],
    rim: 0.0,
    glow: 0.0,
    band: [0.0; 3],
    rings: [0.0; 2],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_is_usable() {
        for glass in [DROP, PANEL, ALERT, SHEET, CONTROL, DOTS] {
            assert!(glass.blur >= 0.0 && glass.bend >= 0.0);
            assert!(glass.saturation > 0.0 && glass.magnify >= 1.0);
            assert!((0.0..=1.0).contains(&glass.luminosity));
        }
    }
}
