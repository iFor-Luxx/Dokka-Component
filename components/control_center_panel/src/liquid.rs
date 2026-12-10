//! Liquid Glass: la pieza que se mantiene pulsada crece, se enciende, se deja
//! arrastrar un poco y vuelve rebotando. Los deslizadores no: su tirador ya se
//! abre en lente.

use dokka_liquid::{Liquid, fluid_blend, fuse};
use dokka_model::ControlItem;
use dokka_scene::{Color, FusedGlass, GlassSource, LiquidPiece, Overlay, Panel, Rect};
use dokka_theme::Theme;

use super::targets::control_center_targets;
use super::{ControlCenterIcons, ControlCenterProps, control_center_panel};

/// Para `fuse`: hueco desde el que dos piezas empiezan a atraerse (menor que el
/// de la rejilla, así en reposo ninguna cambia) y alcance de la mezcla.
pub const FUSE_REACH: f32 = dokka_theme::control_center::FUSE_REACH;
pub const FUSE_BLEND: f32 = dokka_theme::control_center::FUSE_BLEND;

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
///
/// Marca cada pieza como gota en `Overlay::liquid` y, cuando alguna se aparta,
/// deja en `Overlay::fused` los grupos que se pintan como un solo cristal: el
/// pintor de Windows dibuja las dos cosas.
pub fn control_center_liquid(
    theme: &Theme,
    icons: &ControlCenterIcons,
    bounds: Rect,
    props: &ControlCenterProps,
    presses: &[Liquid; 13],
) -> Overlay {
    let mut moved = props.clone();
    let mut lit = Vec::new();
    let mut places = Vec::new();
    for item in ControlItem::FACTORY_ORDER {
        let press = &presses[item as usize];
        let Some(rest) = local_rest(props, item) else {
            continue;
        };
        let now = press.flex(rest);
        places.push(now);
        if now != rest || press.glow() > 0.0 {
            moved.motion.set(item, Some(now));
            lit.push((now, press.glow()));
        }
    }
    let mut overlay = control_center_panel(theme, icons, bounds, &moved, false);
    for (local, glow) in lit {
        if let Some(tile) = tile_at(&overlay.tiles, bounds, local)
            && let Some(tile) = overlay.tiles.get_mut(tile)
        {
            tile.tint = lit_tint(tile.tint, glow);
        }
    }
    overlay.liquid = places
        .into_iter()
        .filter_map(|local| tile_at(&overlay.tiles, bounds, local))
        .map(|tile| LiquidPiece {
            tile,
            source: GlassSource::Desktop,
        })
        .collect();
    overlay.fused = fused(&overlay, fluid_blend(presses, FUSE_BLEND));
    overlay
}

/// Índice de la pieza dibujada en `local`, relativo a la esquina del panel.
fn tile_at(tiles: &[Panel], bounds: Rect, local: Rect) -> Option<usize> {
    let (x, y) = (local.x + bounds.x, local.y + bounds.y);
    tiles.iter().position(|tile| {
        (tile.bounds.x - x).abs() < 0.5
            && (tile.bounds.y - y).abs() < 0.5
            && (tile.bounds.width - local.width).abs() < 0.5
    })
}

/// Grupos de gotas que ya se tocan o se atraen. Vacío en reposo.
fn fused(overlay: &Overlay, blend: f32) -> Vec<FusedGlass> {
    if blend < 1.0 {
        return Vec::new();
    }
    let shapes: Vec<Panel> = overlay
        .liquid
        .iter()
        .filter_map(|drop| overlay.tiles.get(drop.tile).copied())
        .collect();
    fuse(&shapes, FUSE_REACH, blend)
        .into_iter()
        .filter_map(|group| {
            // El aspecto común es el de la pieza más encendida.
            let look = group
                .members
                .iter()
                .filter_map(|slot| shapes.get(*slot))
                .max_by_key(|panel| panel.tint.alpha)
                .copied()?;
            Some(FusedGlass {
                members: group
                    .members
                    .iter()
                    .filter_map(|slot| overlay.liquid.get(*slot).map(|drop| drop.tile))
                    .collect(),
                outlines: group.outlines,
                look,
                source: GlassSource::Desktop,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use dokka_model::{
        ControlCells, HiddenControls, NetworkKind, NetworkState, NowPlayingInfo, VolumeState,
    };

    use super::*;
    use crate::{ControlMotionRects, control_center_liquid_at};

    fn props() -> ControlCenterProps {
        ControlCenterProps {
            network: NetworkState {
                kind: NetworkKind::Offline,
                name: String::new(),
                has_internet: false,
                vpn: None,
            },
            volume: VolumeState {
                level: 0.5,
                is_muted: false,
            },
            now_playing: NowPlayingInfo {
                title: String::new(),
                artist: String::new(),
                is_playing: false,
            },
            artwork: None,
            brightness: None,
            hidden: HiddenControls::default(),
            cells: ControlCells::default(),
            motion: ControlMotionRects::default(),
            lifted: None,
            ghost: None,
            volume_swell: Default::default(),
            brightness_swell: Default::default(),
        }
    }

    #[test]
    fn drops_are_marked_and_fuse_only_when_pulled() {
        let theme = dokka_theme::light();
        let icons = ControlCenterIcons::new(&theme);
        let (props, bounds) = (
            props(),
            Rect {
                x: 0.0,
                y: 0.0,
                width: 360.0,
                height: 600.0,
            },
        );
        let mut presses = [Liquid::default(); 13];
        let still = control_center_liquid(&theme, &icons, bounds, &props, &presses);
        assert!(!still.liquid.is_empty());
        assert!(still.fused.is_empty());

        let item = ControlItem::Desktop;
        let rest = control_center_rest(bounds, &props, item);
        assert!(rest.is_some());
        let Some(rest) = rest else { return };
        let (x, y) = (rest.x + rest.width / 2.0, rest.y + rest.height / 2.0);
        assert_eq!(control_center_liquid_at(bounds, &props, x, y), Some(item));
        let press = &mut presses[item as usize];
        press.press(x, y);
        press.drag(x - 200.0, y);
        for _ in 0..60 {
            press.tick(1.0 / 60.0);
        }
        let pulled = control_center_liquid(&theme, &icons, bounds, &props, &presses);
        assert_eq!(pulled.liquid.len(), still.liquid.len());
        assert!(!pulled.fused.is_empty());
    }
}
