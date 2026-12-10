use dokka_ui::scene::{Color, Rect, Scene};
use dokka_ui::theme::Theme;
use dokka_ui::widgets::{
    ClockCity, ClockTime, WidgetLook, WidgetSize, WidgetStyle, clock_widget, widget_card,
    widget_size,
};

pub(crate) fn ejemplo(_theme: &Theme, scene: &mut Scene) {
    let look = WidgetLook {
        style: WidgetStyle::FullColor,
        dark: false,
        tint: Color::rgba(0, 122, 255, 255),
        glass: 0.5,
    };
    let size = widget_size(WidgetSize::Small);
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    let cities = [ClockCity {
        name: "Madrid",
        offset: "Hoy",
        time: ClockTime {
            hour: 9,
            minute: 41,
            second: 0.0,
        },
    }];
    scene.flat_panels.push(widget_card(&look, bounds));
    let parts = clock_widget(&look, bounds, WidgetSize::Small, &cities);
    scene.flat_panels.extend(parts.panels);
    scene.icons.extend(parts.icons);
    scene.texts.extend(parts.texts);
}
