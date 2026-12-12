---
name: dokka-ui
description: Interfaz de apps de Windows en Rust con Dokka Components UI. Úsala siempre que haya que crear o cambiar una pantalla, ventana, panel o control en una app que use los componentes de Dokka Components UI (src/components/ui/), o cuando se pida una interfaz de escritorio en Rust.
---

# Dokka Components UI

La interfaz ya está hecha. Tú solo la colocas y la conectas con la lógica.

## Reglas

- No edites, crees ni borres componentes. Lo que hay en src/components/ui/ se usa tal cual: no cambies sus colores, formas, medidas ni movimiento, y no lo redibujes. Esa carpeta es de la librería.
- No inventes una interfaz propia para algo que la librería ya tiene. Si hay un componente para eso, se usa.
- Si falta un componente, o a uno le falta algo, no lo escribas en tu app ni copies una demo: avisa para que se añada a la librería y luego instálalo.
- Cada componente se instala con dokka add <nombre>, nunca copiando archivos a mano. Para actualizarlo, dokka add <nombre> --overwrite.
- La interfaz no conoce el núcleo de tu app: dentro de src/components/ui/ no se importa nada del proyecto. Recibe datos por sus props y devuelve acciones.
- La lógica no importa nada de src/components/ui/. Solo la capa de interfaz los usa y la conecta con la lógica.
- Todos los proyectos usan los mismos componentes: por eso no se personalizan para un proyecto.
- Cada archivo tiene como máximo 300 líneas. Si crece, se divide por responsabilidad.
- Un archivo hace una sola cosa y su nombre la dice: cart_total.rs, no utils.rs ni helpers.rs.
- Nada de archivos cajón: sin utils, common, misc ni helpers.
- Las capas no se mezclan: la lógica no importa nada de components::ui y la interfaz no importa nada de la lógica.
- Los datos cruzan de una capa a otra como tipos simples (struct, enum), nunca como referencias a objetos de la otra capa.
- Sin unwrap(), expect() ni panic! en código de aplicación: los errores se devuelven con Result.
- Variantes y modos como enum con Default, no como cadenas sueltas.
- Se prueba la lógica sin interfaz y la interfaz sin lógica.
- No inventes funciones, props ni componentes: usa solo los que aparecen en la documentación.

## Pasos

Con el MCP `dokka` conectado:

1. Si la app no existe, `crear_proyecto` con una carpeta nueva.
2. `listar_componentes` y elige.
3. `ver_componente` de cada uno antes de escribir código.
4. Instala cada uno con `dokka add <nombre>` en la carpeta del proyecto (la primera vez, `dokka init`).
5. `cargo build` y corrige hasta que compile.

Sin el MCP, lee https://dokkaui.pages.dev/llms.txt: trae la instalación, un programa completo y un ejemplo de cada componente.

## Archivos

La lógica en `src/app_core.rs`, sin importar `components::ui`. La interfaz en `src/ui.rs`, sin nada de la lógica. `src/main.rs` las conecta.
