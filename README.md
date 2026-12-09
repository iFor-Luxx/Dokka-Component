<h1 align="center">Dokka Components UI</h1>

<p align="center">
  Librería de componentes de interfaz escritos en Rust para Windows nativo. Copia el código, hazlo tuyo.
</p>

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-blue?style=flat-square" alt="Licencia MIT" /></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-2024_edition-orange?style=flat-square" alt="Rust edición 2024" /></a>
  <a href="#catálogo"><img src="https://img.shields.io/badge/Componentes-53-violet?style=flat-square" alt="53 componentes" /></a>
  <a href="https://github.com/iFor-Luxx/Dokka-Component"><img src="https://img.shields.io/badge/Código-abierto-emerald?style=flat-square" alt="Código abierto" /></a>
</p>

<h3 align="center"><a href="https://dokka-component.pages.dev">Sitio</a> &nbsp;·&nbsp; <a href="https://dokka-component.pages.dev/#catalogo">Catálogo</a> &nbsp;·&nbsp; <a href="https://dokka-component.pages.dev/#instalacion">Instalación</a> &nbsp;·&nbsp; <a href="https://dokka-component.pages.dev/llms.txt">llms.txt</a></h3>

<p align="center">
  <img src="./Frame%203.webp" alt="Dokka Components UI: documentación con barra lateral, 53 componentes y demos interactivas" width="960" />
</p>

<h2 align="center">Interfaces de escritorio con acabado macOS</h2>

<p align="center">
  Superficies de cristal, controles en forma de cápsula, esquinas suaves y un tema coherente. Desde piezas básicas (interruptores, deslizadores, selectores) hasta paneles completos de batería, red, sonido y música, centro de control, calendario, buscador, cuadrícula de aplicaciones y menús contextuales. Con Liquid Glass y movimiento elástico.
</p>

- **El código es tuyo.** `dokka add <componente>` copia el fuente a tu proyecto: cámbialo y adáptalo.
- **Sin marco de trabajo.** Cada componente devuelve qué dibujar (paneles, textos e iconos); el renderizador de tu aplicación lo pinta. No impone ventanas ni runtimes.
- **Demos reales.** Cada componente tiene demo interactiva (Rust compilado a WASM) con su comando de instalación y su código a la vista.
- **Pensado para agentes.** `llms.txt` y `llms-full.txt` con instalación, funcionamiento y firmas públicas de todos los componentes.

## Catálogo

53 componentes y pantallas: interruptores, deslizadores, selectores de color, ventanas, tablas, barras laterales, alertas, notificaciones, centro de control, dock, spotlight, menubar y más. Explóralos en el [catálogo](https://dokka-component.pages.dev/#catalogo), cada uno con demo, guía de uso («dónde usarlo», «dónde evitarlo», «cómo usarlo») y código fuente.

## Instalar un componente

Una sola vez, instala el comando:

```bash
cargo install --git https://github.com/iFor-Luxx/Dokka-Component dokka
```

En la carpeta de tu proyecto (edición 2024), añade el que necesites:

```bash
dokka add switch
```

Eso copia el código a `src/components/switch/`, declara el módulo y añade las bases (`dokka-scene`, `dokka-theme`, …). Los componentes no están en crates.io: viven en tu proyecto.

## Para agentes de IA

| Recurso | Contenido |
| --- | --- |
| [`/llms.txt`](https://dokka-component.pages.dev/llms.txt) | Índice de la documentación para agentes |
| [`/llms-full.txt`](https://dokka-component.pages.dev/llms-full.txt) | Documentación completa: instalación, tipos base y firmas públicas de todos los componentes |

## Ejecutar en local

El sitio (Astro + React + Tailwind) vive en la raíz del repo. Requiere [Bun](https://bun.sh):

```bash
bun install
bun run dev
```

Abre http://localhost:4321.

Las demos son el componente Rust real compilado a WASM (requiere `wasm-bindgen-cli 0.2.130` y el destino `wasm32-unknown-unknown`):

```bash
cargo build -p dokka-demo-switch --target wasm32-unknown-unknown --release
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir public/demos/switch target/wasm32-unknown-unknown/release/dokka_demo_switch.wasm
```

## Estructura

```text
core/                base compartida (scene, model, theme, icons, liquid)
components/<nombre>/ un crate por componente
demos/<nombre>/      una demo WASM por componente
render/              pintores (web sobre canvas, Windows nativo)
cli/                 comando `dokka` (init, add, list)
src/                 sitio Astro (una sola página + /catalogo/[nombre])
public/demos/        demos compiladas
```

## Licencia

[MIT](./LICENSE). Copyright (c) 2026 Luxury.dev. Úsala, modifícala y redistribúyela, también en proyectos comerciales, conservando el aviso de licencia. Algunos archivos conservan avisos de terceros (ver LICENSE §3): esos avisos también deben conservarse.
