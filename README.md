<h1 align="center">Dokka Components UI</h1>

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-blue?style=flat-square" alt="Licencia MIT" /></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-2024_edition-orange?style=flat-square" alt="Rust edición 2024" /></a>
  <img src="https://img.shields.io/badge/Componentes-53-violet?style=flat-square" alt="53 componentes" />
  <a href="https://github.com/iFor-Luxx/Dokka-Component"><img src="https://img.shields.io/badge/Código-abierto-emerald?style=flat-square" alt="Código abierto" /></a>
</p>

<h2 align="center">Componentes de escritorio con acabado macOS, en Rust nativo.</h2>

<p align="center">
  En web tienes miles de librerías UI. En Windows + Rust no hay nada: todo toca crearlo de cero. Dokka Components UI es esa pieza que falta: interruptores, deslizadores, dock, spotlight, centro de control, ventanas, tablas y más, con Liquid Glass y movimiento elástico. Sin webview, sin runtime.
</p>

<h3 align="center"><code>cargo install --git https://github.com/iFor-Luxx/Dokka-Component dokka</code> &nbsp;·&nbsp; <code>dokka add button</code></h3>

<p align="center">
  <img src="./Frame%203.webp" alt="Dokka Components UI en acción" width="960" />
</p>

## Cómo funciona

Tu aplicación guarda el estado. El componente devuelve qué dibujar: paneles, textos e iconos con su posición y color. Tu renderizador lo pinta. Así no impone ventanas ni marcos de trabajo.

```rust
use dokka_scene::{Panel, Rect};
use crate::components::switch::{SwitchProps, switch_panels, switch_touch};

const FILA: Rect = Rect { x: 0.0, y: 0.0, width: 320.0, height: 44.0 };

/// El estado vive en tu aplicación, no en el componente.
pub struct Ajustes {
    pub wifi: bool,
}

impl Ajustes {
    pub fn dibujar(&self) -> [Panel; 2] {
        let tema = dokka_theme::light();
        switch_panels(&tema, switch_touch(FILA), &SwitchProps { on: self.wifi })
    }

    pub fn clic(&mut self, x: f32, y: f32) {
        let zona = switch_touch(FILA);
        let dentro_x = x >= zona.x && x < zona.x + zona.width;
        let dentro_y = y >= zona.y && y < zona.y + zona.height;
        if dentro_x && dentro_y {
            self.wifi = !self.wifi;
        }
    }
}
```

El recorrido de los datos: tu aplicación → componente → piezas → renderizador → pantalla.

## Características

- **El código es tuyo.** `dokka add <componente>` copia el fuente a tu proyecto: cambia medidas, formas o comportamiento.
- **Sin dependencias pesadas.** Un componente solo conoce el núcleo (`dokka-scene`, `dokka-theme`, `dokka-model`, `dokka-icons`) y, si lo necesita, otro componente declarado en su `Cargo.toml`.
- **Teclado y foco incluidos.** Varios componentes traen funciones de ayuda (`table_step`, `sidebar_step`, `alert_key`, `sheet_key`…); el foco y los lectores los pone tu aplicación.
- **Motor líquido.** `dokka-liquid` da movimiento elástico y aspecto de cristal a cualquier pieza (`Liquid`, `Glide`, `Lens`, `Swell`…), reutilizable fuera de los componentes.
- **Tu tema.** Un tema claro con colores públicos que puedes modificar para un modo oscuro, sin tocar ningún componente.
- **Solo lo que necesitas.** Cada componente se añade por separado, del interruptor suelto a las ventanas completas.

## Componentes

| Familia | Qué incluye |
| --- | --- |
| Pantallas | Ventanas completas ya armadas: ajustes, instalador, actualización, galería de controles, barra de menús, cuadrícula de apps |
| Controles básicos | Botón, barra de progreso, interruptor, deslizador, control segmentado, puntos de página, píldora, controles de ventana, buscador, campo de texto, barra de herramientas, barra de almacenamiento, casilla, etiqueta |
| Widgets | Información a la vista sobre el escritorio (calendario, reloj, batería, tiempo, música, recordatorios) |
| Dock | La barra de apps y sus piezas, con etiqueta y vista previa |
| Barra superior | Batería, red, idioma, música, volumen, avisos de actualización, fondo y centro de control |
| Apps y búsqueda | Mosaico de app y buscador del sistema |
| Flotantes | Alerta, hoja, notificación, ayuda contextual, menús, tarjeta de vista previa y popover |
| Ventanas | Ventana, barra lateral, tabla, pasos, desplegable, casilla de color, casilla combinada, desenfoque progresivo y piezas de ventana |

