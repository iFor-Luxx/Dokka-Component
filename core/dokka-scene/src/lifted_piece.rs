use crate::{Panel, Shadow};

/// Pieza levantada sobre el contenido: cristal con su sombra.
/// Para una gota que se alza sobre lo demás, como la de un interruptor o un deslizador.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiftedPiece {
    pub panel: Panel,
    pub shadow: Shadow,
}
