use dokka_ui::control_center_panel::{
    ControlCenterIcons, ControlCenterProps, ControlMotionRects, control_center_panel,
    control_center_size,
};
use dokka_ui::model::{
    ControlCells, HiddenControls, NetworkKind, NetworkState, NowPlayingInfo, VolumeState,
};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = ControlCenterProps {
        network: NetworkState {
            kind: NetworkKind::Wifi,
            name: "Casa".to_owned(),
            has_internet: true,
            vpn: None,
        },
        volume: VolumeState {
            level: 0.5,
            is_muted: false,
        },
        now_playing: NowPlayingInfo {
            title: "Amanecer".to_owned(),
            artist: "Los Faroles".to_owned(),
            is_playing: true,
        },
        artwork: None,
        brightness: Some(0.8),
        hidden: HiddenControls::empty(),
        cells: ControlCells::default(),
        motion: ControlMotionRects::new([None; 13]),
        lifted: None,
        ghost: None,
        volume_swell: Default::default(),
        brightness_swell: Default::default(),
    };
    let size = control_center_size(props.cells, props.hidden, props.brightness, false);
    let bounds = Rect {
        x: 0.0,
        y: 0.0,
        width: size.width,
        height: size.height,
    };
    let icons = ControlCenterIcons::new(theme);
    scene.overlay = Some(control_center_panel(theme, &icons, bounds, &props, false));
}
