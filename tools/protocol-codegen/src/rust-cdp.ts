import { readFileSync } from "node:fs"
import { join } from "node:path"

import { resolveRef } from "./protocol.ts"
import type { Domain, ProtocolNode, ProtocolType } from "./protocol.ts"
import {
  NameScope,
  deriveLine,
  fieldName,
  matchArm,
  rustString,
  snake,
  upperCamel,
} from "./rust.ts"

export const CDP_RUST_OUTPUT = "crates/cdp-protocol/generated/lib.rs"
const CDP_RUST_CONFIG = "crates/cdp-protocol/config.json"

const SPEC = "https://chromedevtools.github.io/devtools-protocol/tot"

interface CdpRustConfig {
  readonly commands: ReadonlyArray<string>
  readonly events: ReadonlyArray<string>
}

interface Member {
  readonly domain: Domain
  readonly name: string
  readonly method: string
  readonly parameters: ReadonlyArray<ProtocolNode>
}

interface Command extends Member {
  readonly returns: ReadonlyArray<ProtocolNode>
}

interface Struct {
  readonly kind: "struct"
  readonly domain: string
  readonly rustName: string
  readonly anchor: string
  readonly properties: ReadonlyArray<ProtocolNode>
}

interface StringEnum {
  readonly kind: "enum"
  readonly domain: string
  readonly rustName: string
  readonly anchor: string | undefined
  readonly values: ReadonlyArray<string>
}

interface Newtype {
  readonly kind: "newtype"
  readonly domain: string
  readonly rustName: string
  readonly anchor: string
  readonly inner: "String" | "i64" | "f64"
}

interface Alias {
  readonly kind: "alias"
  readonly domain: string
  readonly rustName: string
  readonly anchor: string
  readonly node: ProtocolNode
}

type Item = Struct | StringEnum | Newtype | Alias

export function readCdpRustConfig(root: string): CdpRustConfig {
  const raw: unknown = JSON.parse(readFileSync(join(root, CDP_RUST_CONFIG), "utf8"))
  if (typeof raw !== "object" || raw === null) throw new Error(`${CDP_RUST_CONFIG}: not an object`)
  const commands = (raw as { readonly commands?: unknown }).commands
  const events = (raw as { readonly events?: unknown }).events
  return { commands: sortedNames(commands, "commands"), events: sortedNames(events, "events") }
}

function sortedNames(value: unknown, key: string): ReadonlyArray<string> {
  if (!Array.isArray(value) || !value.every((entry) => typeof entry === "string")) {
    throw new Error(`${CDP_RUST_CONFIG}: "${key}" must be an array of method names`)
  }
  const names = value as ReadonlyArray<string>
  for (let index = 1; index < names.length; index++) {
    const previous = names[index - 1] ?? ""
    const current = names[index] ?? ""
    if (previous >= current) {
      throw new Error(`${CDP_RUST_CONFIG}: "${key}" must be sorted and unique at ${current}`)
    }
  }
  return names
}

function domainModule(domain: string): string {
  return snake(domain)
}

function splitMethod(method: string): readonly [string, string] {
  const dot = method.indexOf(".")
  if (dot <= 0) throw new Error(`${CDP_RUST_CONFIG}: ${method} is not Domain.name`)
  return [method.slice(0, dot), method.slice(dot + 1)]
}

class Model {
  readonly #domains: ReadonlyMap<string, Domain>
  readonly #types = new Map<string, ProtocolType>()
  readonly #items = new Map<string, Item>()
  readonly #order: Array<string> = []
  readonly #scopes = new Map<string, NameScope>()
  readonly #inline = new Map<ProtocolNode, string>()

  constructor(domains: ReadonlyArray<Domain>) {
    this.#domains = new Map(domains.map((domain) => [domain.name, domain]))
    for (const domain of domains) {
      for (const type of domain.types) this.#types.set(`${domain.name}.${type.id}`, type)
    }
  }

  domain(name: string): Domain {
    const domain = this.#domains.get(name)
    if (domain === undefined) throw new Error(`${CDP_RUST_CONFIG}: no CDP domain ${name}`)
    return domain
  }

  scope(domain: string): NameScope {
    let scope = this.#scopes.get(domain)
    if (scope === undefined) {
      scope = new NameScope(`module ${domainModule(domain)}`)
      this.#scopes.set(domain, scope)
    }
    return scope
  }

