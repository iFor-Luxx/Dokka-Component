//! Widgets de escritorio: calendario, reloj, baterías, tiempo, música y
//! recordatorios, en tres tamaños y tres estilos (a todo color, transparente y
//! teñido), en claro y en oscuro.
//!
//! Todos se dibujan sobre la misma tarjeta: [`widget_card`] da el fondo y
//! [`widget_palette`] los colores, también para hacer widgets propios.

// La tarjeta común.
mod palette;
mod parts;
mod size;
// Calendario.
mod calendar;
mod calendar_agenda;
mod calendar_events;
mod calendar_props;
mod calendar_timeline;
// Reloj.
mod clock;
mod clock_face;
// Baterías.
mod battery;
// Tiempo.
mod weather;
mod weather_sky;
// Música.
mod music;
mod music_glyphs;
mod music_layout;
// Recordatorios.
mod reminders;

pub use battery::battery_widget;
pub use calendar::calendar_widget;
pub use calendar_props::{CalendarEvent, CalendarWidgetProps};
pub use clock::{ClockCity, clock_widget};
pub use clock_face::ClockTime;
pub use music::{MusicWidgetProps, music_widget};
pub use music_layout::{MusicHit, music_widget_hit};
pub use palette::{WidgetLook, WidgetPalette, WidgetStyle, widget_palette};
pub use parts::WidgetParts;
pub use reminders::{Reminder, reminders_widget, reminders_widget_hit};
pub use size::{WIDGET_MARGIN, WIDGET_RADIUS, WidgetSize, widget_card, widget_size};
pub use weather::{DayForecast, HourForecast, WeatherWidgetProps, weather_widget};
pub use weather_sky::Sky;
