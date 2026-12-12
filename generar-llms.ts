// Genera public/llms.txt y public/llms-full.txt desde los datos del sitio y el código real.
// Se ejecuta en cada `bun run build`; esos dos archivos no se editan a mano.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs"
import { join } from "node:path"

const root = import.meta.dir
// El servidor entrega .txt sin charset: la marca UTF-8 evita que los acentos salgan rotos.
const BOM = String.fromCharCode(0xfeff)
const { componentes } = await import(`${root}/src/data/componentes.ts`)
const d = await import(`${root}/src/data/sitio.ts`)
const { uso } = await import(`${root}/src/data/uso.ts`)
const i = await import(`${root}/src/data/instalacion.ts`)
const a = await import(`${root}/src/data/arquitectura.ts`)
const { conexion, dependeDe, soloDemo } = await import(`${root}/src/data/conexion.ts`)
const repo = "https://github.com/iFor-Luxx/Dokka-Component"
const read = (f: string) => readFileSync(join(root, f), "utf8").replace(/\r/g, "")

// Párrafos de la portada, tal como los muestra el sitio.
const resumen = [...read("src/sections/Resumen.astro").matchAll(/<p class="leading-7[^"]*">\s*([\s\S]*?)\s*<\/p>/g)].map((m) => m[1].replace(/<[^>]+>/g, ""))
if (resumen.length !== 2) throw new Error("párrafos de la portada: " + resumen.length)

const guion = (slug: string) => `dokka-${slug.replaceAll("_", "-")}`
const NUCLEO = ["dokka-scene", "dokka-theme", "dokka-model", "dokka-icons", "dokka-liquid"]
const carpeta = (crate: string) =>
  NUCLEO.includes(crate) ? `core/${crate}` : crate.startsWith("dokka-win-") ? `render/${crate}` : `components/${crate.replace("dokka-", "").replaceAll("-", "_")}`

const archivos = (dir: string): string[] =>
  readdirSync(join(root, dir), { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? archivos(`${dir}/${e.name}`) : e.name.endsWith(".rs") ? [`${dir}/${e.name}`] : [],
  )

// Fin del bloque que abre en `desde` (posición de la llave).
const cierre = (s: string, desde: number) => {
  let n = 0
  for (let i = desde; i < s.length; i++) {
    if (s[i] === "{") n++
    else if (s[i] === "}" && --n === 0) return i
  }
  throw new Error("llave sin cerrar")
}

const firma = (s: string) => s.replace(/\s+/g, " ").replace(/\( /g, "(").replace(/,? \)/g, ")").trim()

// Frases de los comentarios que hablan de otro producto y no pintan nada aquí.
const AJENO = /Dokka(?! Components)|Preferencias|\b[Ll]a app de Windows/
const comentario = (lineas: string[], marca = "///", sangria = "") => {
  if (!lineas.length) return []
  const texto = lineas.map((l) => l.trim().replace(/^\/\/[\/!] ?/, ""))
  if (!AJENO.test(texto.join(" "))) return texto.map((t) => `${sangria}${marca} ${t}`.trimEnd())
  const frases = texto.join(" ").split(/(?<=\.)\s+/).filter((f) => !AJENO.test(f))
  const salida: string[] = []
  let actual = ""
  for (const palabra of frases.join(" ").split(" ").filter(Boolean)) {
    if (actual && actual.length + palabra.length > 88) {
      salida.push(`${sangria}${marca} ${actual}`)
      actual = ""
    }
    actual = actual ? `${actual} ${palabra}` : palabra
  }
  if (actual) salida.push(`${sangria}${marca} ${actual}`)
  return salida
}
// Comentario `///` pegado encima de la posición `i`.
const encima = (s: string, i: number) => {
  const antes = s.slice(0, i).split("\n")
  antes.pop()
  const doc: string[] = []
  while (antes.length && /^\s*\/\/\//.test(antes[antes.length - 1])) doc.unshift(antes.pop()!)
  return doc
}

// Código sin pruebas, atributos ni comentarios normales; conserva los `///`.
const limpio = (f: string) =>
  read(f)
    .split("#[cfg(test)]")[0]
    .split("\n")
    .filter((l) => !/^\s*(\/\/(?!\/)|#\[)/.test(l))
    .map((l) => (/^\s*\/\/\//.test(l) ? l : l.replace(/\s\/\/.*$/, "")))
    .join("\n")

type Pieza = { nombre: string; clase: "tipo" | "metodos" | "funcion"; texto: string }

// Lo que exporta un crate, sacado de su código.
const piezasDe = (crate: string): Pieza[] => {
  const dir = `${carpeta(crate)}/src`
  const lib = limpio(`${dir}/lib.rs`)
  const exportados = new Set<string>()
  for (const m of lib.matchAll(/pub use [a-z_0-9:]+::(\{[^}]*\}|[A-Za-z0-9_]+);/g))
    for (const n of m[1].replace(/[{}]/g, "").split(",")) if (n.trim()) exportados.add(n.trim())
  for (const m of lib.matchAll(/^pub (?:const )?(?:fn|struct|enum|const|type) ([A-Za-z0-9_]+)/gm)) exportados.add(m[1])

  const piezas: Pieza[] = []
  const añadir = (nombre: string, clase: Pieza["clase"], doc: string[], codigo: string) =>
    piezas.push({ nombre, clase, texto: [...comentario(doc), codigo].join("\n") })
  for (const f of archivos(dir)) {
    const s = limpio(f)
    for (const m of s.matchAll(/^pub (struct|enum) ([A-Za-z0-9_]+)(<[^>]*>)?[^{(;]*([{(;])/gm)) {
      const [, clase, nombre, genericos = "", abre] = m
      if (!exportados.has(nombre)) continue
      const cabecera = `pub ${clase} ${nombre}${genericos}`
      if (abre !== "{") {
        añadir(nombre, "tipo", encima(s, m.index!), `${cabecera};`)
        continue
      }
      const llave = m.index! + m[0].length - 1
      const lineas = s.slice(llave + 1, cierre(s, llave)).split("\n").filter((l) => l.trim())
      const cuerpo: string[] = []
      let doc: string[] = []
      let privados = false
      for (const l of lineas) {
        if (/^\s*\/\/\//.test(l)) doc.push(l)
        else {
          if (clase === "enum" || /^\s*pub /.test(l)) cuerpo.push(...comentario(doc, "///", "    "), l)
          else privados = true
          doc = []
        }
      }
      if (privados) cuerpo.push("    // …campos privados")
      añadir(nombre, "tipo", encima(s, m.index!), `${cabecera} {\n${cuerpo.join("\n")}\n}`)
    }
    for (const m of s.matchAll(/^pub (?:const )?fn ([A-Za-z0-9_]+)[\s\S]*?(?=\s*\{\n|\s*\{\})/gm))
      if (exportados.has(m[1])) añadir(m[1], "funcion", encima(s, m.index!), firma(m[0]))
    for (const m of s.matchAll(/^pub const ([A-Z0-9_]+): [^=]+/gm))
      if (exportados.has(m[1])) añadir(m[1], "funcion", encima(s, m.index!), firma(m[0]) + ";")
    for (const m of s.matchAll(/^impl(?:<[^>]*>)? ([A-Za-z0-9_]+)(?:<[^>]*>)? \{/gm)) {
      if (!exportados.has(m[1])) continue
      const llave = m.index! + m[0].length - 1
      const bloque = s.slice(llave + 1, cierre(s, llave))
      const propios = [...bloque.matchAll(/^    pub (?:const )?fn [\s\S]*?(?=\s*\{\n|\s*\{\})/gm)].map((x) =>
        [...comentario(encima(bloque, x.index!), "///", "    "), "    " + firma(x[0])].join("\n"),
      )
      if (propios.length) piezas.push({ nombre: m[1], clase: "metodos", texto: `${m[0]}\n${propios.join("\n")}\n}` })
    }
  }
  return piezas
}

const unir = (piezas: Pieza[]) => {
  const de = (clase: Pieza["clase"]) => piezas.filter((p) => p.clase === clase).map((p) => p.texto)
  return [...de("tipo"), ...de("metodos"), ...de("funcion")].join("\n\n")
}

const lineas = (a: string[]) => a.join("\n")
const lista = (a: any[]) => lineas(a.map((i) => `- **${i.nombre}**: ${i.descripcion}`))
const bloque = (lenguaje: string, codigo: string) => "```" + lenguaje + "\n" + codigo + "\n```"
const porSlug = (slug: string) => {
  const c = componentes.find((x: any) => x.slug === slug)
  if (!c) throw new Error("sin componente " + slug)
  return c
}
const nombres = (a: any[]) => a.map((x) => x.nombre).join(", ")
const variantes = (c: any): string[] => [
  ...(c.estilos ? [`Estilos: ${nombres(c.estilos)}`] : []),
  ...(c.ajustes ?? []).map((a: any) => `${a.nombre}: ${nombres(a.opciones)}`),
]
const enFamilias: string[] = d.familias.flatMap((f: any) => f.slugs)
if (enFamilias.length !== componentes.length) throw new Error("familias y componentes no coinciden")

const intro = `# Dokka Components UI

> Librería de componentes de interfaz escritos en Rust, con un aspecto inspirado en macOS: ${componentes.length} componentes, desde interruptores, deslizadores y selectores de color hasta ventanas, tablas, barras laterales, alertas, notificaciones, centro de control y buscador. Incluye Liquid Glass y movimiento. Licencia MIT.

Cada componente describe qué dibujar (paneles, textos e iconos) y, si se puede pulsar, su zona. No guarda el estado ni dibuja por sí mismo. No es una librería web: no usa HTML, CSS, Leptos ni otro framework web.

**Reglas esenciales.** Cada componente se instala con \`dokka add <nombre>\` en \`src/components/ui/\` y se usa tal cual: no se edita, no se crea otro y no se borra. La interfaz no conoce la lógica ni el núcleo de tu proyecto: recibe datos y devuelve acciones. Todos los proyectos usan los mismos componentes.`

const reglas = `## Notas para generar código

- Requiere Rust 1.88 o superior (edición 2024). Es una librería para apps de Windows.
- Cada componente se instala por separado con \`dokka add <nombre>\`, que lo copia a \`src/components/ui/<nombre>/\`. Un componente no se edita, no se crea otro ni se borra: se usa tal cual y se le pasan datos por sus props. Las reglas completas están en «Reglas».
- Un componente se importa como \`crate::components::ui::switch\`. La base está en los crates \`dokka_scene\`, \`dokka_theme\`, \`dokka_icons\`, \`dokka_model\`, \`dokka_liquid\` y \`dokka_glass\`; el pintor, en \`dokka_win_composition\`; las ventanas, en \`dokka_win_surface\`. \`dokka init\` y \`dokka add\` los añaden al Cargo.toml.
- No hace falta añadir ninguna otra dependencia a mano, y no crees crates propios con los nombres de la base.
- El estado vive en la aplicación: pásalo en las props y vuelve a dibujar cuando cambie.
- Solo existe el tema claro, \`dokka_theme::light()\`; úsalo tal cual.
- La ventana de la librería avisa del cursor y de los clics, no del teclado ni de la rueda del ratón. Para eso hay funciones de apoyo, como \`table_step\` o \`alert_key\`, y los eventos los pone la aplicación. No hay soporte de lectores de pantalla.
- El movimiento lo avanza la aplicación: guarda el valor (\`Liquid\`, \`Glide\`, \`AlertMotion\`…), llama a \`tick\` en cada \`InstallerEvent::Frame\` y vuelve a dibujar mientras devuelva \`true\`.
- Los estilos que se nombran en cada componente son los de su demo; en el código suelen ser un \`enum\` o una función aparte.
- El pintor de Windows dibuja paneles, textos, iconos, capas, cristal y formas fundidas. Los efectos que las demos calculan en el navegador, como ondas o desenfoques dentro de una tarjeta, no forman parte de él.
- Usa solo las funciones y tipos que aparecen en la referencia.`

const comoSeUsa = `## Qué viene al instalar

${d.alInstalar.map((b: any) => `${b.titulo}:

${b.puntos.map((p: string) => `- ${p}`).join("\n")}`).join("\n\n")}

## Cómo se usa

La librería pone la interfaz y tu aplicación pone la lógica. Se importa y se usa: no se diseña nada.

${d.reparto.map((f: any) => `- **${f.que}**. La librería: ${f.libreria} Tu app: ${f.app}`).join("\n")}

Reglas (valen para toda persona y toda IA):

${d.reglasDeUso.map((r: string) => `- ${r}`).join("\n")}

Estructura recomendada: la lógica en \`app_core.rs\`, sin nada de \`components::ui\`; la interfaz en \`ui.rs\`, sin nada de la lógica; y \`main.rs\` las conecta. Este ejemplo compila:

${["app_core", "ui", "main"].map((n) => `\`src/${n}.rs\`:\n\n${bloque("rust", i.aProyecto(read(`dokka-ui/examples/separado/${n}.rs`).trim()))}`).join("\n\n")}`

const baseYPintado = `## Base y pintado

${a.pintado.resumen}

${bloque("text", a.pintado.diagrama)}

${a.pintado.pasos.map((x: string, n: number) => `${n + 1}. ${x}`).join("\n")}

${a.pintado.reglas.map((x: string) => `- ${x}`).join("\n")}

## Arquitectura

${a.arquitectura.resumen}

${bloque("text", a.arquitectura.diagrama)}

${a.arquitectura.capas.map((c: any) => `- **${c.nombre}**. Conoce: ${c.conoce} No sabe nada de: ${c.ignora}`).join("\n")}

${a.arquitectura.sentido.map((x: string) => `- ${x}`).join("\n")}

## Reglas de código

Para el código del proyecto, no para los componentes.

${a.reglasDeCodigo.map((x: string) => `- ${x}`).join("\n")}

${bloque("text", a.reglasDeCodigoEjemplo)}

## Cristal

${a.cristal.resumen}

${a.cristal.instalacion}

${bloque("powershell", a.cristal.comando)}

${a.cristal.lente}

${bloque("rust", a.cristal.ejemplo)}

${lista(a.cristal.parametros)}

Ajustes ya medidos (dokka_glass::presets):

${lista(a.cristal.presets)}

${a.cristal.reutilizar}
`

const usoGeneral = `## Cómo usar un componente correctamente

${d.usoCorrecto.map((p: any) => `**${p.titulo}**. ${p.texto}\n\n${p.puntos.map((x: string) => `- ${x}`).join("\n")}`).join("\n\n")}

**Comprueba que quedó bien**

${d.comprobacion.map((x: string) => `- ${x}`).join("\n")}`

// Lo propio de cada componente; sin él no está terminado.
function funciona(slug: string) {
  const datos = conexion[slug]
  if (!datos) throw new Error(`Falta la conexión de ${slug} en src/data/conexion.ts`)
  if (!soloDemo[slug]) throw new Error(`Falta lo de la demo de ${slug} en src/data/conexion.ts`)
  const depende = dependeDe(read(`components/${slug}/Cargo.toml`).replace(/\r/g, ""))
  const lista = (puntos: string[]) => puntos.map((x) => `- ${x}`).join("\n")
  return `Para dejarlo funcionando. Depende de: ${depende.join(", ")} (se instalan solos con dokka add).\n\nTu app conecta:\n\n${lista(datos.conecta)}\n\nEl pintor necesita:\n\n${lista(datos.pintor)}${soloDemo[slug] ? `\n\nSolo está en su demo web (demos/${slug}/src):\n\n${lista(soloDemo[slug])}` : ""}`
}

const instalacion = `## Instalación

${i.dependencia.intro}

1. ${i.dependencia.cli}

${bloque("bash", i.instalarCli)}

2. ${i.dependencia.iniciar}

${bloque("bash", i.iniciar)}

3. ${i.dependencia.agregar}

${bloque("bash", i.agregar("switch"))}

${i.dependencia.importar}

## Programa completo

${i.dependencia.pintar}

Va entero en \`src/main.rs\`, sin nada más:

${bloque("rust", i.aProyecto(read("dokka-ui/examples/ventana.rs").trim()))}`

const moduloDe = (slug: string) =>
  comentario(read(`components/${slug}/src/lib.rs`).split("\n").filter((l) => l.startsWith("//!")), "//!")
    .map((l) => l.replace(/^\/\/! ?/, ""))
    .join("\n")
    .trim()

const apis = new Map<string, string>(enFamilias.map((s) => [s, unir(piezasDe(guion(s)))]))

// Tipos del núcleo que aparecen en alguna firma, y los que estos usan a su vez.
const delNucleo = ["dokka-scene", "dokka-model", "dokka-theme"].flatMap((crate) =>
  piezasDe(crate)
    .filter((p) => p.clase !== "funcion")
    .map((p) => ({ ...p, crate })),
)
// Sin comentarios ni variantes sueltas de enum, que se llaman como algunos tipos.
const codigoSolo = (t: string) => t.split("\n").filter((l) => !/^\s*\/\//.test(l) && !/^\s+[A-Z][A-Za-z]*,$/.test(l)).join("\n")
const usados = new Set<string>(["Theme"])
let texto = [...apis.values()].map(codigoSolo).join("\n")
for (let crece = true; crece; ) {
  crece = false
  for (const p of delNucleo) {
    if (usados.has(p.nombre) && texto.includes(p.texto)) continue
    if (!usados.has(p.nombre) && !new RegExp(`\\b${p.nombre}\\b`).test(texto)) continue
    usados.add(p.nombre)
    texto += "\n" + p.texto
    crece = true
  }
}
const base = (crate: string) => {
  const piezas = delNucleo.filter((p) => p.crate === crate && usados.has(p.nombre))
  const extra = crate === "dokka-theme" ? "\n\npub fn light() -> Theme" : ""
  return `### ${crate}\n\n${bloque("rust", unir(piezas) + extra)}\n`
}

const puntos = (titulo: string, a: string[]) => `#### ${titulo}\n\n${a.map((x) => `- ${x}`).join("\n")}\n\n`
const guia = (slug: string) => {
  const u = uso[slug]
  if (!u) throw new Error("sin guía de uso: " + slug)
  return `${u.texto}\n\n${puntos("Dónde usarlo", u.donde)}${puntos("Dónde evitarlo", u.evita)}${puntos("Cómo usarlo", u.como)}#### Referencia\n\n`
}

// Ejemplo de cada componente, el mismo archivo que se compila y se prueba.
const ejemploDe = (slug: string) => i.aProyecto(read(`dokka-ui/examples/componentes/${slug}.rs`).replace("pub(crate) fn", "pub fn").trim())

const referencia = (slug: string) => {
  const c = porSlug(slug)
  const demo = existsSync(join(root, `demos/${slug}/src/lib.rs`))
  return `### ${c.nombre}

${c.descripcion}

${guia(slug)}${moduloDe(slug)}

${variantes(c).map((v) => `- ${v}\n`).join("")}- Instalar: \`dokka add ${slug}\`. Módulo: \`crate::components::ui::${slug}\`
- Página con demo: /catalogo/${slug}
- Código: ${repo}/tree/main/components/${slug}/src${demo ? `\n- Ejemplo completo de uso (estado, dibujo y pulsaciones): ${repo}/tree/main/demos/${slug}/src` : ""}

#### Para dejarlo funcionando

${funciona(slug)}

#### Ejemplo que compila

${bloque("rust", ejemploDe(slug))}

#### Firmas

${bloque("rust", apis.get(slug)!)}
`
}

writeFileSync(
  join(root, "public/llms-full.txt"),
  BOM + `${intro}

${resumen.join("\n\n")}

## Características

${lista(d.caracteristicas)}

${reglas}

${instalacion}

${comoSeUsa}

${usoGeneral}

## Cómo funcionan

${d.flujo.join(" → ")}

Las dependencias van en un solo sentido, hacia el núcleo:

${lineas(d.piezas.map((p: any) => `- **${p.nombre}**. Conoce: ${p.conoce} No sabe nada de: ${p.ignora}`))}

### El núcleo

${lista(d.nucleo)}

${baseYPintado}

## Motor líquido

Movimiento elástico y aspecto de cristal para cualquier pieza flotante (botones redondos, controles). No es para botones de texto ni de avisos. La app guarda un \`Liquid\` por pieza.

${lista(d.motorLiquido)}

${bloque("rust", i.aProyecto(read("core/dokka-liquid/examples/uso.rs").trim().replaceAll("dokka_liquid", "dokka_ui::liquid").replaceAll("dokka_scene", "dokka_ui::scene").replaceAll("dokka_theme", "dokka_ui::theme")))}

${bloque("rust", unir(piezasDe("dokka-liquid")))}

## Adaptación

${lista(d.adaptaciones)}

Los componentes describen solo el dibujo. El uso con teclado, el foco y los lectores de pantalla los pone la aplicación.

## Licencia

MIT: se puede usar, modificar y redistribuir, también en proyectos comerciales, conservando el aviso de licencia.

## Tipos base

Los tipos del núcleo que aparecen en las firmas de los componentes, con sus campos. Los iconos de \`dokka-icons\` son funciones que reciben un color y devuelven un \`Drawing\`.

${lineas(["dokka-scene", "dokka-model", "dokka-theme"].map(base))}
## Referencia de componentes

Cada bloque lista los tipos y las firmas públicas del crate, con sus comentarios y sin sus cuerpos.

${lineas(d.familias.map((f: any) => `## ${f.nombre}\n\n${f.descripcion}\n\n${lineas(f.slugs.map(referencia))}`))}`,
)
// llms.txt se basta solo: instalación, programa, tipos base y cómo usar cada componente.
const sinDoc = (c: string) => c.split("\n").filter((l) => !/^\s*\/\/\//.test(l)).join("\n")
const ventana = ["dokka-win-surface", "dokka-win-composition"]
  .flatMap(piezasDe)
  .filter((p) => /^Installer(Window|Event|Renderer|Photo|EntryData)$/.test(p.nombre))
const corta = (slug: string) => {
  const c = porSlug(slug)
  return `### ${c.nombre}

${c.descripcion}${variantes(c).map((v) => ` ${v}.`).join("")}

Instalar: \`dokka add ${slug}\`

\`use crate::components::ui::${slug};\`

${funciona(slug)}\n\nEjemplo, para \`src/${slug}.rs\`:

${bloque("rust", ejemploDe(slug))}

Tipos y firmas:

${uso[slug].como.map((x: string) => `- ${x}`).join("\n")}

${bloque("rust", sinDoc(apis.get(slug)!))}
`
}

writeFileSync(
  join(root, "public/llms.txt"),
  BOM + `${intro}

${comoSeUsa}

${reglas}

${instalacion}

${usoGeneral}

## Cómo usar los ejemplos

Cada componente trae abajo un ejemplo que compila, con una función \`ejemplo(theme, scene)\` que añade el componente a la escena. Para verlo: guárdalo como \`src/<componente>.rs\` junto al programa completo, declara \`mod <componente>;\` en \`main.rs\` y, antes de dibujar, llama a \`<componente>::ejemplo(&theme, &mut scene)\`. Agranda \`WIDTH\` y \`HEIGHT\` para que quepa. \`app_grid\`, \`dock\`, \`menubar\`, \`page_dots\` y \`search_field\` son blancos porque van sobre el escritorio: necesitan un fondo oscuro.

## La ventana y el pintor

${bloque("rust", sinDoc(unir(ventana)))}

## Cristal

${a.cristal.resumen}

${a.cristal.instalacion}

${bloque("powershell", a.cristal.comando)}

${a.cristal.lente}

${bloque("rust", a.cristal.ejemplo)}

## Tipos base

${lineas(["dokka-scene", "dokka-model", "dokka-theme"].map((x) => sinDoc(base(x))))}
## Componentes

${lineas(d.familias.map((f: any) => `## ${f.nombre}\n\n${lineas(f.slugs.map(corta))}`))}
## Más

- [Referencia con comentarios y guía de cuándo usar cada componente](/llms-full.txt)
- [Repositorio](${repo})
`,
)
// La Skill que se instala en un asistente: las mismas reglas, en corto.
const skill = `---
name: dokka-ui
description: Interfaz de apps de Windows en Rust con Dokka Components UI. Úsala siempre que haya que crear o cambiar una pantalla, ventana, panel o control en una app que use los componentes de Dokka Components UI (src/components/ui/), o cuando se pida una interfaz de escritorio en Rust.
---

# Dokka Components UI

La interfaz ya está hecha. Tú solo la colocas y la conectas con la lógica.

## Reglas

${d.reglasDeUso.map((r: string) => `- ${r}`).join("\n")}
${a.reglasDeCodigo.map((r: string) => `- ${r}`).join("\n")}
- No inventes funciones, props ni componentes: usa solo los que aparecen en la documentación.

## Pasos

Con el MCP \`dokka\` conectado:

1. Si la app no existe, \`crear_proyecto\` con una carpeta nueva.
2. \`listar_componentes\` y elige.
3. \`ver_componente\` de cada uno antes de escribir código.
4. Instala cada uno con \`dokka add <nombre>\` en la carpeta del proyecto (la primera vez, \`dokka init\`).
5. \`cargo build\` y corrige hasta que compile.

Sin el MCP, lee https://dokkaui.pages.dev/llms.txt: trae la instalación, un programa completo y un ejemplo de cada componente.

## Archivos

La lógica en \`src/app_core.rs\`, sin importar \`components::ui\`. La interfaz en \`src/ui.rs\`, sin nada de la lógica. \`src/main.rs\` las conecta.
`
mkdirSync("public/skill/dokka-ui", { recursive: true })
writeFileSync("public/skill/dokka-ui/SKILL.md", skill)

console.log(componentes.length, "componentes")

// Las reglas para el AGENTS.md que deja `dokka init` en cada proyecto. El CLI las incluye con include_str!.
writeFileSync(
  join(root, "cli/reglas.md"),
  `# Reglas de la interfaz (Dokka Components UI)

Este proyecto usa **Dokka Components UI**. Sus componentes están en \`src/components/ui/\`. Esa carpeta es de la librería, no del proyecto.

## Reglas

${d.reglasDeUso.map((r: string) => `- ${r}`).join("\n")}

## Reglas de código

${a.reglasDeCodigo.map((r: string) => `- ${r}`).join("\n")}

## Cómo usarlos

- Instalar: \`dokka add <nombre>\` (la primera vez, \`dokka init\`). La lista: \`dokka list\`.
- Importar: \`use crate::components::ui::<nombre>;\`. La base está en los crates \`dokka_scene\`, \`dokka_theme\`, \`dokka_icons\`, \`dokka_model\`, \`dokka_liquid\` y \`dokka_glass\`; el pintor, en \`dokka_win_composition\`; las ventanas, en \`dokka_win_surface\`.
- Estructura: la lógica en \`app_core.rs\`, sin nada de \`components::ui\`; la interfaz en \`ui.rs\`, sin nada de la lógica; \`main.rs\` las conecta.
- Cómo se conecta cada componente, con un ejemplo que compila: https://dokkaui.pages.dev/llms.txt

${d.reparto.map((f: any) => `- **${f.que}**. La librería: ${f.libreria} Tu app: ${f.app}`).join("\n")}
`,
)
