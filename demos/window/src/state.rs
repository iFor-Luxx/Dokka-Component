//! Dónde está la ventana y qué le hace el ratón.

use dokka_liquid::Glide;
use dokka_scene::Rect;
use dokka_web_canvas::{Input, Response};
use dokka_window::{WindowCorner, WindowHit, WindowStyle, window_hit};
use dokka_window_controls::TrafficButton;

/// `Glide` se detiene cerca de su meta en unidades grandes.
pub(crate) const FULL: f32 = 100.0;
const EDGE: f32 = 12.0;

#[derive(Debug, Clone, Copy)]
enum Held {
    /// Distancia del cursor a la esquina superior izquierda.
    Move(f32, f32),
    /// Distancia del cursor a la esquina inferior derecha.
    Size(f32, f32),
}

pub(crate) struct WindowDemo {
    pub style: WindowStyle,
    pub corner: WindowCorner,
    /// `None` hasta saber cuánto mide el lienzo.
    pub bounds: Option<Rect>,
    /// El tamaño anterior a ampliarla.
    restore: Option<Rect>,
    /// Desde dónde viaja al ampliarla o devolverla, y cuánto lleva.
    pub from: Rect,
    pub travel: Glide,
    /// De 0 (a la vista) a `FULL` (cerrada o guardada).
    pub gone: Glide,
    pub closed: bool,
    /// Guardada baja; cerrada se desvanece en su sitio.
    pub minimized: bool,
    pub active: bool,
    pub over_controls: bool,
    held: Option<Held>,
    last_frame: Option<f64>,
}

const NOWHERE: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 0.0,
    height: 0.0,
};

/// Tamaño al abrir y el menor al que se deja encoger.
fn sizes(style: WindowStyle) -> ((f32, f32), (f32, f32)) {
    match style {
        WindowStyle::Toolbar => ((560.0, 360.0), (400.0, 200.0)),
        WindowStyle::Title => ((460.0, 320.0), (260.0, 160.0)),
        WindowStyle::Panel => ((260.0, 360.0), (220.0, 200.0)),
    }
}

impl WindowDemo {
    pub(crate) fn new() -> Self {
        Self {
            style: WindowStyle::default(),
            corner: WindowCorner::default(),
            bounds: None,
            restore: None,
            from: NOWHERE,
            travel: Glide::at(FULL),
            gone: Glide::at(0.0),
            closed: false,
            minimized: false,
            active: true,
            over_controls: false,
            held: None,
            last_frame: None,
        }
    }

    pub(crate) fn choose_variant(&mut self, id: &str) -> bool {
        match id {
            "tahoe" => self.corner = WindowCorner::Tahoe,
            "golden" => self.corner = WindowCorner::GoldenGate,
            _ => {
                let style = match id {
                    "barra" => WindowStyle::Toolbar,
                    "titulo" => WindowStyle::Title,
                    "panel" => WindowStyle::Panel,
                    _ => return false,
                };
                *self = Self {
                    style,
                    corner: self.corner,
                    ..Self::new()
                };
            }
        }
        true
    }

    /// La ventana, centrada la primera vez y siempre dentro del lienzo.
    pub(crate) fn place(&mut self, size: (f32, f32)) -> Rect {
        let ((width, height), _) = sizes(self.style);
        let mut bounds = self.bounds.unwrap_or_else(|| {
            let width = width.min(size.0 - EDGE * 2.0);
            Rect {
                x: ((size.0 - width) / 2.0).round(),
                y: ((size.1 - height) / 2.0).round(),
                width,
                height,
            }
        });
        bounds.width = bounds.width.min(size.0 - EDGE * 2.0);
        bounds.x = bounds.x.min(size.0 - EDGE - bounds.width).max(EDGE);
        self.bounds = Some(bounds);
        bounds
    }

