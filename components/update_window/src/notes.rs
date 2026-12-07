//! Tarjeta de novedades: encabezados, párrafos y puntos, con desplazamiento.

use dokka_model::NoteLine;
use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, updates as measures};

/// Lo que conviene avanzar con cada paso de la rueda.
pub fn release_notes_scroll_step() -> f32 {
    measures::SCROLL_STEP
}

/// Recorta con "…": cada novedad ocupa una sola línea.
fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut cut: String = text.chars().take(max.saturating_sub(1)).collect();
    cut.push('…');
    cut
}

fn content_height(notes: &[NoteLine]) -> f32 {
    let mut height = 0.0;
    for (index, note) in notes.iter().enumerate() {
        height += measures::NOTES_LINE;
        if matches!(note, NoteLine::Heading(_)) {
            height += measures::NOTES_TITLE_GAP;
            if index > 0 {
                height += measures::NOTES_SECTION_GAP;
            }
        }
    }
    height
}

/// Cuánto se puede desplazar como mucho en una tarjeta de este tamaño.
pub fn release_notes_max_scroll(bounds: Rect, notes: &[NoteLine]) -> f32 {
    (content_height(notes) - (bounds.height - measures::CARD_PAD_Y * 2.0)).max(0.0)
}

/// La tarjeta y las líneas que se ven con el desplazamiento `scroll`.
/// `footnote` es un aviso pequeño al final, opcional.
pub(crate) fn release_notes(
    theme: &Theme,
    bounds: Rect,
    notes: &[NoteLine],
    footnote: Option<&str>,
    scroll: f32,
) -> (Panel, Vec<Text>) {
    let panel = Panel {
        bounds,
        corner_radius: measures::CARD_RADIUS,
        border_width: measures::CARD_BORDER_WIDTH,
        tint: theme.updates.card,
        border: theme.updates.card_border,
    };
    let left = bounds.x + measures::CARD_PAD_X;
    let first = bounds.y + measures::CARD_PAD_Y;
    let last = bounds.y + bounds.height - measures::CARD_PAD_Y;
    let mut texts = Vec::new();
    let mut y = first - scroll;
    let mut push = |top: f32, content: String, size, is_bold, color: Color| {
        let center_y = top + measures::NOTES_LINE / 2.0;
        if center_y >= first && center_y <= last + measures::NOTES_LINE / 2.0 {
            texts.push(Text {
                x: left,
                center_y,
                content,
                size,
                is_bold,
                color,
                align: TextAlign::Left,
            });
        }
    };
    for (index, note) in notes.iter().enumerate() {
        match note {
            NoteLine::Heading(line) => {
                if index > 0 {
                    y += measures::NOTES_SECTION_GAP;
                }
                push(
                    y,
                    truncate(line, measures::NOTES_HEADING_MAX),
                    measures::NOTES_HEADING_SIZE,
                    true,
                    theme.updates.text,
                );
                y += measures::NOTES_TITLE_GAP;
            }
            NoteLine::Text(line) => push(
                y,
                truncate(line, measures::NOTES_BODY_MAX),
                measures::NOTES_BODY_SIZE,
                false,
                theme.updates.text,
            ),
            NoteLine::Item(line) => push(
                y,
                truncate(&format!("• {line}"), measures::NOTES_ITEM_MAX),
                measures::NOTES_BODY_SIZE,
                false,
                theme.updates.text,
            ),
        }
        y += measures::NOTES_LINE;
    }
    if let Some(footnote) = footnote {
        push(
            y + measures::NOTES_SECTION_GAP,
            truncate(footnote, measures::NOTES_BODY_MAX),
            measures::HINT_SIZE,
            false,
            theme.updates.secondary,
        );
    }
    (panel, texts)
}
