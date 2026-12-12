//! Selector de fecha y hora con las formas de Apple y Liquid Glass:
//!
//! - **Compacto**: una fila con la fecha en una cápsula; al tocarla se
//!   despliega ([`Unfold`]) en un calendario flotante.
//! - **En línea**: un interruptor abre el calendario dentro de la propia fila.
//! - **Calendario**: el calendario suelto que se abre desde el reloj
//!   ([`calendar_panel`]).
//! - **Ruedas**: la hora se gira en columnas ([`Wheel`]).
//!
//! Tocar el título del calendario cambia los días por ruedas de mes y año.

mod dates;
mod row;

// La forma "campo": la fecha de corrido con un par de flechas.
pub use dates::{date_add, date_label, month_shift, time_label};
// El calendario es el de Calendar Panel.
pub use dokka_calendar_panel::{
    CALENDAR_WIDTH as DATE_PICKER_WIDTH, CalendarHit, CalendarPanel, CalendarProps, Date,
    MONTH_WIDTHS, MonthSlide, NavHalf, NavPillIcons, Parts, calendar, calendar_height,
    calendar_hit, calendar_hovered, calendar_nav_pill, calendar_panel, calendar_wheels_center,
    month_names,
};
pub use dokka_date_stepper::{
    DateEditor, DateHit, DateStepper, DateStepperProps, Liquid, date_stepper, date_stepper_control,
    date_stepper_hit,
};
pub use dokka_liquid::{Glide, Unfold};
pub use dokka_switch::{Lens, switch_liquid, switch_touch};
pub use dokka_wheel_picker::{
    WHEEL_HEIGHT, Wheel, WheelColumn, WheelParts, wheel_column_at, wheel_columns, wheel_offset,
};
pub use row::{ROW_HEIGHT, date_picker_card, date_picker_pill, date_picker_row};
