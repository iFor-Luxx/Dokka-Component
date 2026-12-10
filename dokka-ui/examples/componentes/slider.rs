use dokka_ui::scene::{Rect, Scene};
use dokka_ui::slider::{SliderColors, SliderProps, slider_panels, slider_track_bounds};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let track = slider_track_bounds(Rect {
        x: 20.0,
        y: 20.0,
        width: 280.0,
        height: 32.0,
    });
    let props = SliderProps {
        value: 0.4,
        neutral: None,
        active: true,
    };
    scene
        .flat_panels
        .extend(slider_panels(track, &props, &SliderColors::card(theme)));
}
