use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::convert::FromWasmAbi;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent, MouseEvent, WheelEvent};

use crate::demo::{Demo, Input};
use crate::fonts::load_icon_font;
use crate::site_messages::listen_to_site;
use crate::site_theme::watch_site_theme;

fn fail(message: &str) -> JsValue {
    JsValue::from_str(message)
}

type Frame = Closure<dyn FnMut(f64)>;

struct Stage {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    demo: RefCell<Box<dyn Demo>>,
    size: Cell<(f32, f32)>,
    pending: Cell<bool>,
    /// El último alto que se pidió a la página.
    height: Cell<Option<f32>>,
    frame: RefCell<Option<Frame>>,
}

impl Stage {
    /// Ajusta el lienzo al tamaño de la ventana y a su densidad de píxeles.
    fn fit(&self) -> Result<(), JsValue> {
        let window = web_sys::window().ok_or_else(|| fail("no hay ventana"))?;
        let width = window.inner_width()?.as_f64().unwrap_or(0.0);
        let height = window.inner_height()?.as_f64().unwrap_or(0.0);
        let ratio = window.device_pixel_ratio();
        self.canvas.set_width((width * ratio).round() as u32);
        self.canvas.set_height((height * ratio).round() as u32);
        self.canvas
            .style()
            .set_property("width", &format!("{width}px"))?;
        self.canvas
            .style()
            .set_property("height", &format!("{height}px"))?;
        self.ctx.set_transform(ratio, 0.0, 0.0, ratio, 0.0, 0.0)?;
        self.size.set((width as f32, height as f32));
        Ok(())
    }

    fn render(&self, now_ms: f64) -> Result<bool, JsValue> {
        let Ok(mut demo) = self.demo.try_borrow_mut() else {
            return Ok(false);
        };
        let moving = demo.tick(now_ms);
        let (w, h) = self.size.get();
        self.ctx.save();
        self.ctx.clear_rect(0.0, 0.0, f64::from(w), f64::from(h));
        let drawn = demo.draw(&self.ctx, (w, h));
        self.ctx.restore();
        drawn?;
        drop(demo);
        // Lo que se despliega o se recoge cambia el alto que hace falta.
        announce_height(self);
        Ok(moving)
    }
}

/// Pide un fotograma si no hay uno ya pedido.
fn schedule(stage: &Rc<Stage>) {
    if stage.pending.replace(true) {
        return;
    }
    if let (Some(window), Some(frame)) = (web_sys::window(), stage.frame.borrow().as_ref()) {
        let _ = window.request_animation_frame(frame.as_ref().unchecked_ref());
    }
}

/// Entrega la entrada a la demo; devuelve `true` si la demo la usó (pidió repintar).
fn send(stage: &Rc<Stage>, input: Input) -> bool {
    let size = stage.size.get();
    let response = match stage.demo.try_borrow_mut() {
        Ok(mut demo) => demo.input(input, size),
        Err(_) => return false,
    };
    let cursor = if response.pointer {
        "pointer"
    } else {
        "default"
    };
    let _ = stage.canvas.style().set_property("cursor", cursor);
    if response.redraw {
        schedule(stage);
    }
    response.redraw
}

fn listen<E: FromWasmAbi + 'static>(
    target: &web_sys::EventTarget,
    name: &str,
    mut handler: impl FnMut(E) + 'static,
) -> Result<(), JsValue> {
    let closure = Closure::<dyn FnMut(E)>::new(move |event: E| handler(event));
    target.add_event_listener_with_callback(name, closure.as_ref().unchecked_ref())?;
    closure.forget();
    Ok(())
}

