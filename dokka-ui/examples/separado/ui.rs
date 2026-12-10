//! La interfaz: coloca componentes de la librería y dice qué se pulsó. No sabe
//! nada de la lógica: recibe datos sueltos y devuelve acciones.

use dokka_ui::scene::{Color, Panel, Rect, Scene};
use dokka_ui::switch::{SwitchProps, switch_panels, switch_touch};
use dokka_ui::theme::Theme;

pub(crate) const WIDTH: f32 = 320.0;
pub(crate) const HEIGHT: f32 = 120.0;
pub(crate) const RADIUS: f32 = 26.0;
pub(crate) const BACKGROUND: Color = Color::rgba(245, 245, 247, 255);
const ROW: Rect = Rect {
    x: 24.0,
    y: 38.0,
    width: WIDTH - 48.0,
    height: 44.0,
};

/// Lo que la pantalla necesita saber.
pub(crate) struct View {
    pub(crate) wifi_on: bool,
}

/// Lo que la persona puede pedir desde la pantalla.
pub(crate) enum Action {
    ToggleWifi,
}

pub(crate) fn scene(theme: &Theme, view: &View) -> Scene {
    let mut scene = Scene::new(Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: WIDTH,
            height: HEIGHT,
        },
        corner_radius: RADIUS,
        border_width: 0.0,
        tint: theme.tray.clear,
        border: theme.tray.clear,
    });
    // El diseño del interruptor lo pone la librería.
    let props = SwitchProps { on: view.wifi_on };
    scene
        .flat_panels
        .extend(switch_panels(theme, switch_touch(ROW), &props));
    scene
}

pub(crate) fn action_at(x: f32, y: f32) -> Option<Action> {
    let area = switch_touch(ROW);
    let inside = x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height;
    inside.then_some(Action::ToggleWifi)
}
