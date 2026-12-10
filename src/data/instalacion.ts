// Instalación real: el comando `dokka` copia el código del componente al proyecto del usuario.

export const repositorio = "https://github.com/iFor-Luxx/Dokka-Component"

const terminal = (cmd: string) => [{ id: "terminal", label: "terminal", cmd }]

export const instalarComando = terminal(`cargo install --git ${repositorio} dokka`)

export const comandoAnadir = (slug: string) => terminal(`dokka add ${slug}`)

// Usar la librería como dependencia. Lo muestran el sitio y llms-full.txt.
export const version = "v0.1.0"

export const lineaDependencia = `[dependencies]
dokka-ui = { git = "${repositorio}.git", tag = "${version}" }`

export const dependencia = {
  intro: "Además de copiar el código con dokka add, la librería se puede usar entera como una dependencia: tu app añade una línea y recibe las mejoras cuando subes de versión.",
  linea: "Añádela a tu Cargo.toml. La etiqueta fija la versión: nada cambia hasta que la subas. Requiere Rust 1.88 o superior (edición 2024).",
  importar: 'Cada componente es un módulo con su nombre, como dokka_ui::switch o dokka_ui::button. La base está en scene, theme, icons, model y liquid, y el pintor y las ventanas de Windows, en win. Las dos pantallas completas, dock y menubar, se activan con features = ["screens"].',
  pintar: "Un componente describe qué dibujar: una Scene, que se pinta tal cual; un Overlay, que va en scene.overlay; o piezas sueltas (paneles, textos e iconos) que se suman a la escena. Los paneles planos, sin cristal, van en flat_panels. Este ejemplo abre una ventana con un interruptor que responde al clic. Para que la app no abra una consola, añade #![windows_subsystem = \"windows\"] al principio.",
  alcance: "El pintor de Windows dibuja paneles, textos, iconos, capas, cristal y formas fundidas. Los efectos que las demos calculan en el navegador, como ondas o desenfoques dentro de una tarjeta, no forman parte de él.",
  nombres: "No crees en tu app crates propios con los nombres de la base, ni copias de ellos: dokka-scene, dokka-theme, dokka-icons, dokka-model, dokka-liquid, dokka-win-composition, dokka-win-surface y dokka-win-text. Dos tipos con el mismo nombre no son el mismo tipo, y el pintor solo entiende los de la librería. Lo que tu app necesite en la escena o en el pintor se añade en la librería.",
  mezcla: "Elige una de las dos formas en cada app. Mezclarlas trae dos copias de la base, con tipos que no se entienden entre sí.",
}

export const comparacion = [
  { que: "Dónde queda el código", dependencia: "En la librería. Tu app solo la usa.", copia: "En src/components/ de tu proyecto." },
  { que: "Cambiar un componente", dependencia: "Se cambia en la librería y vale para todas las apps.", copia: "Lo editas libremente: es tuyo." },
  { que: "Mejoras y arreglos", dependencia: "Llegan al subir la etiqueta.", copia: "No llegan: lo copiado no se actualiza." },
  { que: "Cuándo conviene", dependencia: "Una o varias apps con la misma base.", copia: "Un componente que vas a adaptar a tu gusto." },
]
