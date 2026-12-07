use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Rect, Shape, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};

const NAMES: [&str; 5] = ["D", "M", "A", "h", "m"];

/// Botones de menos (arriba) y más (abajo) del campo `field`, de 0 a 4.
pub fn date_stepper_buttons(row: Rect, field: usize) -> [Rect; 2] {
    let slot = measures::DATETIME_STEP_SLOT;
    let base = row.x + row.width - measures::CONTENT_PADDING - 5.0 * slot;
    let side = measures::DATETIME_STEP_SIDE;
    let middle = row.y + row.height / 2.0;
    let minus = Rect {
        x: base + field as f32 * slot,
        y: middle - side - measures::DATETIME_STEP_GAP,
        width: side,
        height: side,
    };
    [
        minus,
        Rect {
            y: middle + measures::DATETIME_STEP_GAP,
            ..minus
        },
    ]
}

fn mark(color: Color, plus: bool) -> Drawing {
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 10.0,
        color,
    };
    let mut shapes = vec![line((28.0, 50.0), (72.0, 50.0))];
    if plus {
        shapes.push(line((50.0, 28.0), (50.0, 72.0)));
    }
    Drawing { shapes }
}

/// Los botones y textos dentro de `row`. `values`: día, mes, año (dos cifras),
/// hora y minuto.
pub fn date_stepper(theme: &Theme, row: Rect, values: [u16; 5]) -> (Vec<Icon>, Vec<Text>) {
    let color = theme.settings.card_text;
    let drawings = [Arc::new(mark(color, false)), Arc::new(mark(color, true))];
    let mut icons = Vec::with_capacity(10);
    let mut texts = Vec::with_capacity(10);
    let slot = measures::DATETIME_STEP_SLOT;
    let base = row.x + row.width - measures::CONTENT_PADDING - 5.0 * slot;
    let middle = row.y + row.height / 2.0;
    for (field, (name, value)) in NAMES.into_iter().zip(values).enumerate() {
        let center = base + field as f32 * slot + slot / 2.0;
        texts.push(Text {
            x: center - measures::DATETIME_FIELD_OFFSET,
            center_y: middle,
            content: name.to_owned(),
            size: measures::SLIDER_CAPTION_SIZE,
            is_bold: false,
            color,
            align: TextAlign::Left,
        });
        texts.push(Text {
            x: center + measures::DATETIME_FIELD_OFFSET,
            center_y: middle,
            content: format!("{value:02}"),
            size: measures::CONTENT_LABEL_SIZE,
            is_bold: false,
            color: theme.settings.row_text,
            align: TextAlign::Right,
        });
        for (area, drawing) in date_stepper_buttons(row, field).into_iter().zip(&drawings) {
            icons.push(Icon {
                x: area.x,
                y: area.y,
                side: area.width,
                image: Some(IconImage::Drawing(Arc::clone(drawing))),
                placeholder: color,
                placeholder_radius: 0.0,
            });
        }
    }
    (icons, texts)
}

/// Campo pulsado y cuánto cambia (-1 o 1).
pub fn date_stepper_hit(row: Rect, x: f32, y: f32) -> Option<(usize, i8)> {
    (0..NAMES.len()).find_map(|field| {
        date_stepper_buttons(row, field)
            .into_iter()
            .zip([-1_i8, 1])
            .find(|(area, _)| {
                x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
            })
            .map(|(_, step)| (field, step))
    })
}
