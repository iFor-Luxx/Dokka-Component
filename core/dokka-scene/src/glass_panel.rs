use dokka_glass::Glass;

use crate::{Panel, Shadow};

/// Un panel de cristal: el motor desenfoca y trata lo que hay detrás según `glass`, y
/// encima pone el tinte y el borde del panel. Los componentes eligen su `Glass` de
/// `dokka_glass::presets`; no escriben cifras propias.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassPanel {
    pub panel: Panel,
    pub glass: Glass,
    pub shadow: Option<Shadow>,
    /// Radio de las dos esquinas de la izquierda si es distinto del de las de la derecha
    /// (`panel.corner_radius`): una barra lateral pegada al borde de una ventana redondeada.
    pub left_radius: Option<f32>,
}
