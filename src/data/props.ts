// La tabla de props sale del código: los campos `pub` de cada `…Props` y su
// comentario `///`. Nada escrito a mano.

export type Prop = { nombre: string; descripcion: string }

export function propsDe(codigo: string): Prop[] {
  const props: Prop[] = []
  for (const struct of codigo.replace(/\r/g, "").matchAll(/^pub struct \w*Props(?:<[^>]*>)? \{\n([\s\S]*?)\n\}/gm)) {
    let doc: string[] = []
    for (const linea of struct[1].split("\n")) {
      const comentario = linea.match(/^\s*\/\/\/ ?(.*)$/)
      if (comentario) {
        doc.push(comentario[1])
        continue
      }
      const campo = linea.match(/^\s*pub (\w+):/)
      if (campo) props.push({ nombre: campo[1], descripcion: doc.join(" ").replace(/\[?`\]?/g, "") })
      doc = []
    }
  }
  return props
}
