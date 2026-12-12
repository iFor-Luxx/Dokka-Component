//! El fondo del cristal: lo que hay detrás de la ventana, tratado con los números de `Glass`.
//!
//! Todos los paneles de cristal pasan por aquí, así que el desenfoque sale de un solo sitio
//! (`dokka-glass`) y no de cifras sueltas en cada capa.

use dokka_glass::Glass;
use windows::UI::Composition::{
    CompositionBrush, CompositionLinearGradientBrush, CompositionMappingMode,
    CompositionRoundedRectangleGeometry, CompositionSpriteShape, Compositor,
};
use windows::core::{HSTRING, Interface, Result};
use windows_numerics::Vector2;

use crate::blur_effect::{BLUR_ANIMATABLE, SOURCE_NAME, create_glass_factory};

/// Pincel del fondo de un panel: el escritorio de detrás, desenfocado según `glass`.
/// Sin `glass` (o con desenfoque 0) es el fondo del sistema tal cual.
pub(crate) fn backdrop_brush(
    compositor: &Compositor,
    glass: Option<&Glass>,
) -> Result<CompositionBrush> {
    let host = compositor.CreateHostBackdropBrush()?;
    let Some(glass) = glass.filter(|glass| glass.blur > 0.0 || glass.saturation != 1.0) else {
        return host.cast();
    };
    let brush = create_glass_factory(compositor, glass.saturation)?.CreateBrush()?;
    brush.SetSourceParameter(&HSTRING::from(SOURCE_NAME), &host)?;
    brush
        .Properties()?
        .InsertScalar(&HSTRING::from(BLUR_ANIMATABLE), glass.blur)?;
    brush.cast()
}

/// El tinte del cristal: un degradado vertical con el color `tone` y la opacidad `body` en
/// cuatro puntos del alto. `None` si el cristal no tiñe.
pub(crate) fn body_brush(
    compositor: &Compositor,
    glass: &Glass,
) -> Result<Option<CompositionLinearGradientBrush>> {
    if glass.body == [0.0; 4] {
        return Ok(None);
    }
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    let [r, g, b] = glass.tone.map(channel);
    let brush = compositor.CreateLinearGradientBrush()?;
    brush.SetMappingMode(CompositionMappingMode::Relative)?;
    brush.SetStartPoint(Vector2 { X: 0.5, Y: 0.0 })?;
    brush.SetEndPoint(Vector2 { X: 0.5, Y: 1.0 })?;
    let stops = brush.ColorStops()?;
    let offsets = [0.0, glass.stops[0], glass.stops[1], 1.0];
    for (offset, alpha) in offsets.into_iter().zip(glass.body) {
        let color = windows::UI::Color {
            A: channel(alpha),
            R: r,
            G: g,
            B: b,
        };
        stops.Append(&compositor.CreateColorGradientStopWithOffsetAndColor(offset, color)?)?;
    }
    Ok(Some(brush))
}

/// El filo de luz del borde (`shine`): un trazo blanco en diagonal, fuerte arriba a la izquierda
/// y suave abajo a la derecha, que sigue el contorno del panel. `None` si el cristal no lo lleva.
pub(crate) fn rim_shape(
    compositor: &Compositor,
    glass: &Glass,
    outline: &CompositionRoundedRectangleGeometry,
) -> Result<Option<CompositionSpriteShape>> {
    if glass.shine <= 0.0 {
        return Ok(None);
    }
    let alpha = (glass.shine.clamp(0.0, 1.0) * 200.0).round() as u8;
    let white = dokka_scene::Color::rgba(255, 255, 255, alpha);
    let shape = compositor.CreateSpriteShapeWithGeometry(outline)?;
    shape.SetStrokeBrush(&crate::tile_brushes::edge_brush(compositor, white)?)?;
    shape.SetStrokeThickness(1.5)?;
    Ok(Some(shape))
}
