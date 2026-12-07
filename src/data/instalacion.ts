// Instalación real de hoy: dependencias de Cargo desde el repositorio.
// El CLI `dokka add` está planificado y todavía no existe.

export const repositorio = "https://github.com/iFor-Luxx/Dokka-Component"

const cargoAdd = (crates: string[]) => `cargo add --git ${repositorio} ${crates.join(" ")}`

const instalar = (crates: string[]) => [
  { id: "cargo", label: "cargo add", cmd: cargoAdd(crates) },
  {
    id: "toml",
    label: "Cargo.toml",
    cmd: ["# Debajo de [dependencies]", ...crates.map((c) => `${c} = { git = "${repositorio}" }`)].join("\n"),
  },
]

// La librería: las dos bases que usan todos los componentes, y encima los que se quieran.
export const bases = instalar(["dokka-scene", "dokka-theme"])
export const componente = instalar(["dokka-switch"])

// Los crates que necesita cada componente salen de los Cargo.toml: los suyos y los de los
// componentes que reutiliza, porque sus tipos pueden aparecer en tu código.
const manifiestos = import.meta.glob("/components/*/Cargo.toml", {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>

const nucleo = ["dokka-scene", "dokka-theme", "dokka-model", "dokka-icons"]

const dependencias = (slug: string, vistos = new Set<string>()) => {
  const manifiesto = manifiestos[`/components/${slug}/Cargo.toml`] ?? ""
  for (const [, crate] of manifiesto.matchAll(/^(dokka-[a-z-]+)/gm)) {
    if (crate === `dokka-${slug.replaceAll("_", "-")}` || vistos.has(crate)) continue
    vistos.add(crate)
    if (!nucleo.includes(crate)) dependencias(crate.replace("dokka-", "").replaceAll("-", "_"), vistos)
  }
  return vistos
}

export const comandoAnadir = (slug: string) => {
  const usa = [...dependencias(slug)]
  const crates = [
    `dokka-${slug.replaceAll("_", "-")}`,
    ...nucleo.filter((crate) => usa.includes(crate)),
    ...usa.filter((crate) => !nucleo.includes(crate)),
  ]
  return instalar(crates)
}
