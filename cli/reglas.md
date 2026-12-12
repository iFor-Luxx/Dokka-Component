# Reglas de la interfaz (Dokka Components UI)

Este proyecto usa **Dokka Components UI**. Sus componentes están en `src/components/ui/`. Esa carpeta es de la librería, no del proyecto.

## Reglas

- No edites, crees ni borres componentes. Lo que hay en src/components/ui/ se usa tal cual: no cambies sus colores, formas, medidas ni movimiento, y no lo redibujes. Esa carpeta es de la librería.
- No inventes una interfaz propia para algo que la librería ya tiene. Si hay un componente para eso, se usa.
- Si falta un componente, o a uno le falta algo, no lo escribas en tu app ni copies una demo: avisa para que se añada a la librería y luego instálalo.
- Cada componente se instala con dokka add <nombre>, nunca copiando archivos a mano. Para actualizarlo, dokka add <nombre> --overwrite.
- La interfaz no conoce el núcleo de tu app: dentro de src/components/ui/ no se importa nada del proyecto. Recibe datos por sus props y devuelve acciones.
- La lógica no importa nada de src/components/ui/. Solo la capa de interfaz los usa y la conecta con la lógica.
- Todos los proyectos usan los mismos componentes: por eso no se personalizan para un proyecto.

## Reglas de código

- Cada archivo tiene como máximo 300 líneas. Si crece, se divide por responsabilidad.
- Un archivo hace una sola cosa y su nombre la dice: cart_total.rs, no utils.rs ni helpers.rs.
- Nada de archivos cajón: sin utils, common, misc ni helpers.
- Las capas no se mezclan: la lógica no importa nada de components::ui y la interfaz no importa nada de la lógica.
- Los datos cruzan de una capa a otra como tipos simples (struct, enum), nunca como referencias a objetos de la otra capa.
- Sin unwrap(), expect() ni panic! en código de aplicación: los errores se devuelven con Result.
- Variantes y modos como enum con Default, no como cadenas sueltas.
- Se prueba la lógica sin interfaz y la interfaz sin lógica.

## Cómo usarlos

- Instalar: `dokka add <nombre>` (la primera vez, `dokka init`). La lista: `dokka list`.
- Importar: `use crate::components::ui::<nombre>;`. La base está en los crates `dokka_scene`, `dokka_theme`, `dokka_icons`, `dokka_model`, `dokka_liquid` y `dokka_glass`; el pintor, en `dokka_win_composition`; las ventanas, en `dokka_win_surface`.
- Estructura: la lógica en `app_core.rs`, sin nada de `components::ui`; la interfaz en `ui.rs`, sin nada de la lógica; `main.rs` las conecta.
- Cómo se conecta cada componente, con un ejemplo que compila: https://dokkaui.pages.dev/llms.txt

- **Interfaz**. La librería: El diseño, los colores, las formas, las medidas y el movimiento. Tu app: Elige qué componentes usa y dónde van.
- **Pantalla**. La librería: El pintor y las ventanas de Windows. Tu app: Abre la ventana y le entrega lo que se ve.
- **Datos**. La librería: Muestra lo que recibe en las props. Tu app: Guarda el estado y pasa los datos.
- **Acciones**. La librería: Dice qué hay bajo el cursor. Tu app: Decide qué pasa al pulsar.
