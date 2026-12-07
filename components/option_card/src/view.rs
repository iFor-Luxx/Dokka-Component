use dokka_scene::{Divider, Panel, Rect, Size, Text, TextAlign};
use dokka_switch::{SwitchProps, switch_panels};
use dokka_theme::{Theme, installer as measures, settings};

/// Una fila de la tarjeta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OptionRow<'a> {
    /// Texto de la opción.
    pub label: &'a str,
    /// Está activada.
    pub on: bool,
}

/// Medida de una tarjeta con `rows` filas.
pub fn option_card_size(rows: usize) -> Size {
    Size {
        width: measures::CARD_WIDTH,
        height: measures::ROW_HEIGHT * rows as f32,
    }
}

fn switch_bounds(x: f32, y: f32, index: usize) -> Rect {
    Rect {
        x: x + measures::CARD_WIDTH - measures::ROW_PADDING - settings::SWITCH_WIDTH,
        y: y + index as f32 * measures::ROW_HEIGHT
            + (measures::ROW_HEIGHT - settings::SWITCH_HEIGHT) / 2.0,
        width: settings::SWITCH_WIDTH,
        height: settings::SWITCH_HEIGHT,
    }
}

/// La tarjeta con su esquina en (`x`, `y`): fondo e interruptores, textos y
/// las líneas entre filas.
pub fn option_card(
    theme: &Theme,
    x: f32,
    y: f32,
    rows: &[OptionRow<'_>],
) -> (Vec<Panel>, Vec<Text>, Vec<Divider>) {
    let size = option_card_size(rows.len());
    let mut panels = vec![Panel {
        bounds: Rect {
            x,
            y,
            width: size.width,
            height: size.height,
        },
        corner_radius: measures::CARD_RADIUS,
        border_width: measures::CARD_BORDER_WIDTH,
        tint: theme.installer.card,
        border: theme.installer.card_border,
    }];
    let mut texts = Vec::new();
    let mut dividers = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let top = y + index as f32 * measures::ROW_HEIGHT;
        texts.push(Text {
            x: x + measures::ROW_PADDING,
            center_y: top + measures::ROW_HEIGHT / 2.0,
            content: row.label.to_owned(),
            size: measures::ROW_TEXT_SIZE,
            is_bold: false,
            color: theme.installer.text,
            align: TextAlign::Left,
        });
        let mut parts = switch_panels(
            theme,
            switch_bounds(x, y, index),
            &SwitchProps { on: row.on },
        );
        // La pista lleva el verde y el gris de esta tarjeta.
        if let Some(track) = parts.first_mut() {
            let tint = if row.on {
                theme.installer.switch_on
            } else {
                theme.installer.switch_off
            };
            (track.tint, track.border) = (tint, tint);
        }
        panels.extend(parts);
        if index > 0 {
            dividers.push(Divider {
                bounds: Rect {
                    x: x + measures::ROW_PADDING,
                    y: top,
                    width: size.width - measures::ROW_PADDING * 2.0,
                    height: 1.0,
                },
                color: theme.installer.card_border,
            });
        }
    }
    (panels, texts, dividers)
}

/// Fila cuyo interruptor está bajo el punto.
pub fn option_card_hit(x: f32, y: f32, rows: usize, px: f32, py: f32) -> Option<usize> {
    (0..rows).find(|index| {
        let area = switch_bounds(x, y, *index);
        px >= area.x && px < area.x + area.width && py >= area.y && py < area.y + area.height
    })
}
