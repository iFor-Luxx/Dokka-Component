//! Textos de cada estado.

use dokka_button::ButtonStyle;
use dokka_window_footer::FooterProps;

use crate::{UpdateState, UpdateWindowProps};

pub(crate) const TEST_WARNING: &str = "Puede tener fallos. Activaste las versiones de prueba.";

/// Aviso y botones del pie según el estado.
pub(crate) fn footer<'a>(props: &UpdateWindowProps<'a>) -> FooterProps<'a> {
    let (hint, secondary, primary, primary_style) = match props.state {
        UpdateState::Available { is_test: true, .. } => (
            "",
            Some("Omitir"),
            Some("Probar ahora"),
            ButtonStyle::Accent,
        ),
        UpdateState::Available { .. } => (
            "Se abrirá de nuevo al terminar",
            Some("Más tarde"),
            Some("Actualizar ahora"),
            ButtonStyle::Accent,
        ),
        UpdateState::Downloading { .. } => (
            "Puedes seguir usando tu equipo",
            None,
            Some("Cancelar"),
            ButtonStyle::Muted,
        ),
        UpdateState::UpToDate => ("", None, Some("Listo"), ButtonStyle::Accent),
        UpdateState::Failed { .. } => ("", Some("Cerrar"), Some("Reintentar"), ButtonStyle::Accent),
        UpdateState::Checking | UpdateState::Installing => ("", None, None, ButtonStyle::Accent),
    };
    FooterProps {
        hint,
        primary,
        secondary,
        primary_style,
        hovered: props.hovered,
        pressed: props.pressed,
    }
}
