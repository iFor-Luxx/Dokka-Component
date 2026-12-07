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

// Los crates del núcleo que usa cada componente salen de su propio Cargo.toml.
const manifiestos = import.meta.glob("/components/*/Cargo.toml", {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>

const nucleo = ["dokka-scene", "dokka-theme", "dokka-model", "dokka-icons"]

export const comandoAnadir = (slug: string) => {
  const manifiesto = manifiestos[`/components/${slug}/Cargo.toml`] ?? ""
  const usa = nucleo.filter((crate) => new RegExp(`^${crate}\\b`, "m").test(manifiesto))
  const crates = [`dokka-${slug.replaceAll("_", "-")}`, ...usa]
  return instalar(crates)
}
