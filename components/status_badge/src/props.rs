/// Qué comunica la insignia.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StatusKind {
    /// Verde con un check: todo salió bien.
    #[default]
    Success,
    /// Naranja con "!": algo necesita atención.
    Warning,
}
