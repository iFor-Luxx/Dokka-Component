//! La tarjeta agrupada: las ventanas de una app en una sola, una por página,
//! casi toda imagen. Abajo un difuminado que crece, con el nombre, los puntos y,
//! si suena música, sus controles. Cerrar y fijar, arriba a la izquierda.

use dokka_scene::{Color, Icon, IconImage, Panel, Rect, Size, Text, TextAlign, Thumbnail};
use dokka_theme::{Theme, popup as measures};

use super::window_buttons::button_icons;
use super::{MediaIcons, NowPlaying, PreviewHover, PreviewWindow, WindowButtonIcons};

const WIDTH: f32 = 272.0;
const HEIGHT: f32 = 184.0;
/// Concéntrico con los botones de las esquinas: su hueco más su radio.
pub const STACK_RADIUS: f32 = measures::PREVIEW_BUTTON_INSET + measures::PREVIEW_BUTTON_SIDE / 2.0;
/// Alto del difuminado y de sus franjas.
const BLUR_HEIGHT: f32 = 96.0;
const BANDS: usize = 12;
const BLUR_MAXIMUM: f32 = 11.0;
const DOT: f32 = 6.0;
const DOT_ACTIVE: f32 = 16.0;
const DOT_GAP: f32 = 6.0;
const MEDIA_ROW: f32 = measures::MEDIA_HEIGHT;
const MEDIA_STEP: f32 = measures::MEDIA_BUTTON_WIDTH;
const MEDIA_ICON: f32 = 18.0;
const WHITE: Color = Color::rgba(255, 255, 255, 255);

/// Tamaño de la tarjeta.
pub fn stack_size() -> Size {
    Size {
        width: WIDTH,
        height: HEIGHT,
    }
}

/// La tarjeta centrada en `center_x`, con su borde inferior en `bottom`, sin
/// salirse de una pantalla de ancho `screen_width`.
pub fn stack_bounds(center_x: f32, bottom: f32, screen_width: f32) -> Rect {
    let most = (screen_width - WIDTH - 8.0).max(8.0);
    Rect {
        x: (center_x - WIDTH / 2.0).clamp(8.0, most),
        y: bottom - HEIGHT,
        width: WIDTH,
        height: HEIGHT,
    }
}

/// Las miniaturas, una al lado de otra: `page` dice cuál está a la vista (con
/// decimales mientras se pasa). Se pintan recortadas a la tarjeta.
pub fn stack_thumbnails(card: Rect, windows: &[PreviewWindow], page: f32) -> Vec<Thumbnail> {
    windows
        .iter()
        .enumerate()
        .filter(|(index, _)| (*index as f32 - page).abs() < 1.0)
        .map(|(index, item)| Thumbnail {
            window: item.window,
            bounds: Rect {
                x: card.x + (index as f32 - page) * card.width,
                ..card
            },
            reserved_corner: 0.0,
        })
        .collect()
}

/// Una franja del difuminado: lo que haya en `bounds` se desenfoca `radius`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlurBand {
    pub bounds: Rect,
    pub radius: f32,
}

/// Franjas de arriba abajo; cada una llega hasta el borde y desenfoca más.
pub fn stack_blur(card: Rect) -> Vec<BlurBand> {
    (1..=BANDS)
        .map(|step| {
            let part = step as f32 / BANDS as f32;
            let top = BLUR_HEIGHT * (1.0 - (step - 1) as f32 / BANDS as f32);
            BlurBand {
                bounds: Rect {
                    x: card.x,
                    y: card.y + card.height - top,
                    width: card.width,
                    height: top,
                },
                radius: BLUR_MAXIMUM * part * part,
            }
        })
        .collect()
}

/// Zonas de cerrar y fijar, arriba a la izquierda.
pub fn stack_buttons(card: Rect) -> [Rect; 2] {
    let side = measures::PREVIEW_BUTTON_SIDE;
    let close = Rect {
        x: card.x + measures::PREVIEW_BUTTON_INSET,
        y: card.y + measures::PREVIEW_BUTTON_INSET,
        width: side,
        height: side,
    };
    let pin = Rect {
        x: close.x + side + measures::PREVIEW_BUTTON_GAP,
        ..close
    };
    [close, pin]
}

/// Los iconos de cerrar y fijar de la ventana a la vista.
pub fn stack_button_icons(
    theme: &Theme,
    buttons: &WindowButtonIcons,
    card: Rect,
    is_pinned: bool,
) -> Vec<Icon> {
    let hover = PreviewHover {
        index: 0,
        is_pinned,
    };
    button_icons(theme, buttons, &stack_buttons(card), &hover)
}

