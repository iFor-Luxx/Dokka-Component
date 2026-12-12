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

<h3 align="center"><code>dokka add switch</code></h3>

<p align="center">
  <img src="./Frame%203.webp" alt="Dokka Components UI en acción" width="960" />
</p>

## Cómo funciona

La librería pone la interfaz y tu aplicación pone la lógica. Cada componente se instala por separado con `dokka add`, en `src/components/ui/` de tu proyecto, y se usa tal cual: no se edita, no se crea otro en su lugar y no se borra. No conocen el núcleo de tu app: reciben datos, los muestran y dicen qué se pulsó. Así todos tus proyectos usan los mismos componentes.

El ejemplo [`dokka-ui/examples/separado`](./dokka-ui/examples/separado) lo muestra en tres archivos: la lógica, la interfaz y el que las conecta.

## Para IA

El servidor MCP (`mcp/`) le da a un asistente las reglas, un proyecto que ya compila y el ejemplo de cada componente:

```bash
cargo install --git https://github.com/iFor-Luxx/Dokka-Component.git dokka-mcp
claude mcp add dokka -- dokka-mcp
```

La Skill está en https://dokkaui.pages.dev/skill/dokka-ui/SKILL.md.

## Características

- **Un comando por componente.** `dokka add <nombre>` lo copia a `src/components/ui/<nombre>/`, con los componentes de los que depende.
- **Sin dependencias pesadas.** Un componente solo conoce el núcleo (`dokka-scene`, `dokka-theme`, `dokka-model`, `dokka-icons`, `dokka-liquid`, `dokka-glass`) y, si lo necesita, otro componente declarado en su `Cargo.toml`.
- **Teclado y foco incluidos.** Varios componentes traen funciones de ayuda (`table_step`, `sidebar_step`, `alert_key`, `sheet_key`…); el foco y los lectores los pone tu aplicación.
- **Motor líquido.** `dokka-liquid` da movimiento elástico y aspecto de cristal a cualquier pieza (`Liquid`, `Glide`, `Lens`, `Swell`…), reutilizable fuera de los componentes.
- **Un solo cristal.** `dokka-glass` describe el Liquid Glass de todos los componentes. En Windows, además, curva lo que hay detrás de la ventana; por eso una ventana con cristal no sale en capturas ni al compartir pantalla (`DOKKA_LENS=0` lo apaga).
- **Solo lo que necesitas.** Instalas solo lo que usas, del interruptor suelto a las ventanas completas.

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

Requiere Rust 1.88 o superior (edición 2024). Cada componente se instala por separado y se usa tal cual.

**1. Instala el comando.**

```bash
cargo install --git https://github.com/iFor-Luxx/Dokka-Component.git dokka
```

**2. Prepara tu proyecto.** En la carpeta del proyecto, crea `src/components/ui/`, añade la base al `Cargo.toml` (escena, tema, iconos, modelos, motor líquido, cristal y el pintor de Windows) y deja un `AGENTS.md` con las reglas de uso.

```bash
dokka init
```

**3. Añade los componentes.** Si uno depende de otros, se instalan solos. Para recibir una versión nueva se vuelve a instalar con `--overwrite`, que reemplaza la carpeta entera: por eso no se edita.

```bash
dokka add switch
```

Cada componente queda como un módulo de tu proyecto (`crate::components::ui::switch`). La base se importa de sus crates (`dokka_scene`, `dokka_theme`, `dokka_icons`, `dokka_model`, `dokka_liquid`, `dokka_glass`) y el pintor, de `dokka_win_composition`, `dokka_win_surface` y `dokka_win_text`.

## Reglas

- No edites, crees ni borres componentes: lo que hay en `src/components/ui/` se usa tal cual.
- Si falta un componente, o a uno le falta algo, avisa para que se añada a la librería; no lo escribas en tu app.
- La interfaz no conoce la lógica ni el núcleo de tu proyecto: recibe datos y devuelve acciones. La lógica no importa nada de `src/components/ui/`.

**4. Píntalo en Windows.** Un componente describe qué dibujar: una `Scene` (se pinta tal cual), un `Overlay` (va en `scene.overlay`) o piezas sueltas que se suman a la escena (los paneles planos, en `flat_panels`). La ventana y el pintor se usan así:

```rust
let mut window = InstallerWindow::create()?;
window.set_title("Mi app")?;
window.place(WIDTH, HEIGHT, 0.0)?;
window.show()?;
let mut renderer = InstallerRenderer::attach(
    window.raw(),
    window.scale(),
    typography::FONT_FAMILY,
    dokka_icons::LUCIDE_FONT_BYTES,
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

**No repitas la base.** No crees en tu app crates propios llamados `dokka-scene`, `dokka-theme`, `dokka-icons`, `dokka-model`, `dokka-liquid`, `dokka-glass`, `dokka-win-composition`, `dokka-win-surface` o `dokka-win-text`, ni copias de ellos: el pintor solo entiende los tipos de la librería. Lo que tu app necesite en la escena o en el pintor se añade aquí.

## Estructura

```text
core/                base compartida: scene, model, theme, icons, liquid, glass
components/<nombre>/ un crate por componente, con su Cargo.toml
cli/                 el comando dokka: init, add y list
mcp/                 el servidor MCP para asistentes de IA
dokka-ui/            los ejemplos que se compilan y salen en la documentación
render/              pintores de referencia (web sobre canvas, Windows nativo)
```

## Licencia

[MIT](./LICENSE). Copyright (c) 2026 Luxury.dev. Úsala, modifícala y redistribúyela, también en proyectos comerciales, conservando el aviso de licencia. Algunos archivos conservan avisos de terceros (ver LICENSE §3): esos avisos también deben conservarse.
