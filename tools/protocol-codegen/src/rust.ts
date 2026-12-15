const RUST_KEYWORDS = new Set([
  "as", "async", "await", "box", "break", "const", "continue", "crate", "dyn", "else", "enum",
  "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "macro",
  "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return", "static", "struct",
  "super", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use", "virtual",
  "where", "while", "yield",
])

const UNRAW_KEYWORDS = new Set(["crate", "self", "Self", "super"])

const MAX_WIDTH = 100

function words(identifier: string): ReadonlyArray<string> {
  const spaced = identifier
    .replaceAll(/([a-z0-9])([A-Z])/g, "$1 $2")
    .replaceAll(/([A-Z]+)([A-Z][a-z])/g, "$1 $2")
    .replaceAll(/([A-Za-z])([0-9])/g, "$1 $2")
  return spaced.split(/[^A-Za-z0-9]+/).filter((word) => word !== "")
}

export function upperCamel(identifier: string): string {
  const parts = words(identifier).map(
    (word) => word.charAt(0).toUpperCase() + word.slice(1).toLowerCase(),
  )
  const joined = parts.join("")
  if (joined === "") throw new Error(`cannot name ${JSON.stringify(identifier)} in Rust`)
  return /^[0-9]/.test(joined) ? `V${joined}` : joined
}

export function snake(identifier: string): string {
  const joined = words(identifier)
    .map((word) => word.toLowerCase())
    .join("_")
  if (joined === "") throw new Error(`cannot name ${JSON.stringify(identifier)} in Rust`)
  return /^[0-9]/.test(joined) ? `v${joined}` : joined
}

export function fieldName(identifier: string): string {
  const name = snake(identifier)
  if (UNRAW_KEYWORDS.has(name)) return `${name}_`
  return RUST_KEYWORDS.has(name) ? `r#${name}` : name
}

export function rustString(value: string): string {
  return JSON.stringify(value)
}

export class NameScope {
  readonly #used = new Set<string>()
  readonly #what: string

  constructor(what: string) {
    this.#what = what
  }

  claim(name: string): string {
    if (this.#used.has(name)) throw new Error(`generated Rust name collides in ${this.#what}: ${name}`)
    this.#used.add(name)
    return name
  }
}

export function deriveLine(indent: string, extra: ReadonlyArray<string>): string {
  const traits = ["Clone", ...extra, "Debug", "PartialEq"].sort()
  traits.push("serde::Deserialize", "serde::Serialize")
  return `${indent}#[derive(${traits.join(", ")})]\n`
}

export function matchArm(indent: string, pattern: string, body: string): string {
  const line = `${indent}${pattern} => ${body},`
  if (line.length <= MAX_WIDTH) return `${line}\n`
  const block = `${indent}    ${body}`
  if (block.length > MAX_WIDTH) throw new Error(`generated Rust match arm is wider than rustfmt allows: ${block.trim()}`)
  return `${indent}${pattern} => {\n${block}\n${indent}}\n`
}
