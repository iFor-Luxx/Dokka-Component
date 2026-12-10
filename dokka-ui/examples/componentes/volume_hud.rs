use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;
use dokka_ui::volume_hud::{HudStyle, VolumeHudProps, volume_hud, volume_hud_bounds};

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let screen = Rect {
        x: 0.0,
        y: 0.0,
        width: 800.0,
        height: 600.0,
    };
    let props = VolumeHudProps {
        style: HudStyle::GoldenGate,
        level: 0.5,
        muted: false,
        device: "Altavoces",
    };
    let bounds = volume_hud_bounds(props.style, screen, None);
    scene.overlay = Some(volume_hud(theme, bounds, &props));
}
