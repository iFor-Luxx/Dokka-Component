use dokka_scene::Rect;
use dokka_settings_group::{SettingsGroupProps, row_bounds_for};
use dokka_switch::switch_touch;
use dokka_theme::settings as measures;

/// La tarjeta de ajustes con una sola fila, que es donde vive el interruptor.
pub(crate) fn group() -> SettingsGroupProps {
    SettingsGroupProps {
        top: 0.0,
        rows: vec!["Mostrar en la barra".to_string()],
        heights: vec![measures::CONTENT_ROW_HEIGHT],
        width: measures::CONTENT_WIDTH,
    }
}

/// Zona del interruptor dentro de la fila, en las coordenadas de la tarjeta.
pub(crate) fn touch() -> Rect {
    let group = group();
    switch_touch(row_bounds_for(group.top, &group.heights, 0, group.width))
}

/// Desplazamiento que lleva la tarjeta al centro de una ventana de este tamaño.
pub(crate) fn origin(window_width: f32, window_height: f32) -> (f32, f32) {
    let x = (window_width - measures::CONTENT_WIDTH) / 2.0 - measures::CONTENT_LEFT;
    let y = (window_height - measures::CONTENT_ROW_HEIGHT) / 2.0;
    (x, y)
}
