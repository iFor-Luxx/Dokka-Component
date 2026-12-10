use dokka_ui::network_panel::{
    Network, NetworkIcons, NetworkPanelData, NetworkType, network_panel, network_size,
};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let known = [Network {
        name: "Casa",
        secure: true,
    }];
    let data = NetworkPanelData {
        kind: NetworkType::Wifi,
        name: "Casa",
        has_internet: true,
        wifi_on: true,
        hotspot: None,
        known: &known,
        others: &[],
        expanded: false,
        vpn: None,
        highlighted: None,
    };
    let size = network_size(&data);
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    scene.overlay = Some(network_panel(
        theme,
        &NetworkIcons::new(theme),
        bounds,
        &data,
    ));
}
