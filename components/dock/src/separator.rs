//! Línea fina que separa en el dock las apps de las ventanas y la papelera.

use dokka_scene::{Divider, Rect};
use dokka_theme::Theme;

/// La línea en su zona.
pub(crate) fn dock_separator(theme: &Theme, bounds: Rect) -> Divider {
    Divider {
        bounds,
        color: theme.dock.divider,
    }
}
