//! Dónde va el popover y cómo son sus tarjetas, medido de la imagen de macOS de
//! la guía de Apple ("Popovers").

use dokka_scene::{Panel, Pointer, PointerSide, Rect, Size};
use dokka_theme::Theme;

/// Ancho del popover y radio de sus esquinas.
pub const POPOVER_WIDTH: f32 = 298.0;
pub const POPOVER_RADIUS: f32 = 22.0;
/// Margen de las tarjetas al borde y hueco entre ellas.
pub const POPOVER_INSET: f32 = 9.0;
pub const POPOVER_CARD_GAP: f32 = 10.0;
/// Alto que gana por arriba al despegarse, para la ✕ y el título.
pub const POPOVER_HEADER: f32 = 30.0;
/// Cuánto sale la punta y lo que queda entre ella y lo que señala.
const TIP: f32 = 13.0;
const TIP_GAP: f32 = 2.0;
/// Lo más cerca que llega la punta de una esquina, desde su centro.
const TIP_ROOM: f32 = POPOVER_RADIUS + 20.0;
/// Botón de cerrar: lado y su centro desde la esquina.
const CLOSE_SIDE: f32 = 14.0;
const CLOSE_CENTER: (f32, f32) = (19.0, 21.0);

/// Un popover colocado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Popover {
    pub bounds: Rect,
    /// La punta; `None` cuando está despegado.
    pub pointer: Option<Pointer>,
}

/// Al lado de `anchor`, a su derecha o, si no cabe en `screen`, a su izquierda,
/// con la punta mirando a su centro.
pub fn popover_beside(size: Size, anchor: Rect, screen: Size) -> Popover {
    let reach = TIP + TIP_GAP;
    let right = anchor.x + anchor.width + reach;
    let fits = right + size.width <= screen.width;
    let (x, side) = if fits {
        (right, PointerSide::Left)
    } else {
        (anchor.x - reach - size.width, PointerSide::Right)
    };
    let center_y = anchor.y + anchor.height / 2.0;
    let y = (center_y - size.height / 2.0).clamp(0.0, (screen.height - size.height).max(0.0));
    let bounds = Rect {
        x,
        y,
        width: size.width,
        height: size.height,
    };
    let lowest = (y + size.height - TIP_ROOM).max(y + TIP_ROOM);
    Popover {
        bounds,
        pointer: Some(Pointer {
            center_x: if fits { x } else { x + size.width },
            center_y: center_y.clamp(y + TIP_ROOM, lowest),
            height: TIP,
            side,
        }),
    }
}

/// El mismo popover suelto, con su esquina en (`x`, `y`).
pub fn popover_detached(size: Size, x: f32, y: f32) -> Popover {
    Popover {
        bounds: Rect {
            x,
            y,
            width: size.width,
            height: size.height,
        },
        pointer: None,
    }
}

/// Zona del botón de cerrar de un popover despegado.
pub fn popover_close(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x + CLOSE_CENTER.0 - CLOSE_SIDE / 2.0,
        y: bounds.y + CLOSE_CENTER.1 - CLOSE_SIDE / 2.0,
        width: CLOSE_SIDE,
        height: CLOSE_SIDE,
    }
}

/// Tarjeta de contenido, desde `y` y con las esquinas concéntricas a las del
/// popover.
pub fn popover_card(theme: &Theme, bounds: Rect, y: f32, height: f32) -> Panel {
    Panel {
        bounds: Rect {
            x: bounds.x + POPOVER_INSET,
            y,
            width: bounds.width - POPOVER_INSET * 2.0,
            height,
        },
        corner_radius: POPOVER_RADIUS - POPOVER_INSET,
        border_width: 0.0,
        tint: theme.panel.background,
        border: theme.panel.background,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Size = Size {
        width: 298.0,
        height: 234.0,
    };
    const SCREEN: Size = Size {
        width: 640.0,
        height: 480.0,
    };

    #[test]
    fn never_covers_what_it_points_at() {
        let anchor = |x: f32| Rect {
            x,
            y: 180.0,
            width: 98.0,
            height: 126.0,
        };
        let right = popover_beside(SIZE, anchor(40.0), SCREEN);
        assert!(right.bounds.x > 40.0 + 98.0);
        assert_eq!(right.pointer.map(|p| p.side), Some(PointerSide::Left));
        let left = popover_beside(SIZE, anchor(500.0), SCREEN);
        assert!(left.bounds.x + left.bounds.width < 500.0);
        assert_eq!(left.pointer.map(|p| p.side), Some(PointerSide::Right));
    }
}
