use dokka_ui::gradual_blur::{GradualBlurProps, gradual_blur};
use dokka_ui::scene::{BlurEdge, Color, Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(_theme: &Theme, scene: &mut Scene) {
    let veil = gradual_blur(GradualBlurProps {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: 320.0,
            height: 80.0,
        },
        edge: BlurEdge::Top,
        tint: Color::rgba(245, 245, 247, 255),
        strength: 2.0,
        radius: None,
    });
    // El resultado describe el desenfoque; lo aplica el pintor que sepa hacerlo
    // (el de Windows de la librería no desenfoca dentro de una ventana).
    scene.flat_panels.push(dokka_ui::scene::Panel {
        bounds: veil.bounds,
        corner_radius: 0.0,
        border_width: 0.0,
        tint: veil.tint,
        border: veil.tint,
    });
}
