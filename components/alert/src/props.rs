use dokka_scene::IconImage;
use dokka_text_field::TextEdit;

/// Ancho de un texto dado su tamaño y si va en negrita; solo tu pintor lo sabe.
pub type Measure<'a> = dyn Fn(&str, f32, bool) -> f32 + 'a;

/// Qué hace un botón, y por tanto cómo se ve y qué tecla lo pulsa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AlertRole {
    /// El principal, en azul: lo pulsa Intro.
    Default,
    /// Cancelar: lo pulsa Escape.
    Cancel,
    /// Borra algo: en rojo.
    Destructive,
    #[default]
    Normal,
}

#[derive(Debug, Clone, Copy)]
pub struct AlertButton<'a> {
    /// Un verbo, mejor que "Aceptar".
    pub label: &'a str,
    pub role: AlertRole,
}

impl<'a> AlertButton<'a> {
    pub const fn new(label: &'a str, role: AlertRole) -> Self {
        Self { label, role }
    }
}

/// Qué dice la alerta y cómo está.
#[derive(Debug, Clone, Default)]
pub struct AlertProps<'a> {
    pub title: &'a str,
    /// Texto bajo el título; vacío si no lleva.
    pub body: &'a str,
    /// Icono de la app.
    pub icon: Option<IconImage>,
    /// Triángulo de precaución, con el icono de la app en pequeño. Con mesura.
    pub caution: bool,
    /// Hasta tres, de izquierda a derecha: el principal el último. Si son tres
    /// o no caben, se apilan con el último arriba.
    pub buttons: &'a [AlertButton<'a>],
    /// Texto de la casilla; vacío si no lleva.
    pub check: &'a str,
    pub checked: bool,
    /// Lo escrito en el campo, si la alerta pide algo.
    pub field: Option<&'a TextEdit>,
    /// El campo oculta lo escrito.
    pub secure: bool,
    pub placeholder: &'a str,
    /// Fase del parpadeo del cursor.
    pub caret_visible: bool,
    pub hovered: Option<usize>,
    pub pressed: Option<usize>,
}

/// Qué hay bajo un punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertHit {
    Button(usize),
    Check,
    Field,
    /// La ✕ del campo.
    Clear,
}

/// El botón que pulsa la tecla: Intro el principal y Escape el de cancelar.
pub fn alert_key(buttons: &[AlertButton], key: &str) -> Option<usize> {
    let role = match key {
        "Enter" => AlertRole::Default,
        "Escape" => AlertRole::Cancel,
        _ => return None,
    };
    buttons.iter().position(|button| button.role == role)
}
