use dokka_ui::background_panel::{BackgroundApp, background_panel, background_size};
use dokka_ui::model::TrayItemId;
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let apps = [BackgroundApp::new(TrayItemId(1), "Sincronizador", None)];
    let size = background_size(apps.len());
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    scene.overlay = Some(background_panel(theme, bounds, &apps, None));
}
