//! Qué hay bajo el ratón y cómo se recorre con el teclado.

use dokka_scene::Rect;

use crate::layout::layout;
use crate::{BatteryHit, BatteryPanelProps};

/// Fila pulsable en ese punto.
pub fn battery_hit(bounds: Rect, x: f32, y: f32, props: &BatteryPanelProps) -> Option<BatteryHit> {
    layout(bounds, props)
        .rows
        .into_iter()
        .find(|(_, r)| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height)
        .map(|(hit, _)| hit)
}

/// Fila siguiente (`step` 1) o anterior (-1) a la señalada, dando la vuelta.
pub fn battery_next(
    bounds: Rect,
    props: &BatteryPanelProps,
    current: Option<BatteryHit>,
    step: isize,
) -> Option<BatteryHit> {
    let rows = layout(bounds, props).rows;
    let count = rows.len() as isize;
    if count == 0 {
        return None;
    }
    let at = current.and_then(|hit| rows.iter().position(|(other, _)| *other == hit));
    let next = match at {
        Some(at) => (at as isize + step).rem_euclid(count),
        None if step < 0 => count - 1,
        None => 0,
    };
    rows.get(next as usize).map(|(hit, _)| *hit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EnergyMode, battery_panel_size};
    use dokka_model::{BatteryKind, BatteryPanelStyle, DeviceBattery};
    use dokka_theme::battery_panel as measures;

    #[test]
    fn every_row_is_inside_the_panel_and_can_be_hit() {
        let devices = [DeviceBattery {
            id: "pc".into(),
            name: "Portátil".into(),
            kind: BatteryKind::Computer,
            percent: 80,
            charging: true,
            stale_minutes: None,
        }];
        let props = BatteryPanelProps {
            devices: &devices,
            style: BatteryPanelStyle::List,
            plugged: true,
            minutes_to_full: Some(70),
            mode: EnergyMode::Automatic,
            apps: &[],
            highlighted: None,
        };
        let size = battery_panel_size(&props);
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: size.width,
            height: size.height,
        };
        let rows = layout(bounds, &props).rows;
        assert_eq!(rows.len(), 4);
        // El círculo, con el mismo aire arriba que a la izquierda.
        assert_eq!(
            (measures::ROW_HEIGHT - measures::CIRCLE) / 2.0,
            measures::SIDE - measures::HIGHLIGHT_MARGIN
        );
        // Abajo, el mismo margen que a los lados.
        let last = rows[3].1;
        assert_eq!(size.height - (last.y + last.height), last.x);
        for (hit, area) in rows {
            assert!(area.y + area.height <= size.height);
            let (x, y) = (area.x + area.width / 2.0, area.y + area.height / 2.0);
            assert_eq!(battery_hit(bounds, x, y, &props), Some(hit));
        }
        assert_eq!(
            battery_next(bounds, &props, None, -1),
            Some(BatteryHit::Settings)
        );
    }
}
