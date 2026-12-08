use dokka_scene::IconImage;
use dokka_text_field::TextEdit;

/// Ancho de un texto dado su tamaño y si va en negrita; solo tu pintor lo sabe.
pub type Measure<'a> = dyn Fn(&str, f32, bool) -> f32 + 'a;

/// Qué dice una notificación y cómo está.
#[derive(Debug, Clone, Default)]
pub struct NotificationProps<'a> {
    /// Título; hasta dos líneas.
    pub title: &'a str,
    /// Segundo título; vacío si no lleva.
    pub subtitle: &'a str,
    /// Texto; hasta tres líneas.
    pub body: &'a str,
    /// Icono de la app que avisa.
    pub icon: Option<IconImage>,
    /// Botones que salen al pasar el cursor.
    pub actions: &'a [&'a str],
    /// La respuesta que se está escribiendo; ocupa el sitio de las acciones.
    pub reply: Option<&'a TextEdit>,
    /// Fase del parpadeo del cursor de la respuesta.
    pub caret_visible: bool,
    /// Cuánto se han asomado la ✕ y las acciones, de 0 a 1.
    pub reveal: f32,
    /// Cuánto se ha abierto la ✕ en "Borrar todo", de 0 a 1.
    pub clear_all: f32,
    /// Acción bajo el cursor.
    pub hovered_action: Option<usize>,
}

/// Qué hay bajo un punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationHit {
    /// La ✕, o "Borrar todo".
    Close,
    /// Una acción.
    Action(usize),
    /// La casilla de la respuesta.
    Field,
    /// El botón de enviar.
    Send,
    /// El resto de la notificación: abre la app.
    Body,
}
