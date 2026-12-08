use dokka_date_stepper::DateEditor;
use dokka_model::DockPreferences;
use dokka_nav_pill::Liquid;
use dokka_slider::Swell;
use dokka_window_controls::TrafficButton;

/// Página que se muestra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SettingsPage {
    /// Lista de apartados generales.
    #[default]
    General,
    /// Ficha del equipo.
    About,
    /// Actualizaciones.
    Update,
    /// Almacenamiento.
    Storage,
    /// Fecha y hora.
    DateTime,
    /// Idioma y región.
    Language,
    /// Ajustes del dock.
    Dock,
    /// Orden de la barra superior.
    Menubar,
    /// Un apartado de la lista lateral que aún no tiene contenido.
    Empty(usize),
}

impl SettingsPage {
    /// Fila de la lista lateral a la que pertenece.
    pub fn section(self) -> usize {
        match self {
            Self::Dock => 1,
            Self::Menubar => 3,
            Self::Empty(section) => section,
            _ => 0,
        }
    }

    /// Página que abre una fila de la lista lateral.
    pub fn from_section(section: usize) -> Self {
        match section {
            0 => Self::General,
            1 => Self::Dock,
            3 => Self::Menubar,
            other => Self::Empty(other),
        }
    }
}

/// Una categoría de almacenamiento.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorageItem {
    /// Nombre.
    pub name: String,
    /// Tamaño ya formateado.
    pub size: String,
    /// Parte del disco, de 0 a 1.
    pub fraction: f32,
}

/// Los valores que enseñan las páginas. Todos viven en tu aplicación.
#[derive(Debug, Clone, Default)]
pub struct SettingsValues {
    /// Ajustes del dock.
    pub dock: DockPreferences,
    /// Elementos de la barra superior en su orden: nombre y si se ve.
    pub menubar: Vec<(String, bool)>,
    /// Fila de la barra que se arrastra y altura del cursor.
    pub drag: Option<(usize, f32)>,
    /// Batería de la barra: 0 solo icono, 1 con porcentaje.
    pub battery_style: usize,
    /// Fecha y hora automáticas.
    pub auto_time: bool,
    /// Formato de 24 horas.
    pub hour_24: bool,
    /// Zona horaria automática.
    pub auto_zone: bool,
    /// Servidor de hora.
    pub server: String,
    /// Se está editando el servidor: texto escrito.
    pub server_draft: Option<String>,
    /// Fecha y hora actuales, ya formateadas.
    pub now: String,
    /// Fecha que se edita a mano: día, mes, año, hora y minuto.
    pub manual: Option<[u16; 5]>,
    /// Edición de esa fecha: campo elegido y flecha que se mantiene.
    pub date_editor: DateEditor,
    /// Zonas horarias.
    pub zones: Vec<String>,
    /// Zona elegida.
    pub zone: usize,
    /// La lista de zonas está abierta.
    pub zone_open: bool,
    /// Primera zona visible.
    pub zone_first: usize,
    /// Idiomas del usuario; el primero es el principal.
    pub languages: Vec<String>,
    /// Línea de ejemplo: fecha larga, corta y un número.
    pub language_example: String,
    /// Formatos de solo lectura: nombre y valor.
    pub formats: Vec<(String, String)>,
    /// La semana empieza el lunes.
    pub monday: bool,
    /// No se puede cambiar la fecha sin permisos de administrador.
    pub needs_admin: bool,
    /// Disco del sistema, como "Disco del sistema (C:)".
    pub drive: String,
    /// Capacidad del disco, ya formateada.
    pub drive_total: String,
    /// Uso en una frase, como "212 GB usados de 512 GB".
    pub storage_summary: String,
    /// Categorías de almacenamiento.
    pub storage: Vec<StorageItem>,
    /// Otros discos: nombre y espacio libre.
    pub other_disks: Vec<(String, String)>,
    /// Nombre del equipo.
    pub device: String,
    /// Es un portátil.
    pub portable: bool,
    /// Datos del equipo: nombre y valor.
    pub specs: Vec<(String, String)>,
    /// Nombre del sistema operativo.
    pub os_name: String,
    /// Versión del sistema operativo.
    pub os_version: String,
    /// Nombre de la pantalla.
    pub display_name: String,
    /// Resolución de la pantalla.
    pub resolution: String,
    /// Espacio libre del disco del sistema, en una frase.
    pub disk_free: String,
    /// Versión de tu aplicación.
    pub version: String,
    /// Situación de las actualizaciones, como "Al día".
    pub update_status: String,
    /// Hay una versión nueva: aparece "Ver".
    pub new_version: bool,
    /// Buscar actualizaciones automáticamente.
    pub auto_update: bool,
    /// Recibir versiones de prueba.
    pub test_versions: bool,
    /// Se puede desinstalar.
    pub can_uninstall: bool,
}

