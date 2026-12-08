use dokka_scene::IconImage;
use dokka_text_field::TextEdit;

/// Ancho de un texto dado su tamaño y si va en negrita; solo tu pintor lo sabe.
pub type Measure<'a> = dyn Fn(&str, f32, bool) -> f32 + 'a;

/// De dónde sale la hoja.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SheetPlace {
    /// Cuelga de lo alto de su ventana, como en macOS.
    #[default]
    Hanging,
    /// Sube desde abajo con una barrita para jalarla, como en iPhone y iPad.
    Bottom,
}

/// Qué hace un botón, y por tanto cómo se ve y qué tecla lo pulsa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SheetRole {
    /// El principal, en azul: lo pulsa Intro.
    Default,
    /// Cancelar: lo pulsa Escape.
    Cancel,
    /// Volver al paso anterior; no cierra la hoja.
    Back,
    #[default]
    Normal,
}

#[derive(Debug, Clone, Copy)]
pub struct SheetButton<'a> {
    /// Un verbo, mejor que "Aceptar".
    pub label: &'a str,
    pub role: SheetRole,
    /// Apagado mientras falte algo por rellenar.
    pub enabled: bool,
}

impl<'a> SheetButton<'a> {
    pub const fn new(label: &'a str, role: SheetRole) -> Self {
        Self {
            label,
            role,
            enabled: true,
        }
    }
}

/// Una fila del contenido.
#[derive(Debug, Clone)]
pub enum SheetItem<'a> {
    /// Una novedad: icono, título y explicación.
    Feature {
        icon: IconImage,
        title: &'a str,
        body: &'a str,
    },
    /// Etiqueta y campo de texto.
    Field {
        label: &'a str,
        edit: &'a TextEdit,
        placeholder: &'a str,
    },
    /// Etiqueta y casilla de opciones; el menú lo abre tu aplicación.
    Choice {
        label: &'a str,
        value: &'a str,
    },
    /// Botón de opción: de un grupo solo uno.
    Radio {
        label: &'a str,
        selected: bool,
    },
    Check {
        label: &'a str,
        checked: bool,
    },
    /// Texto a la izquierda e interruptor a la derecha.
    Switch {
        label: &'a str,
        on: bool,
    },
}

/// Qué dice la hoja y cómo está.
#[derive(Debug, Clone, Default)]
pub struct SheetProps<'a> {
    /// Si cuelga de arriba o sube desde abajo.
    pub place: SheetPlace,
    /// Solo abajo: las filas desde esta se ven al jalarla hacia arriba.
    pub fold: Option<usize>,
    /// Título de la hoja.
    pub title: &'a str,
    /// Texto bajo el título; vacío si no lleva.
    pub body: &'a str,
    /// Filas del contenido: campos, casillas, listas…
    pub items: &'a [SheetItem<'a>],
    /// De izquierda a derecha: el principal el último. Mejor no juntar
    /// Cancelar, Atrás y el principal.
    pub buttons: &'a [SheetButton<'a>],
    /// La fila cuyo campo tiene el foco.
    pub focused: Option<usize>,
    /// Fase del parpadeo del cursor.
    pub caret_visible: bool,
    /// Lo que está bajo el cursor.
    pub hovered: Option<SheetHit>,
    /// Botón que se mantiene pulsado.
    pub pressed: Option<usize>,
}

/// Qué hay bajo un punto. Los números de fila son los de `items`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetHit {
    Button(usize),
    Field(usize),
    /// La ✕ de un campo.
    Clear(usize),
    Choice(usize),
    /// Un botón de opción, una casilla o un interruptor.
    Mark(usize),
}

/// El botón que pulsa la tecla: Intro el principal (si está encendido) y
/// Escape el de cancelar.
pub fn sheet_key(buttons: &[SheetButton], key: &str) -> Option<usize> {
    let role = match key {
        "Enter" => SheetRole::Default,
        "Escape" => SheetRole::Cancel,
        _ => return None,
    };
    buttons
        .iter()
        .position(|button| button.role == role && button.enabled)
}
