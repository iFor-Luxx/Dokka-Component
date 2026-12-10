use dokka_ui::model::AudioOutput;
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;
use dokka_ui::volume_panel::{VolumePanelIcons, VolumePanelProps, volume_panel, volume_panel_size};

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let outputs = [AudioOutput {
        id: "altavoces".to_owned(),
        name: "Altavoces".to_owned(),
        is_default: true,
    }];
    let props = VolumePanelProps {
        level: 0.55,
        is_muted: false,
        hovered: None,
        swell: Default::default(),
        mute_switch: Default::default(),
        mixer: None,
    };
    let size = volume_panel_size(&outputs, None);
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    let icons = VolumePanelIcons::new(theme);
    scene.overlay = Some(volume_panel(theme, &icons, bounds, &props, &outputs));
}
