//! Iconos de las acciones de un menú y de las salidas de audio, de Lucide.
//!
//! Llenan el lienzo de 100 como el resto; el color lo pone quien llama. Sirven tal cual como
//! `IconBuilder` de `dokka-dropdown-menu`.

use dokka_scene::{Color, Drawing, Shape};
use lucide_icons::Icon;

fn glyph(icon: Icon, color: Color) -> Drawing {
    Drawing {
        shapes: vec![Shape::Glyph {
            glyph: char::from(icon),
            x: 50.0,
            y: 50.0,
            size: 100.0,
            color,
        }],
    }
}

/// Lápiz: renombrar.
pub fn action_rename_icon(color: Color) -> Drawing {
    glyph(Icon::Pencil, color)
}

/// Dos hojas: duplicar.
pub fn action_duplicate_icon(color: Color) -> Drawing {
    glyph(Icon::Copy, color)
}

/// Compartir.
pub fn action_share_icon(color: Color) -> Drawing {
    glyph(Icon::Share2, color)
}

/// Papelera: eliminar.
pub fn action_delete_icon(color: Color) -> Drawing {
    glyph(Icon::Trash2, color)
}

/// Tres puntos: el botón redondo del menú compacto.
pub fn action_more_icon(color: Color) -> Drawing {
    glyph(Icon::Ellipsis, color)
}

/// Flecha hacia abajo: el botón con texto que abre un menú.
pub fn action_chevron_down_icon(color: Color) -> Drawing {
    glyph(Icon::ChevronDown, color)
}

/// Altavoz: salida de audio.
pub fn output_speaker_icon(color: Color) -> Drawing {
    glyph(Icon::Speaker, color)
}

/// Auriculares: salida de audio.
pub fn output_headphones_icon(color: Color) -> Drawing {
    glyph(Icon::Headphones, color)
}

/// Monitor: salida de audio por pantalla.
pub fn output_monitor_icon(color: Color) -> Drawing {
    glyph(Icon::Monitor, color)
}
