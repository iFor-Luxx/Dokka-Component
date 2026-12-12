/// Lo que hace el cristal con lo que hay detrás de él.
///
/// Todos los componentes de cristal usan este mismo tipo; lo único que cambia
/// de uno a otro son estos números, que se eligen de `presets`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glass {
    /// Radio del desenfoque del fondo, en píxeles lógicos.
    pub blur: f32,
    /// Saturación del fondo: 1,0 lo deja igual; más, lo aviva.
    pub saturation: f32,
    /// Cuánto se curva la luz en el borde, en píxeles lógicos. 0 es plano.
    pub bend: f32,
    /// Aumento del fondo bajo el cristal: 1,0 no lo cambia.
    pub magnify: f32,
    /// Opacidad de la base blanca que aclara el fondo (acrílico): 0 no la pone.
    pub luminosity: f32,
    /// Opacidad del tinte a lo largo del alto (arriba, 35 %, 75 % y abajo). Todo 0 no tiñe.
    pub body: [f32; 4],
    /// Color del tinte, de 0 a 1 por canal.
    pub tone: [f32; 3],
    /// Fuerza del filo de luz del borde, de 0 a 1. 0 no lo dibuja.
    pub shine: f32,
    /// Dónde caen, a lo largo del alto (de 0 a 1), el segundo y el tercer punto de `body`.
    pub stops: [f32; 2],
    /// Brillo de las gotas: cuánto del color del borde se ve arriba (0,25 en una gota) y, con él, el
    /// filo en diagonal. 0 no los pone.
    pub sheen: f32,
    /// Hilo oscuro por fuera del borde: opacidad en las puntas redondas y en el resto (cápsulas).
    /// Todo 0 no lo pone.
    pub thread: [f32; 2],
    /// Fuerza del filo de luz vertical (fuerte arriba y abajo, casi nada a los lados). 0 no lo pone.
    pub rim: f32,
    /// Resplandor blanco hacia dentro del borde y hilo de luz algo más abajo (Centro de control):
    /// su fuerza de 0 a 1. 0 no los pone.
    pub glow: f32,
    /// Franja del borde que enseña el fondo ampliado, como una lente: ancho (px lógicos, centrado en
    /// el borde), desenfoque y aumento. Ancho 0 no la pone.
    pub band: [f32; 3],
    /// Curvado por escalones, como el del lienzo web: cuántos anillos y cuánto mide cada uno (px
    /// lógicos). Cada anillo toma el fondo algo más ampliado que el de dentro. Con 0 anillos el
    /// curvado es continuo.
    pub rings: [f32; 2],
}

impl Glass {
    /// El mismo cristal para el tema oscuro: tinte gris oscuro, algo más denso y filo más suave.
    pub fn dark(self) -> Self {
        if self.body == [0.0; 4] {
            return self;
        }
        Self {
            body: self.body.map(|alpha| alpha + 0.08),
            tone: [34.0 / 255.0, 34.0 / 255.0, 40.0 / 255.0],
            shine: self.shine * 0.45,
            ..self
        }
    }
}

impl Default for Glass {
    /// Un cristal que no cambia el fondo.
    fn default() -> Self {
        Self {
            blur: 0.0,
            saturation: 1.0,
            bend: 0.0,
            magnify: 1.0,
            luminosity: 0.0,
            body: [0.0; 4],
            tone: [1.0; 3],
            shine: 0.0,
            stops: [0.35, 0.75],
            sheen: 0.0,
            thread: [0.0; 2],
            rim: 0.0,
            glow: 0.0,
            band: [0.0; 3],
            rings: [0.0; 2],
        }
    }
}
