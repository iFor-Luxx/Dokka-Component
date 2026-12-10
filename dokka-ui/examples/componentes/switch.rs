use dokka_ui::scene::{Rect, Scene};
use dokka_ui::switch::{SwitchProps, switch_panels, switch_touch};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    // El interruptor se pega a la derecha de la fila que se le da.
    let touch = switch_touch(Rect {
        x: 20.0,
        y: 20.0,
        width: 280.0,
        height: 44.0,
    });
    scene
        .flat_panels
        .extend(switch_panels(theme, touch, &SwitchProps { on: true }));
}
