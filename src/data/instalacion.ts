// Comandos para instalar el CLI. Provisionales hasta confirmar el nombre final.

export const comandos = [
  { id: "cargo", label: "cargo", cmd: "cargo install dokka\ndokka init" },
  { id: "binstall", label: "binstall", cmd: "cargo binstall dokka\ndokka init" },
]

export const comandoAnadir = (slug: string) => [
  { id: "add", label: "dokka", cmd: `dokka add ${slug}` },
]