/// Aire bajo la fila principal: los puntos solo salen con más de una ventana.
fn floor(count: usize) -> f32 {
    if count > 1 { 24.0 } else { 10.0 }
}

/// Anterior, reproducir o pausar y siguiente.
pub fn stack_media(card: Rect, count: usize) -> [Rect; 3] {
    let y = card.y + card.height - floor(count) - MEDIA_ROW;
    let left = card.x + card.width / 2.0 - MEDIA_STEP * 1.5;
    [0.0, 1.0, 2.0].map(|index| Rect {
        x: left + MEDIA_STEP * index,
        y,
        width: MEDIA_STEP,
        height: MEDIA_ROW,
    })
}

/// La cápsula de cristal que sostiene los controles: a medio camino entre
/// transparente y esmerilada, para que se note sin tapar. Los iconos en claro.
pub fn stack_media_pill(card: Rect, count: usize) -> Panel {
    let [first, _, _] = stack_media(card, count);
    Panel {
        bounds: Rect {
            width: MEDIA_STEP * 3.0,
            ..first
        },
        corner_radius: MEDIA_ROW / 2.0,
        border_width: measures::BORDER_WIDTH,
        tint: Color { alpha: 80, ..WHITE },
        border: Color {
            alpha: 150,
            ..WHITE
        },
    }
}

/// Los iconos de la música sobre sus zonas.
pub fn stack_media_icons(
    theme: &Theme,
    icons: &MediaIcons,
    card: Rect,
    count: usize,
    playing: &NowPlaying,
) -> Vec<Icon> {
    stack_media(card, count)
        .iter()
        .zip(icons.drawings(playing))
        .map(|(area, drawing)| Icon {
            x: area.x + (area.width - MEDIA_ICON) / 2.0,
            y: area.y + (area.height - MEDIA_ICON) / 2.0,
            side: MEDIA_ICON,
            image: Some(IconImage::Drawing(drawing)),
            placeholder: theme.media.background,
            placeholder_radius: 0.0,
        })
        .collect()
}

/// El nombre de la ventana, sobre el difuminado.
pub fn stack_title(card: Rect, title: &str, count: usize, has_media: bool) -> Text {
    let above = if has_media { MEDIA_ROW } else { 0.0 };
    Text {
        x: card.x + card.width / 2.0,
        center_y: card.y + card.height - floor(count) - above - 9.0,
        content: title.to_owned(),
        size: 13.0,
        is_bold: true,
        color: WHITE,
        align: TextAlign::Center,
    }
}

fn dot_left(card: Rect, count: usize) -> f32 {
    let width = (count - 1) as f32 * (DOT + DOT_GAP) + DOT_ACTIVE;
    card.x + (card.width - width) / 2.0
}

/// Un punto por ventana; el de la página a la vista es alargado y su forma pasa
/// de uno a otro al cambiar. Con una sola ventana no hay.
pub fn stack_dots(card: Rect, count: usize, page: f32) -> Vec<Panel> {
    if count < 2 {
        return Vec::new();
    }
    let mut x = dot_left(card, count);
    (0..count)
        .map(|index| {
            let near = (1.0 - (index as f32 - page).abs()).clamp(0.0, 1.0);
            let width = DOT + (DOT_ACTIVE - DOT) * near;
            let tint = Color {
                alpha: (120.0 + 135.0 * near) as u8,
                ..WHITE
            };
            let panel = Panel {
                bounds: Rect {
                    x,
                    y: card.y + card.height - 14.0,
                    width,
                    height: DOT,
                },
                corner_radius: DOT / 2.0,
                border_width: 0.0,
                tint,
                border: tint,
            };
            x += width + DOT_GAP;
            panel
        })
        .collect()
}

/// Página cuyo punto está bajo el cursor.
pub fn stack_dot_at(card: Rect, count: usize, x: f32, y: f32) -> Option<usize> {
    let bottom = card.y + card.height;
    if count < 2 || !(bottom - 22.0..bottom).contains(&y) {
        return None;
    }
    let step = DOT + DOT_GAP;
    let from = x - dot_left(card, count) + DOT_GAP / 2.0;
    let width = (count - 1) as f32 * step + DOT_ACTIVE + DOT_GAP;
    (0.0..width)
        .contains(&from)
        .then(|| ((from / step) as usize).min(count - 1))
}
