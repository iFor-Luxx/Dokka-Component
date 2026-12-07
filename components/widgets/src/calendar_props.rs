/// Un evento del calendario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarEvent<'a> {
    /// Nombre.
    pub title: &'a str,
    /// Lugar; vacío si no tiene.
    pub place: &'a str,
    /// Hora (de 0 a 23) y minuto de inicio.
    pub start: (u16, u16),
    /// Hora y minuto de fin.
    pub end: (u16, u16),
}

/// Lo que muestra el widget.
#[derive(Debug, Clone, Copy)]
pub struct CalendarWidgetProps<'a> {
    /// Día de la semana de hoy, como "Lunes".
    pub weekday: &'a str,
    /// Día del mes.
    pub day: u16,
    /// Eventos de hoy, por hora.
    pub today: &'a [CalendarEvent<'a>],
    /// Eventos de mañana.
    pub tomorrow: &'a [CalendarEvent<'a>],
    /// Hora y minuto actuales.
    pub now: (u16, u16),
}