/// Lo que necesita la ventana.
#[derive(Debug, Clone, Copy)]
pub struct SettingsWindowProps<'a> {
    /// Nombre de tu aplicación.
    pub app_name: &'a str,
    /// Página actual.
    pub page: SettingsPage,
    /// Muestra la cabecera grande (icono, título y ayuda) en General. Con
    /// `false`, la página empieza directamente por sus filas.
    pub header: bool,
    /// Valores de las páginas.
    pub values: &'a SettingsValues,
    /// Texto del buscador.
    pub query: &'a str,
    /// El buscador tiene el cursor.
    pub search_focused: bool,
    /// Desplazamiento del contenido.
    pub scroll: f32,
    /// Control bajo el cursor.
    pub hovered: Option<SettingsControl>,
    /// Hay una página anterior.
    pub can_back: bool,
    /// Hay una página siguiente.
    pub can_forward: bool,
    /// Lentes de los tiradores: tamaño de los iconos y ampliación.
    pub swells: [Swell; 2],
    /// Movimiento de la píldora de atrás y adelante.
    pub nav: Liquid,
    /// Movimiento de las flechas de la fecha.
    pub date_press: Liquid,
}

/// Control que se puede pulsar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsControl {
    /// Semáforos de la ventana.
    Traffic(TrafficButton),
    /// El buscador.
    Search,
    /// La ✕ que borra la búsqueda.
    ClearSearch,
    /// Una fila de la lista lateral.
    Section(usize),
    /// Página anterior.
    Back,
    /// Página siguiente.
    Forward,
    /// Abrir una página desde General.
    Open(SettingsPage),
    /// La X de la cabecera: al pulsarla, pon `header` en `false`.
    CloseHeader,
    /// Deslizador del tamaño de los iconos del dock.
    IconScale,
    /// Interruptor de la lupa del dock.
    Magnification,
    /// Deslizador de la cantidad de lupa.
    Strength,
    /// Posición del dock: 0 izquierda, 1 abajo, 2 derecha.
    Position(usize),
    /// Ocultar el dock con apps a pantalla completa.
    AutoHide,
    /// Animar al abrir apps.
    AnimateLaunch,
    /// Puntos de apps abiertas.
    Indicators,
    /// Vistas previas de ventanas.
    Previews,
    /// Fila de la barra superior, para arrastrarla.
    MenubarRow(usize),
    /// Interruptor de una fila de la barra superior.
    MenubarSwitch(usize),
    /// Estilo de la batería de la barra.
    BatteryStyle(usize),
    /// Fecha y hora automáticas.
    AutoTime,
    /// Cambiar el servidor de hora.
    EditServer,
    /// Guardar el servidor.
    ApplyServer,
    /// Descartar el servidor.
    CancelServer,
    /// Cambiar la fecha a mano.
    EditDate,
    /// Elegir un número de la fecha.
    DateField(usize),
    /// Flecha de la fecha: 1 sube, -1 baja.
    DateStep(i8),
    /// Formato de 24 horas.
    Hour24,
    /// Zona horaria automática.
    AutoZone,
    /// Abrir o cerrar la lista de zonas.
    ZoneList,
    /// Elegir una zona.
    Zone(usize),
    /// Primer día de la semana: 0 domingo, 1 lunes.
    WeekStart(usize),
    /// Abrir los ajustes de idioma del sistema.
    LanguageSettings,
    /// Abrir los ajustes de fecha del sistema.
    DateSettings,
    /// Abrir los ajustes de pantalla.
    DisplaySettings,
    /// Abrir los ajustes de almacenamiento.
    StorageSettings,
    /// Abrir el informe del sistema.
    SystemReport,
    /// Vaciar la papelera.
    EmptyTrash,
    /// Ver la versión nueva.
    ViewUpdate,
    /// Buscar ahora.
    CheckUpdates,
    /// Buscar actualizaciones automáticamente.
    AutoUpdate,
    /// Recibir versiones de prueba.
    TestVersions,
    /// Desinstalar tu aplicación.
    Uninstall,
}
