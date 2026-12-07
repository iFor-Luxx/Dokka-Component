//! Qué widget se ve, lo que cambia en cada uno y lo que hacen los toques.

use dokka_liquid::Glide;
use dokka_web_canvas::{Input, Response};
use dokka_widgets::{MusicHit, Reminder, WidgetParts, music_widget_hit, reminders_widget_hit};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::stage::Stage;
use crate::{
    desktop, sample_battery, sample_calendar, sample_clock, sample_music, sample_reminders,
    sample_weather,
};

/// Lo que se ve la marca de una tarea antes de irse.
const WAIT_MS: f64 = 1200.0;

/// Lo que se está mirando.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Shown {
    #[default]
    Desktop,
    Calendar,
    Clock,
    Battery,
    Weather,
    Music,
    Reminders,
}

/// De vacío a lleno.
fn filling() -> Glide {
    let mut reveal = Glide::at(0.0);
    reveal.set_target(1.0);
    reveal
}

fn fresh() -> Vec<Reminder<'static>> {
    sample_reminders::TASKS
        .map(|title| Reminder { title, done: false })
        .to_vec()
}

pub(crate) struct WidgetsDemo {
    stage: Stage,
    shown: Shown,
    /// Anillos de las baterías.
    reveal: Glide,
    song: usize,
    playing: bool,
    progress: f32,
    list: Vec<Reminder<'static>>,
    /// Se acaba de marcar algo: la cuenta empieza en el siguiente fotograma.
    marked: bool,
    /// Cuándo se quitan las marcadas.
    leaving: Option<f64>,
    last_frame: Option<f64>,
}

impl WidgetsDemo {
    pub(crate) fn new() -> Self {
        Self {
            stage: Stage::new(),
            shown: Shown::default(),
            reveal: filling(),
            song: 0,
            playing: false,
            progress: 0.3,
            list: fresh(),
            marked: false,
            leaving: None,
            last_frame: None,
        }
    }

    pub(crate) fn choose(&mut self, id: &str) -> bool {
        let shown = match id {
            "todos" => Shown::Desktop,
            "calendario" => Shown::Calendar,
            "reloj" => Shown::Clock,
            "bateria" => Shown::Battery,
            "tiempo" => Shown::Weather,
            "musica" => Shown::Music,
            "recordatorios" => Shown::Reminders,
            // Tamaño, estilo o tinte.
            _ => {
                self.reveal = filling();
                return self.stage.choose(id);
            }
        };
        self.shown = shown;
        self.reveal = filling();
        true
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let (look, bounds) = (self.stage.look(), self.stage.content(size));
        let music = (self.song, self.playing, self.progress);
        let widget = self.stage.size;
        let parts: WidgetParts = match self.shown {
            Shown::Desktop => return desktop::paint(ctx, &look, size),
            Shown::Calendar => sample_calendar::calendar(&look, bounds, widget),
            Shown::Clock => sample_clock::clock(&look, bounds, widget),
            Shown::Battery => sample_battery::battery(&look, bounds, widget, self.reveal.value()),
            Shown::Weather => sample_weather::weather(&look, bounds, widget),
            Shown::Music => sample_music::music(&look, bounds, widget, music),
            Shown::Reminders => sample_reminders::reminders(&look, bounds, widget, &self.list),
        };
        self.stage.paint(ctx, size, &parts)
    }

    pub(crate) fn handle(&mut self, input: Input, size: (f32, f32)) -> Response {
        let bounds = self.stage.content(size);
        let widget = self.stage.size;
        let (x, y, down) = match input {
            Input::Move { x, y } => (x, y, false),
            Input::Down { x, y } => (x, y, true),
            _ => return Response::default(),
        };
        let pointer = match self.shown {
            Shown::Music => {
                let hit = music_widget_hit(bounds, widget, x, y);
                if let Some(button) = hit.filter(|_| down) {
                    self.press(button);
                }
                hit.is_some()
            }
            Shown::Reminders => {
                let count = self.list.len();
                let row = reminders_widget_hit(bounds, widget, count, x, y);
                let reminder = row.and_then(|row| self.list.get_mut(row));
                if let Some(reminder) = reminder.filter(|_| down) {
                    reminder.done = !reminder.done;
                    self.marked = true;
                }
                row.is_some()
            }
            // Al tocarlo, los anillos se vuelven a llenar.
            Shown::Battery if down => {
                self.reveal = filling();
                false
            }
            _ => false,
        };
        Response {
            redraw: down,
            pointer,
        }
    }

    fn press(&mut self, button: MusicHit) {
        let songs = sample_music::SONGS.len();
        let step = match button {
            MusicHit::PlayPause => {
                self.playing = !self.playing;
                return;
            }
            MusicHit::Next => 1,
            MusicHit::Previous => songs - 1,
        };
        (self.song, self.progress) = ((self.song + step) % songs, 0.0);
    }

    /// Avanza las animaciones. Devuelve `true` mientras algo se mueva.
    pub(crate) fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        self.last_frame = Some(now_ms);
        let mut moving = self.stage.tick(now_ms);
        moving |= self.reveal.tick(seconds);
        if self.playing {
            // Una canción de tres minutos.
            self.progress += seconds / 180.0;
            if self.progress >= 1.0 {
                self.press(MusicHit::Next);
            }
        }
        if std::mem::take(&mut self.marked) {
            self.leaving = Some(now_ms + WAIT_MS);
        }
        if self.leaving.is_some_and(|at| now_ms >= at) {
            self.leaving = None;
            self.list.retain(|reminder| !reminder.done);
            if self.list.is_empty() {
                self.list = fresh();
            }
            moving = true;
        }
        // El reloj no se detiene.
        let ticking = matches!(self.shown, Shown::Clock | Shown::Desktop);
        moving || ticking || self.playing || self.leaving.is_some()
    }
}
