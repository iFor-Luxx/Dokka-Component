//! Calendario del mes con su píldora de navegación. Es el panel que se abre
//! desde el reloj, y el mismo dibujo que usa Date Picker. Tocar el título
//! cambia los días por ruedas de mes y año.

mod calendar;
mod month;
mod navigation;
mod parts;
mod props;
mod view;

pub use calendar::{
    CALENDAR_WIDTH, CalendarHit, CalendarProps, MONTH_WIDTHS, MonthSlide, calendar,
    calendar_height, calendar_hit, calendar_size, calendar_wheels_center,
};
pub use dokka_nav_pill::{Liquid, NavHalf, NavPillIcons};
pub use dokka_wheel_picker::{
    WHEEL_HEIGHT, Wheel, WheelColumn, WheelParts, wheel_column_at, wheel_columns, wheel_offset,
};
pub use month::{calendar_month, month_names};
pub use navigation::{calendar_hovered, calendar_nav_pill, calendar_pill_props, calendar_step};
pub use parts::{Parts, faded};
pub use props::{CalendarMonth, Date};
pub use view::{CalendarPanel, calendar_panel, calendar_panel_size};
