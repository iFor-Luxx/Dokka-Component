//! Qué fija el aspecto de un panel flotante y cómo se escala.

use dokka_scene::{Overlay, Panel};
use windows::UI::Composition::{CompositionClip, Compositor, ContainerVisual};
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1CreateFactory, ID2D1Factory,
};
use windows::core::Result;
use windows_numerics::Vector3;

use crate::fluid_path::{build_contour, composition_path};
use crate::panel_layer::PanelLayer;

/// `true` si el fondo lleva cristal: tinte o borde con alfa visible.
/// Transparente (los dos a 0) no crea capa, como el centro y el buscador.
pub(crate) fn has_glass(panel: &Panel) -> bool {
    panel.tint.alpha != 0 || panel.border.alpha != 0
}

/// Crea el cristal del fondo, salvo que sea transparente.
pub(crate) fn panel_layer(
    compositor: &Compositor,
    parent: &ContainerVisual,
    panel: &Panel,
    material: Option<&dokka_glass::Glass>,
) -> Result<Option<PanelLayer>> {
    if has_glass(panel) {
        PanelLayer::add(compositor, parent, panel, material).map(Some)
    } else {
        Ok(None)
    }
}

/// Lo que fija el aspecto de la píldora al crearse: `update` no lo cambia.
pub(crate) fn pill_style_of(panel: Panel) -> (dokka_scene::Color, dokka_scene::Color, f32, f32) {
    (
        panel.tint,
        panel.border,
        panel.corner_radius,
        panel.border_width,
    )
}

/// Lo que fija el aspecto del resaltado al crearse: `update` no lo cambia.
pub(crate) fn highlight_style_of(panel: Panel) -> (dokka_scene::Color, f32) {
    (panel.tint, panel.corner_radius)
}

/// Escala el contenedor sobre el icono, sin mover el resto de la escena.
pub(crate) fn apply_scale(container: &ContainerVisual, overlay: &Overlay) -> Result<()> {
    container.SetScale(Vector3 {
        X: overlay.scale,
        Y: overlay.scale,
        Z: 1.0,
    })?;
    container.SetCenterPoint(Vector3 {
        X: overlay.origin.0,
        Y: overlay.origin.1,
        Z: 0.0,
    })
}

/// Recorta el contenedor al contorno de `overlay.content_clip`, o quita el recorte que hubiera.
/// El contorno viene en coordenadas de escena y el contenedor se escala desde `origin`, así que
/// se pasa a las coordenadas propias del contenedor deshaciendo esa escala.
/// `clipped` recuerda si ya hay recorte, para no tocar los contenedores que nunca lo usan.
pub(crate) fn apply_content_clip(
    compositor: &Compositor,
    container: &ContainerVisual,
    overlay: &Overlay,
    clipped: &std::cell::Cell<bool>,
) -> Result<()> {
    let Some(outline) = &overlay.content_clip else {
        if clipped.replace(false) {
            container.SetClip(None::<&CompositionClip>)?;
        }
        return Ok(());
    };
    let scale = overlay.scale.max(0.05);
    let (ox, oy) = overlay.origin;
    let local: Vec<(f32, f32)> = outline
        .iter()
        .map(|&(x, y)| (ox + (x - ox) / scale, oy + (y - oy) / scale))
        .collect();
    // SAFETY: la factoría solo se usa en este hilo para armar la geometría 2D.
    let factory: ID2D1Factory =
        unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
    let contour = build_contour(&factory, &[local])?;
    let geometry = compositor.CreatePathGeometryWithPath(&composition_path(&contour)?)?;
    container.SetClip(&compositor.CreateGeometricClipWithGeometry(&geometry)?)?;
    clipped.set(true);
    Ok(())
}
