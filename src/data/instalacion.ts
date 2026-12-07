// Instalación real: el comando `dokka` copia el código del componente al proyecto del usuario.

export const repositorio = "https://github.com/iFor-Luxx/Dokka-Component"

const terminal = (cmd: string) => [{ id: "terminal", label: "terminal", cmd }]

export const instalarComando = terminal(`cargo install --git ${repositorio} dokka`)

export const comandoAnadir = (slug: string) => terminal(`dokka add ${slug}`)
