---
name: dokka-ui
description: Interfaz de apps de Windows en Rust con Dokka Components UI. Úsala siempre que haya que crear o cambiar una pantalla, ventana, panel o control en una app que use dokka-ui, o cuando se pida una interfaz de escritorio en Rust.
---

# Dokka Components UI

La interfaz ya está hecha. Tú solo la colocas y la conectas con la lógica.

## Reglas

- Usa los componentes tal cual: no los copies, no los redibujes ni cambies sus colores, formas o medidas.
- No inventes una interfaz propia para algo que la librería ya tiene.
- La interfaz no conoce el núcleo de tu app: no lo importa ni lo llama. Recibe datos y devuelve acciones.
- La lógica no importa nada de la librería.
- Si a la interfaz le falta algo, no lo escribas en tu app ni copies las demos: avisa para que se añada en la librería.
- No inventes funciones, props ni componentes: usa solo los que aparecen en la documentación.

## Pasos

Con el MCP `dokka` conectado:

1. Si la app no existe, `crear_proyecto` con una carpeta nueva.
2. `listar_componentes` y elige.
3. `ver_componente` de cada uno antes de escribir código.
4. `cargo build` y corrige hasta que compile.

Sin el MCP, lee https://dokkaui.pages.dev/llms.txt: trae la instalación, un programa completo y un ejemplo de cada componente.

## Archivos

La lógica en `src/app_core.rs`, sin importar `dokka_ui`. La interfaz en `src/ui.rs`, sin nada de la lógica. `src/main.rs` las conecta.
