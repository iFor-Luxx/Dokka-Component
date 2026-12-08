use std::sync::Arc;

use dokka_liquid::fuse;
use dokka_scene::{Color, Icon, IconImage, Panel, Rect};

use crate::edge_speaker::speaker;

/// Lo que sigue la forma fuera de la pantalla, donde está su marco.
const OUTSIDE: f32 = 60.0;
const BAR_WIDTH: f32 = 50.0;
const BAR_HEIGHT: f32 = 164.0;
const BAR_RADIUS: f32 = 17.0;
/// Negro alrededor de la barra.
const PADDING: f32 = 6.0;
/// Alcance de la fusión: lo que se curva la unión del bulto con el marco.
const BLEND: f32 = 46.0;
const ICON_SIDE: f32 = 28.0;
/// Del centro del altavoz al pie de la barra.
const ICON_BOTTOM: f32 = 26.0;

const BODY: Color = Color::rgba(0, 0, 0, 255);
const TRACK: Color = Color::rgba(58, 58, 60, 255);
const FILL: Color = Color::rgba(244, 244, 246, 255);

/// Datos del volumen en el borde.
#[derive(Debug, Clone, Copy)]
pub struct EdgeHudProps {
    /// Volumen de 0 a 1.
    pub level: f32,
    /// Silenciado: la barra se vacía y el altavoz sale tachado.
    pub muted: bool,
    /// Cuánto está fuera: 0 escondido, 1 del todo.
    pub open: f32,
}

/// Lo que hay que pintar, en este orden.
#[derive(Debug, Clone)]
pub struct EdgeHud {
    /// Contornos cerrados del bulto; lo que queda fuera de la pantalla no se ve.
    pub outline: Vec<Vec<(f32, f32)>>,
    /// Color del bulto, el mismo negro del marco de la pantalla.
    pub body: Color,
    /// El riel de la barra.
    pub track: Panel,
    /// Parte llena; se recorta a la forma del riel.
    pub fill: Rect,
    pub fill_color: Color,
    pub icon: Icon,
}

/// Sitio de la barra con el bulto fuera del todo, en el borde izquierdo de
/// `screen`.
fn bar_bounds(screen: Rect) -> Rect {
    Rect {
        x: screen.x + PADDING,
        y: screen.y + (screen.height - BAR_HEIGHT) / 2.0,
        width: BAR_WIDTH,
        height: BAR_HEIGHT,
    }
}

fn solid(bounds: Rect, radius: f32, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint: color,
        border: Color::rgba(0, 0, 0, 0),
    }
}

/// El nivel que corresponde a la altura `y`, para arrastrar.
pub fn volume_hud_edge_level(screen: Rect, y: f32) -> f32 {
    let bar = bar_bounds(screen);
    ((bar.y + bar.height - y) / bar.height).clamp(0.0, 1.0)
}

/// El nivel bajo el cursor si está sobre la barra.
pub fn volume_hud_edge_hit(screen: Rect, x: f32, y: f32) -> Option<f32> {
    let bar = bar_bounds(screen);
    let inside = x >= screen.x && x <= bar.x + bar.width && y >= bar.y && y <= bar.y + bar.height;
    inside.then(|| volume_hud_edge_level(screen, y))
}

/// El bulto y la barra en el borde izquierdo de `screen`.
pub fn volume_hud_edge(screen: Rect, props: &EdgeHudProps) -> EdgeHud {
    let open = props.open.max(0.0);
    let rest = bar_bounds(screen);
    // La barra sale deslizándose desde fuera de la pantalla.
    let travel = BAR_WIDTH + PADDING * 2.0;
    let bar = Rect {
        x: rest.x - travel * (1.0 - open),
        ..rest
    };
    // El marco queda entero fuera: lo pone la propia pantalla. Aquí solo sirve
    // para que el bulto se una al borde con sus curvas.
    let frame = solid(
        Rect {
            x: screen.x - OUTSIDE,
            y: screen.y - OUTSIDE,
            width: OUTSIDE,
            height: screen.height + OUTSIDE * 2.0,
        },
        0.0,
        BODY,
    );
    let bulge = solid(
        Rect {
            x: screen.x - OUTSIDE,
            y: bar.y - PADDING,
            width: (bar.x + bar.width + PADDING - screen.x + OUTSIDE).max(OUTSIDE),
            height: bar.height + PADDING * 2.0,
        },
        BAR_RADIUS + PADDING,
        BODY,
    );
    // Escondido no debe quedar ni la marca de la unión.
    let blend = BLEND * open.min(1.0);
    let outline = fuse(&[frame, bulge], f32::MAX, blend)
        .into_iter()
        .flat_map(|group| group.outlines)
        .collect();
    let level = if props.muted {
        0.0
    } else {
        props.level.clamp(0.0, 1.0)
    };
    let height = bar.height * level;
    let icon_y = bar.y + bar.height - ICON_BOTTOM;
    // Sobre lo lleno el altavoz es gris oscuro; sobre el riel, claro.
    let covered = bar.y + bar.height - height < icon_y;
    let (color, faded) = if covered {
        (
            Color::rgba(96, 96, 100, 255),
            Color::rgba(176, 176, 180, 255),
        )
    } else {
        (
            Color::rgba(200, 200, 204, 255),
            Color::rgba(112, 112, 116, 255),
        )
    };
    let icon = Icon {
        x: bar.x + (bar.width - ICON_SIDE) / 2.0,
        y: icon_y - ICON_SIDE / 2.0,
        side: ICON_SIDE,
        image: Some(IconImage::Drawing(Arc::new(speaker(
            level,
            props.muted,
            color,
            faded,
        )))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    };
    EdgeHud {
        outline,
        body: BODY,
        track: solid(bar, BAR_RADIUS, TRACK),
        fill: Rect {
            x: bar.x,
            y: bar.y + bar.height - height,
            width: bar.width,
            height,
        },
        fill_color: FILL,
        icon,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 600.0,
        height: 400.0,
    };

    fn rightmost(open: f32) -> f32 {
        let props = EdgeHudProps {
            level: 0.5,
            muted: false,
            open,
        };
        volume_hud_edge(SCREEN, &props)
            .outline
            .iter()
            .flatten()
            .map(|point| point.0)
            .fold(f32::MIN, f32::max)
    }

    #[test]
    fn the_bulge_comes_out_of_the_edge() {
        assert!(rightmost(0.0) <= 1.0);
        assert!(rightmost(1.0) > BAR_WIDTH);
    }

    #[test]
    fn dragging_up_raises_the_level() {
        let bar = bar_bounds(SCREEN);
        assert_eq!(volume_hud_edge_level(SCREEN, bar.y), 1.0);
        assert_eq!(volume_hud_edge_level(SCREEN, bar.y + bar.height), 0.0);
        assert!(volume_hud_edge_hit(SCREEN, 300.0, bar.y).is_none());
    }
}
