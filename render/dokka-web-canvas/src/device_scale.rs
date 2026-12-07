use web_sys::CanvasRenderingContext2d;

/// Píxeles de dispositivo por unidad lógica del contexto. La sombra y el
/// desenfoque del canvas no siguen la transformación, así que se escalan a mano.
pub(crate) fn device_scale(ctx: &CanvasRenderingContext2d) -> f64 {
    ctx.get_transform().map_or(1.0, |m| m.a())
}
