use dokka_option_card::OptionRow;

/// Pantalla del asistente.
#[derive(Debug, Clone, Copy, Default)]
pub enum SetupScreen<'a> {
    /// Logo, nombre y botón de instalar.
    #[default]
    Welcome,
    /// Opciones antes de instalar.
    Options {
        /// Hasta dos filas con interruptor.
        rows: &'a [OptionRow<'a>],
    },
    /// Instalando.
    Installing {
        /// Avance de 0 a 1.
        fraction: f32,
        /// Qué se está haciendo.
        step: &'a str,
    },
    /// Terminó bien.
    Done,
    /// Algo salió mal.
    Error {
        /// Qué pasó, en una frase.
        detail: &'a str,
    },
    /// Confirmación antes de desinstalar.
    ConfirmUninstall {
        /// La casilla de borrar también los ajustes.
        remove_settings: bool,
    },
}

/// Control que se puede pulsar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupControl {
    /// Botón redondo de cerrar o volver.
    Round,
    /// Botón grande.
    Primary,
    /// Enlace bajo el botón.
    Link,
    /// Interruptor de una fila de opciones.
    Option(usize),
    /// Casilla de borrar los ajustes.
    Check,
}

/// Lo que necesita el asistente.
#[derive(Debug, Clone, Copy, Default)]
pub struct SetupWizardProps<'a> {
    /// Nombre de tu aplicación.
    pub app_name: &'a str,
    /// Frase bajo el nombre en la bienvenida.
    pub tagline: &'a str,
    /// Pantalla actual.
    pub screen: SetupScreen<'a>,
    /// Control con el cursor encima.
    pub hovered: Option<SetupControl>,
    /// Control que se está pulsando.
    pub pressed: Option<SetupControl>,
}