    /// Donde se pinta, también a medio camino de ampliarse.
    pub(crate) fn shown(&self, to: Rect) -> Rect {
        let t = (self.travel.value() / FULL).clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Rect {
            x: mix(self.from.x, to.x),
            y: mix(self.from.y, to.y),
            width: mix(self.from.width, to.width),
            height: mix(self.from.height, to.height),
        }
    }

    fn press(&mut self, button: TrafficButton, bounds: Rect, size: (f32, f32)) {
        if button == TrafficButton::Zoom {
            let to = self.restore.take().unwrap_or_else(|| {
                self.restore = Some(bounds);
                Rect {
                    x: EDGE,
                    y: EDGE,
                    width: size.0 - EDGE * 2.0,
                    height: size.1 - EDGE * 2.0,
                }
            });
            self.from = bounds;
            self.travel = Glide::at(0.0);
            self.travel.set_target(FULL);
            self.bounds = Some(to);
        } else {
            self.closed = true;
            self.minimized = button == TrafficButton::Minimize;
            self.over_controls = false;
            self.gone.set_target(FULL);
        }
    }

    fn drag(&mut self, x: f32, y: f32, size: (f32, f32)) {
        let (Some(held), Some(mut bounds)) = (self.held, self.bounds) else {
            return;
        };
        match held {
            Held::Move(dx, dy) => {
                bounds.x = (x - dx).min(size.0 - EDGE - bounds.width).max(EDGE);
                bounds.y = (y - dy).min(size.1 - EDGE - bounds.height).max(EDGE);
            }
            Held::Size(dx, dy) => {
                let (_, least) = sizes(self.style);
                bounds.width = (x + dx - bounds.x)
                    .min(size.0 - EDGE - bounds.x)
                    .max(least.0);
                bounds.height = (y + dy - bounds.y)
                    .min(size.1 - EDGE - bounds.y)
                    .max(least.1);
            }
        }
        self.restore = None;
        self.travel = Glide::at(FULL);
        self.bounds = Some(bounds);
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.place(size);
        let at = |x, y| window_hit(bounds, self.style, x, y);
        let mut pointer = false;
        let redraw = match input {
            Input::Move { x, y } => {
                if self.held.is_some() {
                    self.drag(x, y, size);
                    true
                } else {
                    let hit = (!self.closed).then(|| at(x, y)).flatten();
                    let over = matches!(hit, Some(WindowHit::Control(_)));
                    pointer = self.closed || over || hit == Some(WindowHit::Resize);
                    let changed = over != self.over_controls;
                    self.over_controls = over;
                    changed
                }
            }
            Input::Down { x, y } => {
                if self.closed {
                    self.closed = false;
                    self.active = true;
                    self.gone.set_target(0.0);
                } else {
                    let hit = at(x, y);
                    self.active = x >= bounds.x
                        && x < bounds.x + bounds.width
                        && y >= bounds.y
                        && y < bounds.y + bounds.height;
                    match hit {
                        Some(WindowHit::Control(button)) => self.press(button, bounds, size),
                        Some(WindowHit::Drag) => {
                            self.held = Some(Held::Move(x - bounds.x, y - bounds.y));
                        }
                        Some(WindowHit::Resize) => {
                            self.held = Some(Held::Size(
                                bounds.x + bounds.width - x,
                                bounds.y + bounds.height - y,
                            ));
                        }
                        None => {}
                    }
                }
                true
            }
            Input::Up { .. } => self.held.take().is_some(),
            Input::Leave => {
                self.held = None;
                std::mem::take(&mut self.over_controls)
            }
            Input::Wheel { .. } | Input::Key { .. } => false,
        };
        Response { redraw, pointer }
    }

    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .clamp(0.0, 0.05);
        let first = self.last_frame.is_none();
        let gone = if self.closed { FULL } else { 0.0 };
        let pending =
            (self.gone.value() - gone).abs() > 0.5 || (self.travel.value() - FULL).abs() > 0.5;
        let travelling = self.travel.tick(seconds * 1.8);
        let leaving = self.gone.tick(seconds * 1.8);
        let moving = travelling || leaving || (first && pending);
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}
