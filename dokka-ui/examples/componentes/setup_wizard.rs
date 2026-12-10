use dokka_ui::scene::Scene;
use dokka_ui::setup_wizard::{SetupScreen, SetupWizardProps, setup_wizard};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = SetupWizardProps {
        app_name: "Mi app",
        tagline: "Lista en un momento",
        screen: SetupScreen::Welcome,
        hovered: None,
        pressed: None,
    };
    *scene = setup_wizard(theme, 0.0, 0.0, &props);
}
