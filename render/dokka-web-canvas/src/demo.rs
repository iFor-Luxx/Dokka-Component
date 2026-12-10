use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

/// Lo que el usuario hace sobre la demo, en coordenadas lógicas del lienzo.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    /// El ratón se mueve.
    Move { x: f32, y: f32 },
    /// Se pulsa el botón principal.
    Down { x: f32, y: f32 },
    /// Se suelta el botón principal.
    Up { x: f32, y: f32 },
    /// El ratón sale del lienzo.
    Leave,
    /// La rueda se mueve; `delta` es positivo hacia abajo.
    Wheel { x: f32, y: f32, delta: f32 },
    /// Se pulsa una tecla (`key` es el valor de `KeyboardEvent.key`).
    Key { key: String },
}

/// Lo que la demo responde a una entrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Response {
    /// Hay algo nuevo que pintar.
    pub redraw: bool,
    /// El cursor está sobre algo pulsable: se muestra la mano.
    pub pointer: bool,
}

/// Una demo interactiva: guarda su estado, lo pinta y reacciona a la entrada.
/// El pintor web se ocupa del resto (lienzo, densidad de píxeles, eventos y
/// repintado con `requestAnimationFrame`).
pub trait Demo {
    /// Pinta el fotograma actual en un lienzo de `size` píxeles lógicos.
    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue>;

    /// Procesa una entrada y dice si hay que repintar y qué cursor mostrar.
    fn input(&mut self, input: Input, size: (f32, f32)) -> Response;

    /// Avanza las animaciones hasta `now_ms`. Devuelve `true` mientras siga
    /// habiendo movimiento y haga falta otro fotograma.
    fn tick(&mut self, _now_ms: f64) -> bool {
        false
    }

    /// Dónde está lo que dibuja la demo, para colocarlo cuando va dentro de otra.
    fn panel(&self, _size: (f32, f32)) -> Option<dokka_scene::Rect> {
        None
    }

    /// Alto que necesita la demo para verse completa, en píxeles lógicos. El sitio ajusta el
    /// marco a este valor; con `None` se queda con su alto por defecto.
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        None
    }

    /// Otra demo la ha colocado corrida `offset` respecto a su propio sitio.
    fn placed(&mut self, _offset: (f32, f32)) {}

    /// `true` si algo suyo fuera del panel, como un menú, cubre ese punto.
    fn covers(&self, _x: f32, _y: f32, _size: (f32, f32)) -> bool {
        false
    }

    /// Quien la aloja la ha cerrado: recoge lo que tuviera abierto.
    fn dismiss(&mut self) {}

    /// El sitio pide otro estilo (`id`) de los que ofrece la demo. Devuelve `true` si lo aplicó.
    fn set_variant(&mut self, _id: &str) -> bool {
        false
    }
}

/// `true` si el punto está dentro del rectángulo.
pub fn contains(rect: &dokka_scene::Rect, x: f32, y: f32) -> bool {
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
}

/// Rectángulo de `size` centrado en un lienzo de `canvas` píxeles lógicos.
pub fn centered(size: dokka_scene::Size, canvas: (f32, f32)) -> dokka_scene::Rect {
    dokka_scene::Rect {
        x: ((canvas.0 - size.width) / 2.0).round(),
        y: ((canvas.1 - size.height) / 2.0).round(),
        width: size.width,
        height: size.height,
    }
}
