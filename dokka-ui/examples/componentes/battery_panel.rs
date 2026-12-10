use dokka_ui::battery_panel::{
    BatteryPanelIcons, BatteryPanelProps, EnergyMode, battery_panel, battery_panel_size,
};
use dokka_ui::model::{BatteryKind, BatteryPanelStyle, DeviceBattery};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let devices = [DeviceBattery {
        id: "equipo".to_owned(),
        name: "Equipo".to_owned(),
        kind: BatteryKind::Computer,
        percent: 72,
        charging: false,
        stale_minutes: None,
    }];
    let props = BatteryPanelProps {
        devices: &devices,
        style: BatteryPanelStyle::List,
        plugged: false,
        minutes_to_full: None,
        mode: EnergyMode::Automatic,
        apps: &[],
        highlighted: None,
    };
    let size = battery_panel_size(&props);
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    let icons = BatteryPanelIcons::new(theme);
    scene.overlay = Some(battery_panel(theme, &icons, bounds, &props));
}
