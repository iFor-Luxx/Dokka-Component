//! Liquid Glass: la pieza que se mantiene pulsada crece, se enciende, se deja
//! arrastrar un poco y vuelve rebotando. Los deslizadores no: su tirador ya se
//! abre en lente.

use dokka_liquid::Liquid;
use dokka_model::ControlItem;
use dokka_scene::{Color, Overlay, Rect};
use dokka_theme::Theme;

use super::targets::control_center_targets;
use super::{ControlCenterIcons, ControlCenterProps, control_center_panel};

/// Para `fuse`: hueco desde el que dos piezas empiezan a atraerse (menor que el
/// de la rejilla, así en reposo ninguna cambia) y alcance de la mezcla.
pub const FUSE_REACH: f32 = 11.5;
pub const FUSE_BLEND: f32 = 16.0;

/// Zona de reposo de la pieza dentro de `bounds`, si se puede pulsar como
/// cristal. `None` en los deslizadores y en las piezas ocultas.
pub fn control_center_rest(
    bounds: Rect,
    props: &ControlCenterProps,
    item: ControlItem,
) -> Option<Rect> {
    let local = local_rest(props, item)?;
    Some(Rect {
        x: local.x + bounds.x,
        y: local.y + bounds.y,
        ..local
    })
}

fn local_rest(props: &ControlCenterProps, item: ControlItem) -> Option<Rect> {
    if matches!(item, ControlItem::Brightness | ControlItem::Sound) {
        return None;
    }
    let targets = control_center_targets(props.cells, props.hidden, props.brightness.is_some());
    targets.get(item)
}

/// El mismo tinte, algo más claro y más denso. Sin brillo no cambia, así la
/// pieza que solo se mueve conserva su color.
fn lit_tint(tint: Color, glow: f32) -> Color {
    let up = |value: u8| (f32::from(value) + (255.0 - f32::from(value)) * glow * 0.15) as u8;
    Color::rgba(up(tint.red), up(tint.green), up(tint.blue), up(tint.alpha))
}

/// Como `control_center_panel` (sin editar), con las piezas reaccionando:
/// `presses` lleva un `Liquid` por pieza, en el orden de `ControlItem`.
pub fn control_center_liquid(
    theme: &Theme,
    icons: &ControlCenterIcons,
    bounds: Rect,
    props: &ControlCenterProps,
    presses: &[Liquid; 13],
) -> Overlay {
    let mut moved = props.clone();
    let mut lit = Vec::new();
    for item in ControlItem::FACTORY_ORDER {
        let press = &presses[item as usize];
        let Some(rest) = local_rest(props, item) else {
            continue;
        };
        let now = press.flex(rest);
        if now != rest || press.glow() > 0.0 {
            moved.motion.set(item, Some(now));
            lit.push((now, press.glow()));
        }
    }
    let mut overlay = control_center_panel(theme, icons, bounds, &moved, false);
    for (local, glow) in lit {
        let (x, y) = (local.x + bounds.x, local.y + bounds.y);
        for tile in &mut overlay.tiles {
            if (tile.bounds.x - x).abs() < 0.5 && (tile.bounds.y - y).abs() < 0.5 {
                tile.tint = lit_tint(tile.tint, glow);
            }
        }
    }
    overlay
}
