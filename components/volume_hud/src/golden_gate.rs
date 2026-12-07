use dokka_scene::{Color, Icon, Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;

use crate::classic::speaker;
use crate::parts::{bar, icon};
use crate::{VOLUME_HUD_STEPS, VolumeHudProps};

const MARGIN: f32 = 19.0;
const TITLE_CENTER: f32 = 23.0;
const ROW_CENTER: f32 = 45.0;
const TRACK_LEFT: f32 = 33.0;
const TRACK_RIGHT: f32 = 40.0;
const TRACK_HEIGHT: f32 = 4.0;
const DOT: f32 = 2.0;
/// Del centro de la barra a los puntitos.
const DOTS_BELOW: f32 = 6.0;
const ICON_SIDE: f32 = 16.0;
/// Centro de cada altavoz dentro de su lienzo de 100: sin ondas y con las tres.
const QUIET_MIDDLE: f32 = 29.0;
const LOUD_MIDDLE: f32 = 59.0;

/// Nombre del altavoz y barra continua entre dos altavoces, con un puntito por
/// paso debajo.
pub(crate) fn content(
    theme: &Theme,
    bounds: Rect,
    props: &VolumeHudProps,
) -> (Vec<Panel>, Vec<Icon>, Vec<Text>) {
    let color = theme.tray.text;
    let row = bounds.y + ROW_CENTER;
    let left = bounds.x + TRACK_LEFT;
    let width = bounds.width - TRACK_LEFT - TRACK_RIGHT;
    let mut panels = vec![bar(left, row, width, TRACK_HEIGHT, theme.tray.track)];
    let filled = width * props.shown();
    if filled > 0.5 {
        panels.push(bar(left, row, filled, TRACK_HEIGHT, color));
    }
    let dots = Color {
        alpha: 120,
        ..color
    };
    let spacing = (width - 8.0) / f32::from(VOLUME_HUD_STEPS - 1);
    for step in 0..VOLUME_HUD_STEPS {
        let x = left + 4.0 + f32::from(step) * spacing - DOT / 2.0;
        panels.push(bar(x, row + DOTS_BELOW, DOT, DOT, dots));
    }
    // El lienzo se desplaza para centrar lo dibujado, no el lienzo entero.
    let place = |x: f32, middle: f32| x + (50.0 - middle) * ICON_SIDE / 100.0;
    let icons = vec![
        icon(
            place(bounds.x + MARGIN + 4.0, QUIET_MIDDLE),
            row,
            ICON_SIDE,
            speaker(0.0, props.muted, color),
        ),
        icon(
            place(bounds.x + bounds.width - 24.0, LOUD_MIDDLE),
            row,
            ICON_SIDE,
            speaker(1.0, false, color),
        ),
    ];
    let title = Text {
        x: bounds.x + MARGIN,
        center_y: bounds.y + TITLE_CENTER,
        content: props.device.to_string(),
        size: 14.0,
        is_bold: true,
        color,
        align: TextAlign::Left,
    };
    (panels, icons, vec![title])
}
