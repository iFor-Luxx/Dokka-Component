//! Dónde está en la pantalla un visual, subiendo por sus contenedores hasta la raíz de su ventana.

use windows::UI::Composition::{ContainerVisual, Visual};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::core::{Interface, Result};

/// Rectángulo en píxeles de pantalla y cuántos píxeles mide una unidad del visual.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Place {
    pub(crate) window: HWND,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) scale: f32,
}

/// `None` si el visual ya no cuelga de una ventana conocida o no mide nada.
pub(crate) fn place(visual: &Visual, roots: &[(ContainerVisual, HWND)]) -> Result<Option<Place>> {
    let size = visual.Size()?;
    let (mut x, mut y, mut scale) = (0.0, 0.0, 1.0);
    let mut current = visual.clone();
    let window = loop {
        let (offset, factor, center) =
            (current.Offset()?, current.Scale()?, current.CenterPoint()?);
        x = (x - center.X) * factor.X + center.X + offset.X;
        y = (y - center.Y) * factor.X + center.Y + offset.Y;
        scale *= factor.X;
        let container: Result<ContainerVisual> = current.cast();
        if let Ok(container) = &container
            && let Some((_, window)) = roots.iter().find(|(root, _)| root == container)
        {
            break *window;
        }
        let Ok(parent) = current.Parent() else {
            return Ok(None);
        };
        current = parent.cast()?;
    };
    let mut origin = POINT::default();
    // SAFETY: la ventana es una de las registradas y `origin` es local.
    unsafe {
        let _ = ClientToScreen(window, &mut origin);
    }
    let (width, height) = ((size.X * scale).round(), (size.Y * scale).round());
    Ok((width >= 1.0 && height >= 1.0).then_some(Place {
        window,
        x: origin.x as f32 + x,
        y: origin.y as f32 + y,
        width,
        height,
        scale,
    }))
}
