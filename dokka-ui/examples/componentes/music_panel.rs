use dokka_ui::music_panel::{
    MusicPanelIcons, MusicPanelState, MusicStyle, MusicTrack, music_panel, music_panel_size,
};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let track = MusicTrack {
        title: "Amanecer".to_owned(),
        artist: "Los Faroles".to_owned(),
        album: "Primera luz".to_owned(),
        is_playing: true,
        position: 42.0,
        duration: 180.0,
        shuffle: false,
        repeat: false,
    };
    let size = music_panel_size(MusicStyle::MiniPlayer);
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    let parts = music_panel(
        theme,
        &MusicPanelIcons::new(theme),
        MusicStyle::MiniPlayer,
        bounds,
        Some(&track),
        None,
        MusicPanelState {
            hovered: None,
            pressed: None,
        },
    );
    scene.panels.push(parts.card);
    scene.icons.push(parts.artwork);
    scene.overlay = Some(parts.content);
}
