use dokka_scene::Rect;

use crate::layout::{network_switch_touch, placed};
use crate::rows::{Row, rows};
use crate::{NetworkHit, NetworkPanelData};

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Qué hay en el punto, si se puede pulsar.
pub fn network_hit(bounds: Rect, data: &NetworkPanelData, x: f32, y: f32) -> Option<NetworkHit> {
    if !data.is_wired() && inside(network_switch_touch(bounds), x, y) {
        return Some(NetworkHit::Switch);
    }
    placed(bounds, data)
        .into_iter()
        .find(|(_, area)| inside(*area, x, y))
        .and_then(|(row, _)| row.hit())
}

/// La fila siguiente (`step` 1) o anterior (-1) a `current`, para el teclado.
pub fn network_next(
    data: &NetworkPanelData,
    current: Option<NetworkHit>,
    step: isize,
) -> Option<NetworkHit> {
    let switch = (!data.is_wired()).then_some(NetworkHit::Switch);
    let all: Vec<_> = switch
        .into_iter()
        .chain(rows(data).into_iter().filter_map(Row::hit))
        .collect();
    let count = all.len() as isize;
    let from = match all.iter().position(|hit| Some(*hit) == current) {
        Some(at) => at as isize + step,
        None if step < 0 => count - 1,
        None => 0,
    };
    all.get(from.rem_euclid(count.max(1)) as usize).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Network, network_size};

    #[test]
    fn rows_answer_and_off_leaves_only_switch_and_settings() {
        let known = [Network {
            name: "Casa",
            secure: true,
        }];
        let mut data = NetworkPanelData {
            wifi_on: true,
            known: &known,
            ..NetworkPanelData::default()
        };
        let size = network_size(&data);
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: size.width,
            height: size.height,
        };
        let hits = |data: &NetworkPanelData| {
            let mut found: Vec<_> = (0..400)
                .filter_map(|y| network_hit(bounds, data, 20.0, y as f32))
                .collect();
            found.dedup();
            found
        };
        assert_eq!(
            hits(&data),
            [
                NetworkHit::Known(0),
                NetworkHit::OtherNetworks,
                NetworkHit::Settings
            ]
        );
        data.wifi_on = false;
        assert_eq!(hits(&data), [NetworkHit::Settings]);
        assert!(network_size(&data).height < size.height);
    }
}
