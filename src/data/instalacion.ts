// La librería se usa como dependencia. Lo muestran el sitio y los llms*.txt.

export const repositorio = "https://github.com/iFor-Luxx/Dokka-Component"

export const version = "v0.1.0"

export const lineaDependencia = `[dependencies]
dokka-ui = { git = "${repositorio}.git", tag = "${version}" }`

// Las dos pantallas completas van tras una feature.
const pantallas = ["dock", "menubar"]
export const lineaPara = (slug: string) => (pantallas.includes(slug) ? lineaDependencia.replace(" }", ', features = ["screens"] }') : lineaDependencia)
export const importar = (slug: string) => `use dokka_ui::${slug};`

export const dependencia = {
  intro: "Dokka Components UI se usa como una dependencia: tu app añade una línea, usa los componentes ya diseñados, pone su propia lógica y recibe las mejoras cuando subes de versión.",
  linea: "Añádela a tu Cargo.toml. La etiqueta fija la versión: nada cambia hasta que la subas. Requiere Rust 1.88 o superior (edición 2024).",
  importar: 'Cada componente es un módulo con su nombre, como dokka_ui::switch o dokka_ui::button. La base está en scene, theme, icons, model y liquid, y el pintor y las ventanas de Windows, en win. Las dos pantallas completas, dock y menubar, se activan con features = ["screens"].',
  pintar: "Un componente describe qué dibujar: una Scene, que se pinta tal cual; un Overlay, que va en scene.overlay; o piezas sueltas (paneles, textos e iconos) que se suman a la escena. Los paneles planos, sin cristal, van en flat_panels. Este ejemplo abre una ventana con un interruptor que responde al clic. Para que la app no abra una consola, añade #![windows_subsystem = \"windows\"] al principio.",
  alcance: "El pintor de Windows dibuja paneles, textos, iconos, capas, cristal y formas fundidas. Los efectos que las demos calculan en el navegador, como ondas o desenfoques dentro de una tarjeta, no forman parte de él.",
  nombres: "No crees en tu app crates propios con los nombres de la base, ni copias de ellos: dokka-scene, dokka-theme, dokka-icons, dokka-model, dokka-liquid, dokka-win-composition, dokka-win-surface y dokka-win-text. Dos tipos con el mismo nombre no son el mismo tipo, y el pintor solo entiende los de la librería. Un componente no se copia ni se modifica: se usa tal cual y se le pasan datos por sus props.",
}

// Lo que instala un asistente de IA: el servidor MCP y la Skill.
export const instalarMcp = `cargo install --git ${repositorio}.git dokka-mcp`
export const conectarClaude = "claude mcp add dokka -- dokka-mcp"
export const conectarOpenCode = "opencode mcp add dokka -- dokka-mcp"
export const conectarOtros = `{
  "mcpServers": {
    "dokka": { "command": "dokka-mcp" }
  }
}`
export const instalarSkill =
  "curl.exe --create-dirs -o .claude/skills/dokka-ui/SKILL.md https://dokkaui.pages.dev/skill/dokka-ui/SKILL.md"