## Instalación

Requiere Rust 1.88 o superior (edición 2024). Instala el comando una sola vez:

```bash
cargo install --git https://github.com/iFor-Luxx/Dokka-Component dokka
```

En la carpeta de tu proyecto, añade componentes:

```bash
dokka add switch
dokka add dock
```

Los componentes no están en crates.io: el comando copia su código a `src/components/` y añade las bases al `Cargo.toml`.

## Usar como dependencia

La otra forma: la app añade una línea, no copia nada y recibe las mejoras al subir de versión.

**1. Añade la línea.** La etiqueta fija la versión: nada cambia hasta que la subas.

```toml
[dependencies]
dokka-ui = { git = "https://github.com/iFor-Luxx/Dokka-Component.git", tag = "v0.1.0" }
```

**2. Importa lo que uses.** Cada componente es un módulo (`dokka_ui::switch`, `dokka_ui::button`…). La base está en `scene`, `theme`, `icons`, `model` y `liquid`; el pintor y las ventanas de Windows, en `win`. Las pantallas `dock` y `menubar` se activan con `features = ["screens"]`.

**3. Píntalo en Windows.** Un componente describe qué dibujar: una `Scene` (se pinta tal cual), un `Overlay` (va en `scene.overlay`) o piezas sueltas que se suman a la escena (los paneles planos, en `flat_panels`). La ventana y el pintor se usan así:

```rust
let mut window = InstallerWindow::create()?;
window.set_title("Mi app")?;
window.place(WIDTH, HEIGHT, 0.0)?;
window.show()?;
let mut renderer = InstallerRenderer::attach(
    window.raw(),
    window.scale(),
    typography::FONT_FAMILY,
    dokka_ui::icons::LUCIDE_FONT_BYTES,
    &InstallerPhoto::solid(BACKGROUND, WIDTH, HEIGHT, RADIUS),
    &InstallerEntryData::none(),
)?;
renderer.draw(&scene(&theme, on))?;
window.run(0x8001, |window, event| { /* ratón, fotogramas y cierre */ false })?;
```

El programa completo, que abre una ventana con un interruptor, está en [`dokka-ui/examples/ventana.rs`](./dokka-ui/examples/ventana.rs):

```bash
cargo run -p dokka-ui --example ventana
```

**No repitas la base.** No crees en tu app crates propios llamados `dokka-scene`, `dokka-theme`, `dokka-icons`, `dokka-model`, `dokka-liquid`, `dokka-win-composition`, `dokka-win-surface` o `dokka-win-text`, ni copias de ellos: el pintor solo entiende los tipos de la librería. Lo que tu app necesite en la escena o en el pintor se añade aquí.

| | Dependencia (`dokka-ui`) | `dokka add` |
| --- | --- | --- |
| Dónde queda el código | En la librería | En `src/components/` de tu proyecto |
| Cambiar un componente | Se cambia en la librería y vale para todas las apps | Lo editas libremente |
| Mejoras y arreglos | Llegan al subir la etiqueta | No llegan: lo copiado no se actualiza |

Elige una de las dos en cada app: mezclarlas trae dos copias de la base, que no se entienden entre sí.

## Estructura

```text
core/                base compartida: scene, model, theme, icons, liquid
components/<nombre>/ un crate por componente, con su Cargo.toml
dokka-ui/            la entrada única para usarla como dependencia
render/              pintores de referencia (web sobre canvas, Windows nativo)
cli/                 comando `dokka` (init, add, list)
```

## Licencia

[MIT](./LICENSE). Copyright (c) 2026 Luxury.dev. Úsala, modifícala y redistribúyela, también en proyectos comerciales, conservando el aviso de licencia. Algunos archivos conservan avisos de terceros (ver LICENSE §3): esos avisos también deben conservarse.