/// Monta la demo en la página: crea el lienzo, conecta el ratón, la rueda, el
/// teclado y el tamaño de la ventana, carga la fuente de iconos y pinta.
pub fn run(demo: impl Demo + 'static) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| fail("no hay ventana"))?;
    let document = window.document().ok_or_else(|| fail("no hay documento"))?;
    let body = document.body().ok_or_else(|| fail("no hay body"))?;
    body.set_attribute("style", "margin:0;overflow:hidden")?;

    let canvas: HtmlCanvasElement = document
        .create_element("canvas")?
        .dyn_into()
        .map_err(|_| fail("no se pudo crear el canvas"))?;
    canvas.set_attribute("style", "display:block;outline:none")?;
    canvas.set_tab_index(0);
    body.append_child(&canvas)?;
    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")?
        .ok_or_else(|| fail("el canvas no tiene contexto 2d"))?
        .dyn_into()
        .map_err(|_| fail("contexto 2d inválido"))?;

    let stage = Rc::new(Stage {
        canvas: canvas.clone(),
        ctx,
        demo: RefCell::new(Box::new(demo)),
        size: Cell::new((0.0, 0.0)),
        pending: Cell::new(false),
        height: Cell::new(None),
        frame: RefCell::new(None),
    });
    stage.fit()?;
    announce_height(&stage);

    let frame = {
        let stage = Rc::clone(&stage);
        Closure::<dyn FnMut(f64)>::new(move |now: f64| {
            stage.pending.set(false);
            if let Ok(true) = stage.render(now) {
                schedule(&stage);
            }
        })
    };
    *stage.frame.borrow_mut() = Some(frame);

    let target: &web_sys::EventTarget = canvas.as_ref();
    let offset = |event: &MouseEvent| (event.offset_x() as f32, event.offset_y() as f32);
    {
        let stage = Rc::clone(&stage);
        listen(target, "mousemove", move |e: MouseEvent| {
            let (x, y) = offset(&e);
            send(&stage, Input::Move { x, y });
        })?;
    }
    {
        let stage = Rc::clone(&stage);
        listen(target, "mousedown", move |e: MouseEvent| {
            let (x, y) = offset(&e);
            let _ = stage.canvas.focus();
            // Un clic con modificador avisa antes, como una tecla más.
            if e.ctrl_key() || e.meta_key() {
                let key = "Ctrl+Click".to_owned();
                send(&stage, Input::Key { key });
            } else if e.shift_key() {
                let key = "Shift+Click".to_owned();
                send(&stage, Input::Key { key });
            }
            send(&stage, Input::Down { x, y });
        })?;
    }
    // El clic derecho es de la demo: no debe salir el menú del navegador.
    listen(target, "contextmenu", |e: MouseEvent| e.prevent_default())?;
    {
        let stage = Rc::clone(&stage);
        listen(target, "mouseup", move |e: MouseEvent| {
            let (x, y) = offset(&e);
            send(&stage, Input::Up { x, y });
        })?;
    }
    {
        let stage = Rc::clone(&stage);
        listen(target, "mouseleave", move |_: MouseEvent| {
            send(&stage, Input::Leave);
        })?;
    }
    {
        let stage = Rc::clone(&stage);
        listen(target, "wheel", move |e: WheelEvent| {
            // Solo se frena el desplazamiento de la página si la demo usó la rueda;
            // si no, la página sigue bajando aunque el cursor esté sobre la demo.
            let used = send(
                &stage,
                Input::Wheel {
                    x: e.offset_x() as f32,
                    y: e.offset_y() as f32,
                    delta: e.delta_y() as f32,
                },
            );
            if used {
                e.prevent_default();
            }
        })?;
    }
    {
        let stage = Rc::clone(&stage);
        listen(target, "keydown", move |e: KeyboardEvent| {
            let mut key = e.key();
            // Con AltGr llegan Ctrl y Alt a la vez: eso es escribir, no un atajo.
            if e.ctrl_key() && !e.alt_key() && key.chars().count() == 1 {
                key = format!("Ctrl+{key}");
                e.prevent_default();
            } else if e.shift_key()
                && matches!(
                    &*key,
                    "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End"
                )
            {
                key = format!("Shift+{key}");
            }
            send(&stage, Input::Key { key });
        })?;
    }
    {
        let stage = Rc::clone(&stage);
        listen(window.as_ref(), "resize", move |_: web_sys::Event| {
            let _ = stage.fit();
            schedule(&stage);
        })?;
    }

    // Los glifos de los iconos salen de una fuente que llega después: se repinta al estar lista.
    {
        let stage = Rc::clone(&stage);
        load_icon_font(move || schedule(&stage))?;
    }
    {
        let stage = Rc::clone(&stage);
        watch_site_theme(move || schedule(&stage))?;
    }
    {
        let stage = Rc::clone(&stage);
        listen_to_site(move |id| {
            let applied = stage
                .demo
                .try_borrow_mut()
                .is_ok_and(|mut demo| demo.set_variant(id));
            if applied {
                schedule(&stage);
            }
        })?;
    }
    schedule(&stage);
    Ok(())
}

/// Avisa a la página que contiene el iframe del alto que necesita la demo
/// (`{ tipo: "tamano", alto }`), para que ajuste el marco sin un tamaño fijo.
fn announce_height(stage: &Stage) {
    let Ok(demo) = stage.demo.try_borrow() else {
        return;
    };
    let Some(height) = demo.preferred_height(stage.size.get().0) else {
        return;
    };
    if stage.height.replace(Some(height)) == Some(height) {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(Some(parent)) = window.parent() else {
        return;
    };
    let message = js_sys::Object::new();
    let _ = js_sys::Reflect::set(
        &message,
        &JsValue::from_str("tipo"),
        &JsValue::from_str("tamano"),
    );
    let _ = js_sys::Reflect::set(
        &message,
        &JsValue::from_str("alto"),
        &JsValue::from_f64(f64::from(height)),
    );
    if let Ok(origin) = window.location().origin() {
        let _ = parent.post_message(&message, &origin);
    }
}
