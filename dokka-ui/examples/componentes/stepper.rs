use dokka_ui::scene::{Rect, Scene};
use dokka_ui::stepper::{StepperProps, StepperStyle, stepper, stepper_size};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let (width, height) = stepper_size(StepperStyle::Horizontal);
    let props = StepperProps {
        style: StepperStyle::Horizontal,
        at_max: false,
        at_min: false,
        focused: false,
        liquid: Default::default(),
    };
    let parts = stepper(
        theme,
        Rect {
            x: 20.0,
            y: 20.0,
            width,
            height,
        },
        &props,
    );
    scene.flat_panels.extend(parts.ring);
    scene.flat_panels.push(parts.capsule);
    scene.flat_panels.push(parts.divider);
    scene.icons.extend(parts.icons);
}