  entries(): ReadonlyArray<readonly [string, Item]> {
    return this.#order.map((key) => {
      const item = this.#items.get(key)
      if (item === undefined) throw new Error(`lost generated item ${key}`)
      return [key, item] as const
    })
  }

  inlineName(node: ProtocolNode): string {
    const name = this.#inline.get(node)
    if (name === undefined) throw new Error(`inline enum was never registered: ${JSON.stringify(node)}`)
    return name
  }

  add(key: string, item: Item): void {
    if (this.#items.has(key)) throw new Error(`generated item added twice: ${key}`)
    this.#items.set(key, item)
    this.#order.push(key)
  }

  visitProperties(properties: ReadonlyArray<ProtocolNode>, domain: string, owner: string): void {
    for (const property of properties) {
      if (property.name === undefined) throw new Error(`property without a name in ${owner}`)
      this.visitNode(property, domain, `${owner}${upperCamel(property.name)}`)
    }
  }

  visitNode(node: ProtocolNode, domain: string, inlineName: string): void {
    if (node.$ref !== undefined) {
      this.visitType(resolveRef(node.$ref, domain))
      return
    }
    if (node.enum !== undefined) {
      if (this.#inline.has(node)) return
      const name = this.scope(domain).claim(inlineName)
      this.#inline.set(node, name)
      this.add(`${domain}.<inline>.${name}`, {
        kind: "enum",
        domain,
        rustName: name,
        anchor: undefined,
        values: node.enum,
      })
      return
    }
    if (node.type === "array") {
      if (node.items === undefined) throw new Error(`array without items in ${inlineName}`)
      this.visitNode(node.items, domain, inlineName)
    }
  }

  visitType(key: string): void {
    if (this.#items.has(key)) return
    const type = this.#types.get(key)
    if (type === undefined) throw new Error(`unresolved CDP $ref ${key}`)
    const [domain] = splitMethod(key)
    const rustName = this.scope(domain).claim(upperCamel(type.id))
    const anchor = `${SPEC}/${domain}/#type-${type.id}`
    if (type.enum !== undefined) {
      this.add(key, { kind: "enum", domain, rustName, anchor, values: type.enum })
      return
    }
    switch (type.type) {
      case "object":
        if (type.properties === undefined) {
          this.add(key, { kind: "alias", domain, rustName, anchor, node: type })
          return
        }
        this.add(key, { kind: "struct", domain, rustName, anchor, properties: type.properties })
        this.visitProperties(type.properties, domain, rustName)
        return
      case "array":
        this.add(key, { kind: "alias", domain, rustName, anchor, node: type })
        if (type.items === undefined) throw new Error(`array type without items: ${key}`)
        this.visitNode(type.items, domain, rustName)
        return
      case "string":
        this.add(key, { kind: "newtype", domain, rustName, anchor, inner: "String" })
        return
      case "integer":
        this.add(key, { kind: "newtype", domain, rustName, anchor, inner: "i64" })
        return
      case "number":
        this.add(key, { kind: "newtype", domain, rustName, anchor, inner: "f64" })
        return
      default:
        throw new Error(`unsupported CDP type ${key}: ${JSON.stringify(type)}`)
    }
  }

  references(node: ProtocolNode, domain: string, viaPointer: boolean, out: Set<string>): void {
    if (node.$ref !== undefined) {
      const key = resolveRef(node.$ref, domain)
      if (!viaPointer) out.add(key)
      return
    }
    if (node.type === "array" && node.items !== undefined) {
      this.references(node.items, domain, true, out)
    }
  }

  structEdges(item: Struct): ReadonlySet<string> {
    const out = new Set<string>()
    for (const property of item.properties) this.references(property, item.domain, false, out)
    return out
  }

  itemByKey(key: string): Item | undefined {
    return this.#items.get(key)
  }
}

function reaches(model: Model, from: string, target: string): boolean {
  const seen = new Set<string>()
  const stack = [from]
  while (stack.length > 0) {
    const key = stack.pop()
    if (key === undefined) break
    if (key === target) return true
    if (seen.has(key)) continue
    seen.add(key)
    const item = model.itemByKey(key)
    if (item?.kind !== "struct") continue
    for (const next of model.structEdges(item)) stack.push(next)
  }
  return false
}

function typePath(model: Model, key: string, fromDomain: string): string {
  const item = model.itemByKey(key)
  if (item === undefined) throw new Error(`type ${key} was not collected`)
  return item.domain === fromDomain
    ? item.rustName
    : `super::${domainModule(item.domain)}::${item.rustName}`
}

function rustType(
  model: Model,
  node: ProtocolNode,
  domain: string,
  owner: string | undefined,
  boxable: boolean,
): string {
  if (node.$ref !== undefined) {
    const key = resolveRef(node.$ref, domain)
    const path = typePath(model, key, domain)
    return boxable && owner !== undefined && reaches(model, key, owner) ? `Box<${path}>` : path
  }
  if (node.enum !== undefined) return model.inlineName(node)
  switch (node.type) {
    case "string":
      return "String"
    case "integer":
      return "i64"
    case "number":
      return "f64"
    case "boolean":
      return "bool"
    case "any":
      return "serde_json::Value"
    case "object":
      if (node.properties !== undefined) throw new Error(`inline object in ${domain}`)
      return "serde_json::Map<String, serde_json::Value>"
    case "array":
      return `Vec<${rustType(model, node.items ?? {}, domain, owner, false)}>`
    default:
      throw new Error(`unsupported CDP node in ${domain}: ${JSON.stringify(node)}`)
  }
}

function emitItem(model: Model, key: string, item: Item): string {
  const indent = "    "
  const link = item.anchor === undefined ? "" : `${indent}/// <${item.anchor}>\n`
  switch (item.kind) {
    case "enum": {
      const scope = new NameScope(`enum ${item.rustName}`)
      const variants = item.values
        .map((value) => {
          const name = scope.claim(upperCamel(value))
          return `${indent}    #[serde(rename = ${rustString(value)})]\n${indent}    ${name},\n`
        })
        .join("")
      return `${link}${deriveLine(indent, ["Copy", "Eq", "Hash"])}${indent}pub enum ${item.rustName} {\n${variants}${indent}}\n`
    }
    case "newtype":
      return `${link}${deriveLine(indent, newtypeDerives(item.inner))}${indent}#[serde(transparent)]\n${indent}pub struct ${item.rustName}(pub ${item.inner});\n`
    case "alias":
      return `${link}${indent}pub type ${item.rustName} = ${rustType(model, item.node.type === "array" ? item.node : { type: "object" }, item.domain, undefined, false)};\n`
    case "struct":
      return `${link}${deriveLine(indent, [])}${structBody(model, item, key, indent)}`
  }
}

function newtypeDerives(inner: Newtype["inner"]): ReadonlyArray<string> {
  switch (inner) {
    case "String":
      return ["Eq", "Hash"]
    case "i64":
      return ["Copy", "Eq", "Hash"]
    case "f64":
      return ["Copy"]
  }
}

function structBody(model: Model, item: Struct, ownerKey: string, indent: string): string {
  if (item.properties.length === 0) return `${indent}pub struct ${item.rustName} {}\n`
  const scope = new NameScope(`struct ${item.rustName}`)
  const fields = item.properties
    .map((property) => {
      const name = property.name ?? ""
      const field = scope.claim(fieldName(name))
      const inner = rustType(model, property, item.domain, ownerKey, true)
      const attributes: Array<string> = []
      if (field.replace(/^r#/, "") !== name) {
        attributes.push(`${indent}    #[serde(rename = ${rustString(name)})]\n`)
      }
      if (property.optional === true) {
        attributes.push(`${indent}    #[serde(default, skip_serializing_if = "Option::is_none")]\n`)
        if (inner === "serde_json::Value") {
          attributes.push(`${indent}    #[serde(deserialize_with = "crate::present")]\n`)
        }
        return `${attributes.join("")}${indent}    pub ${field}: Option<${inner}>,\n`
      }
      return `${attributes.join("")}${indent}    pub ${field}: ${inner},\n`
    })
    .join("")
  return `${indent}pub struct ${item.rustName} {\n${fields}${indent}}\n`
}

function collect(model: Model, config: CdpRustConfig): {
  readonly commands: ReadonlyArray<ParsedCommand>
  readonly events: ReadonlyArray<ParsedEvent>
} {
  const commands = config.commands.map((method) => {
    const [domainName, name] = splitMethod(method)
    const domain = model.domain(domainName)
    const spec = domain.commands.find((command) => command.name === name)
    if (spec === undefined) throw new Error(`${CDP_RUST_CONFIG}: ${method} is not in the protocol`)
    const scope = model.scope(domainName)
    const params = scope.claim(`${upperCamel(name)}Params`)
    const result = scope.claim(`${upperCamel(name)}Result`)
    const parameters = spec.parameters ?? []
    const returns = spec.returns ?? []
    const anchor = `${SPEC}/${domainName}/#method-${name}`
    model.add(
      `${method}.<params>`,
      { kind: "struct", domain: domainName, rustName: params, anchor, properties: parameters },
    )
    model.visitProperties(parameters, domainName, upperCamel(name))
    model.add(
      `${method}.<result>`,
      { kind: "struct", domain: domainName, rustName: result, anchor, properties: returns },
    )
    model.visitProperties(returns, domainName, `${upperCamel(name)}Result`)
    return { domain, name, method, parameters, returns, params, result }
  })
  const events = config.events.map((method) => {
    const [domainName, name] = splitMethod(method)
    const domain = model.domain(domainName)
    const spec = domain.events.find((event) => event.name === name)
    if (spec === undefined) throw new Error(`${CDP_RUST_CONFIG}: ${method} is not in the protocol`)
    const params = model.scope(domainName).claim(`${upperCamel(name)}Event`)
    const parameters = spec.parameters ?? []
    model.add(
      `${method}.<event>`,
      {
        kind: "struct",
        domain: domainName,
        rustName: params,
        anchor: `${SPEC}/${domainName}/#event-${name}`,
        properties: parameters,
      },
    )
    model.visitProperties(parameters, domainName, upperCamel(name))
    return { domain, name, method, parameters, params }
  })
  return { commands, events }
}

export function emitCdpRust(domains: ReadonlyArray<Domain>, config: CdpRustConfig): string {
  const model = new Model(domains)
  const { commands, events } = collect(model, config)
  return emitModules(model, commands, events)
}

type ParsedCommand = Command & { readonly params: string; readonly result: string }
type ParsedEvent = Member & { readonly params: string }

function emitModules(
  model: Model,
  commands: ReadonlyArray<ParsedCommand>,
  events: ReadonlyArray<ParsedEvent>,
): string {
  const byDomain = new Map<string, Array<string>>()
  for (const [key, item] of model.entries()) {
    const list = byDomain.get(item.domain) ?? []
    list.push(emitItem(model, key, item))
    byDomain.set(item.domain, list)
  }
  for (const [domain, list] of commandsByDomain(commands)) {
    const items = byDomain.get(domain) ?? []
    items.push(emitDomainCommand(list))
    byDomain.set(domain, items)
  }
  const modules = [...byDomain.entries()]
    .sort(([left], [right]) => domainModule(left).localeCompare(domainModule(right)))
    .map(([domain, items]) => `pub mod ${domainModule(domain)} {\n${items.join("\n")}}\n`)
  return [
    `// ${SPEC}/\n`,
    modules.join("\n"),
    emitCommandEnum(commands),
    emitMethodImpls(commands),
    emitEventImpls(events),
    COMMAND_SUPPORT,
  ].join("\n")
}

function commandsByDomain(
  commands: ReadonlyArray<ParsedCommand>,
): ReadonlyMap<string, ReadonlyArray<ParsedCommand>> {
  const grouped = new Map<string, Array<ParsedCommand>>()
  for (const command of commands) {
    const list = grouped.get(command.domain.name) ?? []
    list.push(command)
    grouped.set(command.domain.name, list)
  }
  return grouped
}

function emitDomainCommand(commands: ReadonlyArray<ParsedCommand>): string {
  const scope = new NameScope("domain enum Command")
  const variants = commands
    .map((command) => {
      const variant = scope.claim(upperCamel(command.name))
      const anchor = `${SPEC}/${command.domain.name}/#method-${command.name}`
      return `        /// <${anchor}>\n        ${variant}(${command.params}),\n`
    })
    .join("")
  const arms = commands
    .map((command) =>
      matchArm(
        "                ",
        rustString(command.name),
        `params_of(params).map(Self::${upperCamel(command.name)})`,
      ),
    )
    .join("")
  return `    use super::{CommandError, params_of};

    #[derive(Clone, Debug, PartialEq)]
    pub enum Command {
${variants}    }

    impl Command {
        pub(super) fn parse(
            name: &str,
            params: Option<&serde_json::Value>,
        ) -> Result<Self, CommandError> {
            match name {
${arms}                _ => Err(CommandError::MethodNotFound),
            }
        }
    }
`
}

function emitCommandEnum(commands: ReadonlyArray<ParsedCommand>): string {
  const scope = new NameScope("enum Command")
  const domains = [...commandsByDomain(commands).keys()]
  const variants = domains
    .map((domain) => `    ${scope.claim(upperCamel(domain))}(${domainModule(domain)}::Command),\n`)
    .join("")
  const arms = domains
    .map((domain) =>
      matchArm(
        "            ",
        `Some((${rustString(domain)}, name))`,
        `${domainModule(domain)}::Command::parse(name, params).map(Self::${upperCamel(domain)})`,
      ),
    )
    .join("")
  return `#[derive(Clone, Debug, PartialEq)]
pub enum Command {
${variants}}

impl Command {
    pub fn parse(method: &str, params: Option<&serde_json::Value>) -> Result<Self, CommandError> {
        match method.split_once('.') {
${arms}            _ => Err(CommandError::MethodNotFound),
        }
    }
}
`
}

function emitMethodImpls(commands: ReadonlyArray<ParsedCommand>): string {
  return commands
    .map((command) => {
      const module = domainModule(command.domain.name)
      return `impl Method for ${module}::${command.params} {
    const NAME: &'static str = ${rustString(command.method)};
    type Result = ${module}::${command.result};
}
`
    })
    .join("\n")
}

function emitEventImpls(events: ReadonlyArray<ParsedEvent>): string {
  return events
    .map(
      (event) => `impl Event for ${domainModule(event.domain.name)}::${event.params} {
    const METHOD: &'static str = ${rustString(event.method)};
}
`,
    )
    .join("\n")
}

const COMMAND_SUPPORT = `pub trait Method {
    const NAME: &'static str;
    type Result: serde::Serialize;
}

pub trait Event: serde::Serialize {
    const METHOD: &'static str;
}

// https://chromedevtools.github.io/devtools-protocol/tot/ — a command carries an id, a method and its params; a reply carries the id and either the result or an error; an event carries a method and its params; sessionId scopes a message to a flattened session
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct CommandMessage<P> {
    pub id: serde_json::Value,
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<P>,
    #[serde(rename = "sessionId", default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

// https://chromedevtools.github.io/devtools-protocol/tot/
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(untagged)]
pub enum Reply<R> {
    Success {
        id: serde_json::Value,
        result: R,
        #[serde(rename = "sessionId", default, skip_serializing_if = "Option::is_none")]
        session_id: Option<String>,
    },
    Error {
        id: serde_json::Value,
        error: Error,
        #[serde(rename = "sessionId", default, skip_serializing_if = "Option::is_none")]
        session_id: Option<String>,
    },
}

// https://www.jsonrpc.org/specification#error-object
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Error {
    pub code: i64,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

// https://chromedevtools.github.io/devtools-protocol/tot/
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct EventMessage<P> {
    pub method: String,
    pub params: P,
    #[serde(rename = "sessionId", default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

#[derive(Debug)]
pub enum CommandError {
    MethodNotFound,
    ParamsNotObject,
    InvalidParams(serde_json::Error),
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MethodNotFound => formatter.write_str("method not found"),
            Self::ParamsNotObject => formatter.write_str("params must be an object"),
            Self::InvalidParams(error) => write!(formatter, "invalid params: {error}"),
        }
    }
}

impl std::error::Error for CommandError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::MethodNotFound | Self::ParamsNotObject => None,
            Self::InvalidParams(error) => Some(error),
        }
    }
}

// https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#type-CallArgument — a present null is a value, not a missing field
fn present<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<serde_json::Value>, D::Error> {
    <serde_json::Value as serde::Deserialize>::deserialize(deserializer).map(Some)
}

fn params_of<T: serde::de::DeserializeOwned>(
    params: Option<&serde_json::Value>,
) -> Result<T, CommandError> {
    match params {
        None => T::deserialize(serde_json::Value::Object(serde_json::Map::new()))
            .map_err(CommandError::InvalidParams),
        Some(object @ serde_json::Value::Object(_)) => {
            T::deserialize(object).map_err(CommandError::InvalidParams)
        }
        Some(_) => Err(CommandError::ParamsNotObject),
    }
}
`
