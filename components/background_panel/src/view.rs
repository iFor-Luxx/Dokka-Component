use std::sync::Arc;

use dokka_scene::{
    Color, Divider, Dot, Drawing, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Shape, Text,
    TextAlign,
};
use dokka_theme::{Theme, background as measures, tray_glass};

use crate::layout::{
    BACKGROUND_PANEL_RADIUS, CIRCLE, LINE, MARGIN, SIDE, close_rect, row_rect, title_row,
};
use crate::{BackgroundApp, BackgroundHit};

const TEXT_SIZE: f32 = 14.0;
const CIRCLE_GAP: f32 = 8.0;
const ICON_SIDE: f32 = 17.0;
const CROSS_SIDE: f32 = 10.0;

/// La X, en un lienzo de 100.
fn cross(color: Color) -> Drawing {
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 13.0,
        color,
    };
    Drawing {
        shapes: vec![
            line((10.0, 10.0), (90.0, 90.0)),
            line((90.0, 10.0), (10.0, 90.0)),
        ],
    }
}

fn text(x: f32, center_y: f32, content: String, bold: bool, color: Color) -> Text {
    Text {
        x,
        center_y,
        content,
        size: TEXT_SIZE,
        is_bold: bold,
        color,
        align: TextAlign::Left,
    }
}

fn filled(bounds: Rect, radius: f32, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: tint,
    }
}

/// El panel entero sobre un solo cristal.
pub fn background_panel(
    theme: &Theme,
    bounds: Rect,
    apps: &[BackgroundApp],
    highlighted: Option<BackgroundHit>,
) -> Overlay {
    let (strong, soft) = (theme.tray.text, theme.tray.secondary);
    let faint = Color {
        alpha: 28,
        ..strong
    };
    let title = title_row(bounds);
    let left = bounds.x + SIDE;
    let mut texts = vec![text(
        left,
        title.y + title.height / 2.0,
        measures::TITLE.to_owned(),
        true,
        strong,
    )];
    let line = Divider {
        bounds: Rect {
            x: left,
            y: title.y + title.height + LINE / 2.0,
            width: bounds.width - SIDE * 2.0,
            height: tray_glass::SEPARATOR_HEIGHT,
        },
        color: theme.tray.separator,
    };
    let (mut dots, mut icons, mut flat) = (Vec::new(), Vec::new(), Vec::new());
    let mut highlight = None;
    let visible = measures::visible_rows(apps.len());
    for (index, app) in apps.iter().take(visible).enumerate() {
        let row = row_rect(bounds, index);
        let middle = row.y + row.height / 2.0;
        let quitting = highlighted == Some(BackgroundHit::Quit(app.id));
        if quitting || highlighted == Some(BackgroundHit::Row(app.id)) {
            let area = Rect {
                x: row.x + MARGIN,
                width: row.width - MARGIN * 2.0,
                ..row
            };
            highlight = Some(filled(
                area,
                BACKGROUND_PANEL_RADIUS - MARGIN,
                theme.tray.hover,
            ));
        }
        dots.push(Dot {
            x: left,
            y: middle - CIRCLE / 2.0,
            diameter: CIRCLE,
            color: faint,
        });
        icons.push(Icon {
            x: left + (CIRCLE - ICON_SIDE) / 2.0,
            y: middle - ICON_SIDE / 2.0,
            side: ICON_SIDE,
            image: app.icon.clone().map(IconImage::Pixels),
            placeholder: theme.tray.clear,
            placeholder_radius: 0.0,
        });
        let name = short(&app.name);
        texts.push(text(
            left + CIRCLE + CIRCLE_GAP,
            middle,
            name,
            false,
            strong,
        ));
        let close = close_rect(row);
        // Al señalar la X se le pone su círculo y se enciende.
        if quitting {
            flat.push(filled(close, close.width / 2.0, faint));
        }
        icons.push(Icon {
            x: close.x + (close.width - CROSS_SIDE) / 2.0,
            y: middle - CROSS_SIDE / 2.0,
            side: CROSS_SIDE,
            image: Some(IconImage::Drawing(Arc::new(cross(if quitting {
                strong
            } else {
                soft
            })))),
            placeholder: theme.tray.clear,
            placeholder_radius: 0.0,
        });
    }
    if apps.is_empty() {
        let row = row_rect(bounds, 0);
        texts.push(Text {
            align: TextAlign::Center,
            ..text(
                bounds.x + bounds.width / 2.0,
                row.y + row.height / 2.0,
                measures::EMPTY_TEXT.to_owned(),
                false,
                soft,
            )
        });
    }
    Overlay {
        panel: Panel {
            bounds,
            corner_radius: BACKGROUND_PANEL_RADIUS.min(bounds.height / 2.0),
            border_width: 1.0,
            tint: theme.tray.panel,
            border: theme.tray.panel_border,
        },
        tiles: Vec::new(),
        panel_shadow: Some(dokka_scene::DROP_SHADOW),
        tile_shadow: None,
        lift_shadow: None,
        glass: Some(dokka_glass::presets::DROP),
        tile_glass: None,
        pill: None,
        highlight,
        flat_panels: flat,
        dividers: vec![line],
        cursors: Vec::new(),
        dots,
        pointer: None,
        texts,
        icons,
        thumbnails: Vec::new(),
        controls: None,
        owners: PieceOwners::default(),
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
        liquid: Vec::new(),
        fused: Vec::new(),
        content_clip: None,
    }
}

fn short(name: &str) -> String {
    if name.chars().count() <= measures::MAX_NAME_CHARACTERS {
        return name.to_owned();
    }
    let kept: String = name
        .chars()
        .take(measures::MAX_NAME_CHARACTERS - 1)
        .collect();
    format!("{}…", kept.trim_end())
}
