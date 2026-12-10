use std::sync::Arc;

use dokka_ui::control_center_panel::{ControlCenterIcons, ControlCenterProps, ControlMotionRects};
use dokka_ui::control_gallery::{CATEGORY_COUNT, ControlGalleryProps, gallery_panel};
use dokka_ui::model::{
    ControlCells, HiddenControls, NetworkKind, NetworkState, NowPlayingInfo, VolumeState,
};
use dokka_ui::scene::{Drawing, Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let center = ControlCenterProps {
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
            title: String::new(),
            artist: String::new(),
            is_playing: false,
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
    let props = ControlGalleryProps {
        center,
        selected: 0,
        query: String::new(),
        list_scroll: 0.0,
        grid_scroll: 0.0,
        cursor_visible: false,
    };
    // La lupa y las insignias de categoría son dibujos de la app.
    let magnifier = Arc::new(Drawing { shapes: Vec::new() });
    let badges = vec![magnifier.clone(); CATEGORY_COUNT];
    let bounds = Rect {
        x: 0.0,
        y: 0.0,
        width: 640.0,
        height: 460.0,
    };
    let icons = ControlCenterIcons::new(theme);
    scene.overlay = Some(gallery_panel(
        theme, &icons, &magnifier, &badges, bounds, &props,
    ));
}
