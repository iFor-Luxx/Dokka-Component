use dokka_ui::scene::Scene;
use dokka_ui::theme::Theme;
use dokka_ui::wheel_picker::{Wheel, WheelColumn, wheel_columns};

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let hours: Vec<String> = (0..24).map(|hour| format!("{hour:02}")).collect();
    // La app guarda la rueda; `true` la hace dar la vuelta.
    let wheel = Wheel::new(hours.len(), true, 9);
    let columns = [WheelColumn {
        items: &hours,
        wheel: &wheel,
        width: 80.0,
    }];
    let parts = wheel_columns(theme, 160.0, 100.0, &columns);
    scene.flat_panels.push(parts.band);
    scene.texts.extend(parts.texts);
}
