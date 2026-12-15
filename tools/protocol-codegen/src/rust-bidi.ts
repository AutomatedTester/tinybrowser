// https://w3c.github.io/webdriver-bidi/#protocol
// https://www.rfc-editor.org/rfc/rfc8610
import { readFileSync } from "node:fs"
import { join } from "node:path"

import type { BidiProtocol } from "./bidi.ts"
import type { Bound, CddlDefinition, CddlEntry, CddlType, CddlVariant } from "./cddl.ts"
import { NameScope, fieldName, rustString, snake, upperCamel } from "./rust.ts"

export const BIDI_RUST_OUTPUT = "crates/bidi-protocol/generated/lib.rs"
const BIDI_RUST_CONFIG = "crates/bidi-protocol/config.json"

const SPEC = "https://w3c.github.io/webdriver-bidi"
const PERMISSIONS_SPEC = "https://w3c.github.io/permissions/#webdriver-bidi-module-permissions"
const VENDOR_CDDL =
  "https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/sdk/vendor/webdriver-bidi/tinybrowser.cddl"

const EXTRA_ROOTS = ["ErrorCode"] as const

export interface BidiRustConfig {
  readonly commands: ReadonlyArray<string>
  readonly events: ReadonlyArray<string>
}

export function readBidiRustConfig(root: string): BidiRustConfig {
  const raw: unknown = JSON.parse(readFileSync(join(root, BIDI_RUST_CONFIG), "utf8"))
  if (typeof raw !== "object" || raw === null) throw new Error(`${BIDI_RUST_CONFIG} must be an object`)
  const record = raw as Record<string, unknown>
  return { commands: sortedNames(record.commands, "commands"), events: sortedNames(record.events, "events") }
}

function sortedNames(value: unknown, key: string): ReadonlyArray<string> {
  if (!Array.isArray(value) || !value.every((item): item is string => typeof item === "string")) {
    throw new Error(`${BIDI_RUST_CONFIG} ${key} must be an array of strings`)
  }
  const sorted = [...value].sort()
  if (sorted.some((item, index) => item !== value[index])) throw new Error(`${BIDI_RUST_CONFIG} ${key} must be sorted`)
  if (new Set(value).size !== value.length) throw new Error(`${BIDI_RUST_CONFIG} ${key} must be unique`)
  return value
}

type Primitive = "String" | "bool" | "i64" | "u64" | "f64" | "serde_json::Value"

type RType =
  | { readonly kind: "primitive"; readonly rust: Primitive }
  | { readonly kind: "item"; readonly key: string }
  | { readonly kind: "vec"; readonly element: RType; readonly nonEmpty: boolean }
  | { readonly kind: "tuple"; readonly elements: ReadonlyArray<RType> }
  | { readonly kind: "nullable"; readonly inner: RType }
  | { readonly kind: "map"; readonly value: RType }
  | { readonly kind: "boxed"; readonly inner: RType }

type Literal = string | number | boolean

interface Field {
  readonly json: string
  readonly type: RType
  readonly optional: boolean
}

interface StructItem {
  readonly kind: "struct"
  readonly fields: ReadonlyArray<Field>
  readonly rest: RType | undefined
}

interface LiteralsItem {
  readonly kind: "literals"
  readonly values: ReadonlyArray<string>
}

interface UnionVariant {
  readonly name: string
  readonly literal?: Literal
  readonly type?: RType
}

interface UnionItem {
  readonly kind: "union"
  readonly variants: ReadonlyArray<UnionVariant>
  readonly exclusive: boolean
}

interface NewtypeItem {
  readonly kind: "newtype"
}

interface AliasItem {
  readonly kind: "alias"
  readonly target: RType
}

interface NumberItem {
  readonly kind: "number"
  readonly rust: "i64" | "u64" | "f64"
  readonly minimum: Bound | undefined
  readonly maximum: Bound | undefined
}

type ItemBody = StructItem | LiteralsItem | UnionItem | NewtypeItem | AliasItem | NumberItem

interface Item {
  readonly module: string
  readonly rustName: string
  readonly cddl: string
  readonly body: ItemBody
}

interface Expanded {
  readonly fields: ReadonlyArray<{ readonly name: string; readonly optional: boolean; readonly type: CddlType }>
  readonly rest: CddlType | undefined
}

function moduleOf(cddlName: string): { readonly module: string; readonly name: string } {
  const parts = cddlName.split(".")
  if (parts.length === 1) return { module: "", name: parts[0] ?? cddlName }
  if (parts[0] === "tinybrowser") {
    if (parts.length !== 3) throw new Error(`unexpected vendor CDDL name ${cddlName}`)
    return { module: `tinybrowser_${snake(parts[1] ?? "")}`, name: parts[2] ?? "" }
  }
  if (parts.length !== 2) throw new Error(`unexpected CDDL name ${cddlName}`)
  return { module: snake(parts[0] ?? ""), name: parts[1] ?? "" }
}

function link(cddlName: string): string {
  if (cddlName.startsWith("tinybrowser.")) return VENDOR_CDDL
  if (cddlName.startsWith("permissions.")) return PERMISSIONS_SPEC
  const { module } = moduleOf(cddlName)
  if (module === "") return `${SPEC}/#protocol`
  return `${SPEC}/#module-${cddlName.split(".")[0] ?? ""}`
}

function occurrence(entry: CddlEntry): "required" | "optional" | "repeated" {
  if (entry.occurrence.min === 1 && entry.occurrence.max === 1) return "required"
  if (entry.occurrence.min === 0 && entry.occurrence.max === 1) return "optional"
  if (entry.occurrence.max === null) return "repeated"
  throw new Error(`unsupported occurrence ${entry.occurrence.min}..${entry.occurrence.max}`)
}

class Model {
  readonly #protocol: BidiProtocol
  readonly #items = new Map<string, Item>()
  readonly #building = new Map<string, { readonly module: string; readonly rustName: string }>()
  readonly #scopes = new Map<string, NameScope>()

  constructor(protocol: BidiProtocol) {
    this.#protocol = protocol
  }

  items(): ReadonlyMap<string, Item> {
    return this.#items
  }

  item(key: string): Item {
    const item = this.#items.get(key)
    if (item === undefined) throw new Error(`no item ${key}`)
    return item
  }

  nameOf(key: string): { readonly module: string; readonly rustName: string } {
    return this.#items.get(key) ?? this.#building.get(key) ?? this.item(key)
  }

  definition(name: string): CddlDefinition {
    const definition = this.#protocol.byName.get(name)
    if (definition === undefined) throw new Error(`unresolved CDDL reference ${name}`)
    return definition
  }

  #claim(module: string, name: string): string {
    let scope = this.#scopes.get(module)
    if (scope === undefined) {
      scope = new NameScope(`BiDi module ${module === "" ? "crate root" : module}`)
      this.#scopes.set(module, scope)
    }
    return scope.claim(name)
  }

  claimMarker(cddlName: string): { readonly module: string; readonly rustName: string } {
    const { module, name } = moduleOf(cddlName)
    return { module, rustName: this.#claim(module, upperCamel(name)) }
  }

  reference(name: string): RType {
    const definition = this.definition(name)
    const textId = definition.type.kind === "native" && definition.type.name === "text"
    const primitive = textId ? undefined : this.#primitiveOf(definition.type)
    if (primitive !== undefined) return primitive
    this.#define(name, definition.type)
    return { kind: "item", key: name }
  }

  #primitiveOf(type: CddlType): RType | undefined {
    switch (type.kind) {
      case "native":
        switch (type.name) {
          case "any":
            return { kind: "primitive", rust: "serde_json::Value" }
          case "bool":
            return { kind: "primitive", rust: "bool" }
          case "int":
            return { kind: "primitive", rust: "i64" }
          case "uint":
            return { kind: "primitive", rust: "u64" }
          case "float":
          case "number":
            return { kind: "primitive", rust: "f64" }
          case "text":
            return { kind: "primitive", rust: "String" }
          case "null":
            return undefined
        }
        return undefined
      default:
        return undefined
    }
  }

  #numberBody(type: CddlType): NumberItem {
    switch (type.kind) {
      case "range": {
        return {
          kind: "number",
          rust: type.float ? "f64" : type.minimum >= 0 ? "u64" : "i64",
          minimum: { value: type.minimum, exclusive: false },
          maximum: { value: type.maximum, exclusive: !type.inclusive },
        }
      }
      case "bounded": {
        const base = this.#numberBody(type.base)
        return { kind: "number", rust: base.rust, minimum: type.minimum ?? base.minimum, maximum: type.maximum ?? base.maximum }
      }
      case "reference":
        return this.#numberBody(this.definition(type.name).type)
      case "native":
        switch (type.name) {
          case "int":
            return { kind: "number", rust: "i64", minimum: undefined, maximum: undefined }
          case "uint":
            return { kind: "number", rust: "u64", minimum: undefined, maximum: undefined }
          case "float":
          case "number":
            return { kind: "number", rust: "f64", minimum: undefined, maximum: undefined }
          default:
            throw new Error(`${type.name} is not numeric`)
        }
      default:
        throw new Error(`${JSON.stringify(type)} is not numeric`)
    }
  }

  #define(key: string, type: CddlType): void {
    if (this.#items.has(key) || this.#building.has(key)) return
    const { module, name } = moduleOf(key)
    const rustName = this.#claim(module, upperCamel(name))
    this.#building.set(key, { module, rustName })
    const body = this.#definitionBody(key, rustName, type)
    this.#items.set(key, { module, rustName, cddl: key, body })
    this.#building.delete(key)
  }

  #anonymous(owner: Item | { readonly module: string; readonly rustName: string; readonly cddl: string }, suffix: string, build: (rustName: string) => ItemBody): RType {
    const key = `${owner.cddl}#${suffix}`
    if (!this.#items.has(key) && !this.#building.has(key)) {
      const rustName = this.#claim(owner.module, `${owner.rustName}${upperCamel(suffix)}`)
      this.#building.set(key, { module: owner.module, rustName })
      const body = build(rustName)
      this.#items.set(key, { module: owner.module, rustName, cddl: key, body })
      this.#building.delete(key)
    }
    return { kind: "item", key }
  }

  #definitionBody(key: string, rustName: string, type: CddlType): ItemBody {
    const owner = { module: moduleOf(key).module, rustName, cddl: key }
    switch (type.kind) {
      case "native":
        if (type.name === "text") return { kind: "newtype" }
        throw new Error(`${key}: a native definition other than text is a primitive`)
      case "reference":
        return { kind: "alias", target: this.reference(type.name) }
      case "literal":
        if (typeof type.value !== "string") throw new Error(`${key}: only string literal definitions are supported`)
        return { kind: "literals", values: [type.value] }
      case "choice":
        return this.#choiceBody(owner, type.options)
      case "group":
        return this.#groupBody(owner, type)
      case "array":
        return { kind: "alias", target: this.#arrayType(owner, "item", type.variants) }
      case "range":
      case "bounded":
        return this.#numberBody(type)
    }
  }

  #choiceBody(owner: { readonly module: string; readonly rustName: string; readonly cddl: string }, options: ReadonlyArray<CddlType>): ItemBody {
    if (options.some(isNull)) throw new Error(`${owner.cddl}: a nullable definition must be a field type`)
    if (options.every((option) => option.kind === "literal" && typeof option.value === "string")) {
      return { kind: "literals", values: options.map((option) => (option as { value: string }).value) }
    }
    const scope = new NameScope(`${owner.cddl} variants`)
    const variants = options.map((option, index): UnionVariant => {
      if (option.kind === "literal") {
        if (option.value === null) throw new Error("unreachable null literal")
        return { name: scope.claim(literalVariant(String(option.value))), literal: option.value }
      }
      const type = this.type(owner, `variant${index + 1}`, option)
      return { name: scope.claim(this.variantName(type, index)), type }
    })
    return { kind: "union", variants, exclusive: false }
  }

  variantName(type: RType, index: number): string {
    switch (type.kind) {
      case "item":
        return this.nameOf(type.key).rustName
      case "primitive":
        switch (type.rust) {
          case "String":
            return "Text"
          case "bool":
            return "Bool"
          case "i64":
          case "u64":
            return "Integer"
          case "f64":
            return "Number"
          case "serde_json::Value":
            return "Any"
        }
        return `Variant${index + 1}`
      case "vec":
        return "List"
      case "tuple":
        return "Tuple"
      case "map":
        return "Map"
      case "nullable":
        return "Nullable"
      case "boxed":
        return this.variantName(type.inner, index)
    }
  }

  #groupBody(owner: { readonly module: string; readonly rustName: string; readonly cddl: string }, type: Extract<CddlType, { kind: "group" }>): ItemBody {
    const single = singleSpread(type.variants)
    if (single !== undefined) {
      if (single.kind === "choice") return this.#choiceBody(owner, single.options)
      if (single.kind === "reference") return { kind: "alias", target: this.reference(single.name) }
      return this.#definitionBody(owner.cddl, owner.rustName, single)
    }
    const members = unionSpreads(type.variants)
    if (members !== undefined) return this.#choiceBody(owner, members)
    const expanded = this.#expandVariants(type.variants, false)
    if (expanded.length === 1) {
      const only = expanded[0]
      if (only === undefined) throw new Error("empty group")
      return this.#structBody(owner, only)
    }
    const scope = new NameScope(`${owner.cddl} variants`)
    const variants = expanded.map((fields, index): UnionVariant => {
      const distinct = distinguishingField(fields, expanded)
      const suffix = distinct ?? `variant${index + 1}`
      const variantType = this.#anonymous(owner, suffix, () => this.#structBody(owner, fields, suffix))
      return { name: scope.claim(upperCamel(suffix)), type: variantType }
    })
    return { kind: "union", variants, exclusive: true }
  }

  #structBody(owner: { readonly module: string; readonly rustName: string; readonly cddl: string }, expanded: Expanded, prefix = ""): StructItem {
    const seen = new Set<string>()
    const fields = expanded.fields.map((field): Field => {
      if (seen.has(field.name)) throw new Error(`${owner.cddl}: duplicate field ${field.name}`)
      seen.add(field.name)
      return { json: field.name, optional: field.optional, type: this.type(owner, `${prefix}${capitalizeFirst(field.name)}`, field.type) }
    })
    const rest = expanded.rest === undefined ? undefined : this.type(owner, `${prefix}Rest`, expanded.rest)
    return { kind: "struct", fields, rest }
  }

  type(owner: { readonly module: string; readonly rustName: string; readonly cddl: string }, suffix: string, type: CddlType): RType {
    const primitive = this.#primitiveOf(type)
    if (primitive !== undefined) return primitive
    switch (type.kind) {
      case "reference":
        return this.reference(type.name)
      case "literal":
        if (type.value === null) throw new Error(`${owner.cddl}.${suffix}: null is only valid inside a choice`)
        if (typeof type.value !== "string") {
          const literal = type.value
          return this.#anonymous(owner, suffix, () => ({ kind: "union", variants: [{ name: literalVariant(String(literal)), literal }], exclusive: false }))
        }
        return this.#anonymous(owner, suffix, () => ({ kind: "literals", values: [type.value as string] }))
      case "choice": {
        const nonNull = type.options.filter((option) => !isNull(option))
        if (nonNull.length !== type.options.length) {
          if (nonNull.length === 0) throw new Error(`${owner.cddl}.${suffix}: a field cannot be only null`)
          const inner = nonNull.length === 1 && nonNull[0] !== undefined
            ? this.type(owner, suffix, nonNull[0])
            : this.#anonymous(owner, suffix, () => this.#choiceBody(owner, nonNull))
          return { kind: "nullable", inner }
        }
        if (type.options.length === 1 && type.options[0] !== undefined) return this.type(owner, suffix, type.options[0])
        return this.#anonymous(owner, suffix, (rustName) => this.#choiceBody({ ...owner, rustName, cddl: `${owner.cddl}#${suffix}` }, type.options))
      }
      case "group": {
        const single = singleSpread(type.variants)
        if (single !== undefined) return this.type(owner, suffix, single)
        return this.#anonymous(owner, suffix, (rustName) => this.#groupBody({ ...owner, rustName, cddl: `${owner.cddl}#${suffix}` }, type))
      }
      case "array":
        return this.#arrayType(owner, suffix, type.variants)
      case "native":
        throw new Error(`${owner.cddl}.${suffix}: null is only valid inside a choice`)
      case "range":
      case "bounded":
        return this.#anonymous(owner, suffix, () => this.#numberBody(type))
    }
  }

  #arrayType(owner: { readonly module: string; readonly rustName: string; readonly cddl: string }, suffix: string, variants: ReadonlyArray<CddlVariant>): RType {
    if (variants.length !== 1) throw new Error(`${owner.cddl}.${suffix}: array choices are not supported`)
    const entries = variants[0]?.entries ?? []
    const first = entries[0]
    if (entries.length === 1 && first !== undefined && first.kind === "spread" && occurrence(first) === "repeated") {
      return { kind: "vec", element: this.type(owner, `${suffix}Item`, first.type), nonEmpty: first.occurrence.min === 1 }
    }
    return {
      kind: "tuple",
      elements: entries.map((entry, index) => {
        if (entry.kind !== "spread" || occurrence(entry) !== "required") {
          throw new Error(`${owner.cddl}.${suffix}: only fixed tuples are supported`)
        }
        return this.type(owner, `${suffix}${index}`, entry.type)
      }),
    }
  }

  #expandVariants(variants: ReadonlyArray<CddlVariant>, optional: boolean): ReadonlyArray<Expanded> {
    return variants.flatMap((variant) => this.#expandVariant(variant, optional))
  }

  #expandVariant(variant: CddlVariant, optional: boolean): ReadonlyArray<Expanded> {
    let possibilities: Array<Expanded> = [{ fields: [], rest: undefined }]
    for (const entry of variant.entries) {
      const additions = this.#expandEntry(entry, optional)
      const next: Array<Expanded> = []
      for (const current of possibilities) {
        for (const addition of additions) {
          if (current.rest !== undefined && addition.rest !== undefined) throw new Error("two map rests in one struct")
          next.push({ fields: [...current.fields, ...addition.fields], rest: current.rest ?? addition.rest })
        }
      }
      possibilities = next
    }
    return possibilities
  }

  #expandEntry(entry: CddlEntry, optional: boolean): ReadonlyArray<Expanded> {
    if (entry.kind === "field") {
      if (occurrence(entry) === "repeated") throw new Error(`repeated map field ${entry.name}`)
      return [{ fields: [{ name: entry.name, optional: optional || occurrence(entry) === "optional", type: entry.type }], rest: undefined }]
    }
    if (entry.kind === "mapKey") {
      if (entry.key.kind !== "native" || entry.key.name !== "text") throw new Error("map keys must be text")
      return [{ fields: [], rest: entry.value }]
    }
    if (occurrence(entry) === "repeated") throw new Error("a map cannot spread a repeated group")
    return this.#expandSpread(entry.type, optional || occurrence(entry) === "optional")
  }

  #expandSpread(type: CddlType, optional: boolean): ReadonlyArray<Expanded> {
    switch (type.kind) {
      case "group":
        return this.#expandVariants(type.variants, optional)
      case "reference": {
        const definition = this.definition(type.name)
        if (definition.type.kind === "group") return this.#expandVariants(definition.type.variants, optional)
        if (definition.type.kind === "reference" || definition.type.kind === "choice") {
          return this.#expandSpread(definition.type, optional)
        }
        throw new Error(`cannot spread ${type.name}`)
      }
      case "choice":
        return type.options.flatMap((option) => this.#expandSpread(option, optional))
      default:
        throw new Error(`cannot spread ${JSON.stringify(type)}`)
    }
  }

  tagValues(type: RType, field: string): ReadonlyArray<string> | undefined {
    if (type.kind !== "item") return undefined
    const item = this.item(type.key)
    switch (item.body.kind) {
      case "struct": {
        const tag = item.body.fields.find((candidate) => candidate.json === field && !candidate.optional)
        if (tag === undefined || tag.type.kind !== "item") return undefined
        const literal = this.item(tag.type.key)
        if (literal.body.kind !== "literals") return undefined
        return literal.body.values
      }
      case "union": {
        const values: string[] = []
        for (const variant of item.body.variants) {
          if (variant.type === undefined) return undefined
          const nested = this.tagValues(variant.type, field)
          if (nested === undefined) return undefined
          values.push(...nested)
        }
        return values
      }
      case "alias":
        return this.tagValues(item.body.target, field)
      default:
        return undefined
    }
  }
}

function literalVariant(value: string): string {
  if (value === "") return "Empty"
  if (value.startsWith("-")) return `Negative${upperCamel(value === "-0" ? "zero" : value.slice(1))}`
  return upperCamel(value)
}

function capitalizeFirst(value: string): string {
  return value.charAt(0).toUpperCase() + value.slice(1)
}

function isNull(type: CddlType): boolean {
  return (type.kind === "literal" && type.value === null) || (type.kind === "native" && type.name === "null")
}

function singleSpread(variants: ReadonlyArray<CddlVariant>): CddlType | undefined {
  if (variants.length !== 1) return undefined
  const entries = variants[0]?.entries ?? []
  const entry = entries[0]
  if (entries.length !== 1 || entry === undefined || entry.kind !== "spread") return undefined
  return occurrence(entry) === "required" ? entry.type : undefined
}

function unionSpreads(variants: ReadonlyArray<CddlVariant>): ReadonlyArray<CddlType> | undefined {
  if (variants.length < 2) return undefined
  const members: CddlType[] = []
  for (const variant of variants) {
    const entry = variant.entries[0]
    if (variant.entries.length !== 1 || entry === undefined || entry.kind !== "spread") return undefined
    if (occurrence(entry) !== "required") return undefined
    members.push(entry.type)
  }
  return members
}

function distinguishingField(fields: Expanded, all: ReadonlyArray<Expanded>): string | undefined {
  for (const field of fields.fields) {
    if (field.optional) continue
    const elsewhere = all.some((other) => other !== fields && other.fields.some((candidate) => candidate.name === field.name))
    if (!elsewhere) return field.name
  }
  return undefined
}

interface Method {
  readonly method: string
  readonly definition: string
  readonly params: string
  readonly result?: string
}

function rustType(model: Model, type: RType, from: string): string {
  switch (type.kind) {
    case "primitive":
      return type.rust
    case "item": {
      const item = model.item(type.key)
      if (item.module === from) return item.rustName
      if (item.module === "") return `crate::${item.rustName}`
      return `crate::${item.module}::${item.rustName}`
    }
    case "vec":
      return type.nonEmpty ? `crate::NonEmpty<${rustType(model, type.element, from)}>` : `Vec<${rustType(model, type.element, from)}>`
    case "tuple": {
      const elements = type.elements.map((element) => rustType(model, element, from))
      return elements.length === 1 ? `(${elements[0]},)` : `(${elements.join(", ")})`
    }
    case "nullable":
      return `crate::Nullable<${rustType(model, type.inner, from)}>`
    case "boxed":
      return `Box<${rustType(model, type.inner, from)}>`
    case "map":
      return `std::collections::BTreeMap<String, ${rustType(model, type.value, from)}>`
  }
}

function directItems(model: Model, type: RType): ReadonlyArray<string> {
  switch (type.kind) {
    case "item":
      return [type.key]
    case "nullable":
    case "boxed":
      return directItems(model, type.inner)
    case "tuple":
      return type.elements.flatMap((element) => directItems(model, element))
    default:
      return []
  }
}

function itemEdges(model: Model, key: string): ReadonlyArray<string> {
  const body = model.item(key).body
  switch (body.kind) {
    case "struct":
      return body.fields.flatMap((field) => directItems(model, field.type))
    case "union":
      return body.variants.flatMap((variant) => (variant.type === undefined ? [] : directItems(model, variant.type)))
    case "alias":
      return directItems(model, body.target)
    default:
      return []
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
    stack.push(...itemEdges(model, key))
  }
  return false
}

function boxCycles(model: Model, owner: string, type: RType): RType {
  switch (type.kind) {
    case "item":
      return reaches(model, type.key, owner) ? { kind: "boxed", inner: type } : type
    case "nullable":
      return { kind: "nullable", inner: boxCycles(model, owner, type.inner) }
    case "tuple":
      return { kind: "tuple", elements: type.elements.map((element) => boxCycles(model, owner, element)) }
    default:
      return type
  }
}

function hashable(model: Model, type: RType, seen = new Set<string>()): { readonly eq: boolean; readonly hash: boolean } {
  switch (type.kind) {
    case "primitive":
      return { eq: type.rust !== "f64" && type.rust !== "serde_json::Value", hash: type.rust !== "f64" && type.rust !== "serde_json::Value" }
    case "item": {
      if (seen.has(type.key)) return { eq: true, hash: true }
      seen.add(type.key)
      const item = model.item(type.key)
      switch (item.body.kind) {
        case "newtype":
        case "literals":
          return { eq: true, hash: true }
        case "number":
          return { eq: item.body.rust !== "f64", hash: item.body.rust !== "f64" }
        case "alias":
          return hashable(model, item.body.target, seen)
        case "struct":
          return combine([...item.body.fields.map((field) => field.type), ...(item.body.rest === undefined ? [] : [item.body.rest])].map((field) => hashable(model, field, seen)), false)
        case "union":
          return combine(item.body.variants.flatMap((variant) => (variant.type === undefined ? [] : [hashable(model, variant.type, seen)])), item.body.variants.some((variant) => typeof variant.literal === "number"))
      }
      return { eq: false, hash: false }
    }
    case "vec":
      return hashable(model, type.element, seen)
    case "nullable":
    case "boxed":
      return hashable(model, type.inner, seen)
    case "tuple":
      return combine(type.elements.map((element) => hashable(model, element, seen)), false)
    case "map": {
      const value = hashable(model, type.value, seen)
      return { eq: value.eq, hash: false }
    }
  }
}

function combine(parts: ReadonlyArray<{ readonly eq: boolean; readonly hash: boolean }>, floatLiteral: boolean): { readonly eq: boolean; readonly hash: boolean } {
  const eq = !floatLiteral && parts.every((part) => part.eq)
  return { eq, hash: eq && parts.every((part) => part.hash) }
}

function derives(model: Model, key: string, extra: ReadonlyArray<string>, serde: boolean): string {
  const { eq, hash } = hashable(model, { kind: "item", key })
  const traits = ["Clone", "Debug", "PartialEq", ...extra]
  if (eq) traits.push("Eq")
  if (hash) traits.push("Hash")
  traits.sort()
  if (serde) traits.push("serde::Deserialize", "serde::Serialize")
  return `#[derive(${traits.join(", ")})]\n`
}

// https://www.rfc-editor.org/rfc/rfc8610#section-3.5.1 — a map without \`* text => any\` is closed; the engine ignores unknown keys like Chromium and Firefox, except in the maps WPT checks as closed (emulation/set_media_features_override/invalid.py)
const CLOSED_MAPS: ReadonlySet<string> = new Set(["emulation.MediaFeatures"])

function emitItem(model: Model, key: string, item: Item): string {
  const docs = `/// <${link(item.cddl.split("#")[0] ?? item.cddl)}> — \`${item.cddl}\`\n`
  const from = item.module
  switch (item.body.kind) {
    case "newtype":
      return `${docs}${derives(model, key, [], true)}#[serde(transparent)]\npub struct ${item.rustName}(pub String);\n`
    case "alias":
      return `${docs}pub type ${item.rustName} = ${rustType(model, item.body.target, from)};\n`
    case "literals": {
      const scope = new NameScope(`${item.cddl} literals`)
      const variants = item.body.values.map((value) => ({ value, name: scope.claim(literalVariant(value)) }))
      const body = variants.map((variant) => `    #[serde(rename = ${rustString(variant.value)})]\n    ${variant.name},\n`).join("")
      const asStr = variants.map((variant) => `            Self::${variant.name} => ${rustString(variant.value)},\n`).join("")
      return `${docs}${derives(model, key, ["Copy"], true)}pub enum ${item.rustName} {\n${body}}\n\nimpl ${item.rustName} {\n    #[must_use]\n    pub fn as_str(self) -> &'static str {\n        match self {\n${asStr}        }\n    }\n}\n`
    }
    case "struct": {
      const scope = new NameScope(`${item.cddl} fields`)
      const fields = item.body.fields.map((field) => {
        const name = scope.claim(fieldName(field.json))
        const attributes: string[] = []
        if (name.replace(/^r#/, "") !== field.json) attributes.push(`rename = ${rustString(field.json)}`)
        const inner = rustType(model, boxCycles(model, key, field.type), from)
        if (field.optional) {
          attributes.push(`default`, `skip_serializing_if = "Option::is_none"`, `deserialize_with = "crate::present"`)
          return `${attributes.length > 0 ? `    #[serde(${attributes.join(", ")})]\n` : ""}    pub ${name}: Option<${inner}>,\n`
        }
        if (field.type.kind === "nullable") attributes.push(`deserialize_with = "crate::required"`)
        return `${attributes.length > 0 ? `    #[serde(${attributes.join(", ")})]\n` : ""}    pub ${name}: ${inner},\n`
      })
      if (item.body.rest !== undefined) {
        const restName = scope.claim("extensible")
        const restType = item.body.rest.kind === "primitive" && item.body.rest.rust === "serde_json::Value"
          ? "serde_json::Map<String, serde_json::Value>"
          : `std::collections::BTreeMap<String, ${rustType(model, item.body.rest, from)}>`
        fields.push(`    #[serde(flatten)]\n    pub ${restName}: ${restType},\n`)
      }
      const defaultable = item.body.fields.every((field) => field.optional)
      const extra = defaultable ? ["Default"] : []
      const name = item.rustName
      if (CLOSED_MAPS.has(item.cddl) && item.body.rest !== undefined) throw new Error(`${item.cddl} is extensible, so it cannot be closed`)
      return `${docs}${derives(model, key, extra, true)}#[serde(remote = "Self"${CLOSED_MAPS.has(item.cddl) ? ", deny_unknown_fields" : ""})]\npub struct ${name} {\n${fields.join("")}}\n\nimpl serde::Serialize for ${name} {\n    fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {\n        ${name}::serialize(self, serializer)\n    }\n}\n\nimpl<'de> serde::Deserialize<'de> for ${name} {\n    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {\n        ${name}::deserialize(crate::MapOnly(deserializer))\n    }\n}\n`
    }
    case "union":
      return emitUnion(model, key, item, item.body, docs)
    case "number":
      return emitNumber(model, key, item, item.body, docs)
  }
}

const FLOAT_CONSTANTS = new Map([
  [Math.PI / 2, "core::f64::consts::FRAC_PI_2"],
  [Math.PI, "core::f64::consts::PI"],
  [Math.PI * 2, "core::f64::consts::TAU"],
])

function numberLiteral(rust: NumberItem["rust"], value: number): string {
  if (rust !== "f64") return separated(String(value))
  const constant = FLOAT_CONSTANTS.get(value)
  if (constant !== undefined) return constant
  const text = String(value)
  return /[.e]/.test(text) ? text : `${separated(text)}.0`
}

function separated(digits: string): string {
  const sign = digits.startsWith("-") ? "-" : ""
  const body = sign === "" ? digits : digits.slice(1)
  if (body.length <= 4) return digits
  return `${sign}${body.replaceAll(/\B(?=(\d{3})+$)/g, "_")}`
}

function saturate(body: NumberItem): string {
  const floor = body.minimum !== undefined && !(body.rust === "u64" && body.minimum.value === 0)
  const ceiling = body.maximum !== undefined
  if (floor && ceiling) return "value.clamp(Self::MIN, Self::MAX)"
  if (floor) return "value.max(Self::MIN)"
  if (ceiling) return "value.min(Self::MAX)"
  return "value"
}

function emitNumber(model: Model, key: string, item: Item, body: NumberItem, docs: string): string {
  const name = item.rustName
  const checks: string[] = []
  const consts: string[] = []
  if (body.minimum !== undefined) {
    consts.push(`    pub const MIN: ${body.rust} = ${numberLiteral(body.rust, body.minimum.value)};\n`)
    if (!(body.rust === "u64" && body.minimum.value === 0)) checks.push(`value ${body.minimum.exclusive ? ">" : ">="} Self::MIN`)
  }
  if (body.maximum !== undefined) {
    consts.push(`    pub const MAX: ${body.rust} = ${numberLiteral(body.rust, body.maximum.value)};\n`)
    checks.push(`value ${body.maximum.exclusive ? "<" : "<="} Self::MAX`)
  }
  if (checks.length === 0) throw new Error(`${item.cddl}: a number item needs a bound`)
  if (checks.length === 2 && body.minimum?.exclusive === false) {
    checks.splice(0, 2, `(Self::MIN..${body.maximum?.exclusive === true ? "" : "="}Self::MAX).contains(&value)`)
  }
  const range = `${body.minimum === undefined ? "" : `${body.minimum.exclusive ? "(" : "["}${body.minimum.value}`}, ${body.maximum === undefined ? "" : `${body.maximum.value}${body.maximum.exclusive ? ")" : "]"}`}`
  const integer = body.rust !== "f64"
  const fromU32 = integer && (body.minimum?.value ?? 0) <= 0 && (body.maximum?.value ?? Infinity) >= 4294967295
  const fromI32 = body.rust === "i64" && (body.minimum?.value ?? -Infinity) <= -2147483648 && (body.maximum?.value ?? Infinity) >= 2147483647
  const lossless = [
    ...(fromU32 ? ["u32"] : []),
    ...(fromI32 ? ["i32"] : []),
  ]
    .map((small) => `\nimpl From<${small}> for ${name} {\n    fn from(value: ${small}) -> Self {\n        Self(${body.rust}::from(value))\n    }\n}\n`)
    .join("")
  const saturating = integer
    ? `\n    #[must_use]\n    pub fn saturating(value: ${body.rust}) -> Self {\n        Self(${saturate(body)})\n    }\n`
    : ""
  const decode = body.rust === "f64"
    ? `        let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;\n        Self::new(value)`
    : `        let value = crate::integer(deserializer)?;\n        ${body.rust}::try_from(value).ok().and_then(Self::new)`
  return `${docs}${derives(model, key, ["Copy"], false)}pub struct ${name}(${body.rust});\n\nimpl ${name} {\n${consts.join("")}\n    #[must_use]\n    pub fn new(value: ${body.rust}) -> Option<Self> {\n        if ${checks.join(" && ")} {\n            Some(Self(value))\n        } else {\n            None\n        }\n    }\n${saturating}\n    #[must_use]\n    pub fn get(self) -> ${body.rust} {\n        self.0\n    }\n}\n${lossless}\nimpl serde::Serialize for ${name} {\n    fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {\n        serde::Serialize::serialize(&self.0, serializer)\n    }\n}\n\nimpl<'de> serde::Deserialize<'de> for ${name} {\n    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {\n${decode}.ok_or_else(|| serde::de::Error::custom(format!(${rustString(`${name} must be in ${range}: {value}`)})))\n    }\n}\n`
}

function emitUnion(model: Model, key: string, item: Item, body: UnionItem, docs: string): string {
  const from = item.module
  const variants = body.variants
    .map((variant) => (variant.type === undefined ? `    ${variant.name},\n` : `    ${variant.name}(${rustType(model, variant.type, from)}),\n`))
    .join("")
  const serialize = body.variants
    .map((variant) => {
      if (variant.type !== undefined) return `            Self::${variant.name}(value) => value.serialize(serializer),\n`
      const literal = variant.literal
      if (typeof literal === "string") return `            Self::${variant.name} => serializer.serialize_str(${rustString(literal)}),\n`
      if (typeof literal === "boolean") return `            Self::${variant.name} => serializer.serialize_bool(${literal}),\n`
      return `            Self::${variant.name} => serializer.serialize_f64(${Number.isInteger(literal) ? `${literal}.0` : String(literal)}),\n`
    })
    .join("")
  const literalChecks = body.variants
    .filter((variant) => variant.type === undefined)
    .map((variant) => {
      const literal = variant.literal
      return `        if value == serde_json::json!(${typeof literal === "string" ? rustString(literal) : String(literal)}) {\n            return Ok(Self::${variant.name});\n        }\n`
    })
    .join("")
  const typed = body.variants.filter((variant): variant is UnionVariant & { readonly type: RType } => variant.type !== undefined)
  const tag = typed.length === 0 ? undefined : tagField(model, typed)
  const keys = typed.length < 2 || tag !== undefined ? undefined : distinguishingKeys(model, typed)
  let dispatch: string
  if (keys !== undefined && body.exclusive) {
    const presence = keys.map((key) => `value.get(${rustString(key)}).is_some()`).join(", ")
    const arms = typed
      .map((variant, index) => {
        const pattern = keys.map((_, other) => String(other === index)).join(", ")
        return `            (${pattern}) => serde_json::from_value(value).map(Self::${variant.name}).map_err(serde::de::Error::custom),\n`
      })
      .join("")
    dispatch = `        match (${presence}) {\n${arms}            _ => Err(serde::de::Error::custom(format!(${rustString(`${item.rustName} needs exactly one of ${keys.join(", ")}: {value}`)}))),\n        }\n`
  } else if (keys !== undefined) {
    const arms = typed
      .map((variant, index) => `        if value.get(${rustString(keys[index] ?? "")}).is_some() {\n            return serde_json::from_value(value).map(Self::${variant.name}).map_err(serde::de::Error::custom);\n        }\n`)
      .join("")
    dispatch = `${arms}        Err(serde::de::Error::custom(format!(${rustString(`${item.rustName} needs one of ${keys.join(", ")}: {value}`)})))\n`
  } else if (typed.length === 0) {
    dispatch = `        Err(serde::de::Error::custom(format!(${rustString(`${item.rustName} is not one of its literals: {value}`)})))\n`
  } else if (tag !== undefined) {
    const arms = typed
      .map((variant) => {
        const values = model.tagValues(variant.type, tag) ?? []
        const pattern = `Some(${values.map((value) => rustString(value)).join(" | ")})`
        return `            ${pattern} => serde_json::from_value(value).map(Self::${variant.name}).map_err(serde::de::Error::custom),\n`
      })
      .join("")
    dispatch = `        match value.get(${rustString(tag)}).and_then(serde_json::Value::as_str) {\n${arms}            _ => Err(serde::de::Error::custom(format!(${rustString(`${item.rustName} has no variant for {}: {value}`)}, ${rustString(tag)}))),\n        }\n`
  } else {
    const tries = typed
      .map((variant) => `        if let Ok(parsed) = serde_json::from_value(value.clone()) {\n            return Ok(Self::${variant.name}(parsed));\n        }\n`)
      .join("")
    dispatch = `${tries}        Err(serde::de::Error::custom(format!(${rustString(`${item.rustName} matches none of its variants: {value}`)})))\n`
  }
  return `${docs}${derives(model, key, [], false)}pub enum ${item.rustName} {\n${variants}}\n\nimpl serde::Serialize for ${item.rustName} {\n    fn serialize<S: serde::Serializer>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error> {\n        match self {\n${serialize}        }\n    }\n}\n\nimpl<'de> serde::Deserialize<'de> for ${item.rustName} {\n    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {\n        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;\n${literalChecks}${dispatch}    }\n}\n`
}

interface StructKeys {
  readonly required: ReadonlyArray<string>
  readonly all: ReadonlySet<string>
}

function structKeys(model: Model, type: RType): StructKeys | undefined {
  if (type.kind !== "item") return undefined
  const body = model.item(type.key).body
  if (body.kind === "alias") return structKeys(model, body.target)
  if (body.kind !== "struct") return undefined
  return {
    required: body.fields.filter((field) => !field.optional).map((field) => field.json),
    all: new Set(body.fields.map((field) => field.json)),
  }
}

// https://www.rfc-editor.org/rfc/rfc8610#section-3.5.1 — a map matches one member only when it has that member's own key; a type choice takes the first member whose key is present (WPT script/evaluate/target.py, session/unsubscribe), a group choice inside one map takes exactly one (WPT emulation/set_geolocation_override/invalid.py)
function distinguishingKeys(model: Model, typed: ReadonlyArray<UnionVariant & { readonly type: RType }>): ReadonlyArray<string> | undefined {
  const members = typed.map((variant) => structKeys(model, variant.type))
  const keys: string[] = []
  for (const [index, member] of members.entries()) {
    if (member === undefined) return undefined
    const own = member.required.find((key) => members.every((other, otherIndex) => otherIndex === index || other?.all.has(key) === false))
    if (own === undefined) return undefined
    keys.push(own)
  }
  return keys
}

function requiredFields(model: Model, type: RType): ReadonlyArray<string> {
  if (type.kind !== "item") return []
  const body = model.item(type.key).body
  switch (body.kind) {
    case "alias":
      return requiredFields(model, body.target)
    case "struct":
      return body.fields.filter((field) => !field.optional).map((field) => field.json)
    case "union":
      return body.variants.flatMap((variant) => (variant.type === undefined ? [] : requiredFields(model, variant.type)))
    default:
      return []
  }
}

function tagField(model: Model, typed: ReadonlyArray<UnionVariant & { readonly type: RType }>): string | undefined {
  const first = typed[0]
  const named = first === undefined ? [] : [...new Set(requiredFields(model, first.type))].sort()
  const candidates = ["type", "method", ...named.filter((field) => field !== "type" && field !== "method")]
  for (const candidate of candidates) {
    const seen = new Set<string>()
    let ok = true
    for (const variant of typed) {
      const values = model.tagValues(variant.type, candidate)
      if (values === undefined || values.length === 0) {
        ok = false
        break
      }
      for (const value of values) {
        if (seen.has(value)) ok = false
        seen.add(value)
      }
    }
    if (ok) return candidate
  }
  return undefined
}

export function emitBidiRust(protocol: BidiProtocol, config: BidiRustConfig): string {
  const model = new Model(protocol)
  const commands = config.commands.map((method): Method => {
    const command = protocol.commands.find((candidate) => candidate.method === method)
    if (command === undefined) throw new Error(`${BIDI_RUST_CONFIG}: ${method} is not a command in the vendored CDDL`)
    return { method, definition: command.definition, params: command.params, result: command.result }
  })
  const events = config.events.map((method): Method => {
    const event = protocol.events.find((candidate) => candidate.method === method)
    if (event === undefined) throw new Error(`${BIDI_RUST_CONFIG}: ${method} is not an event in the vendored CDDL`)
    return { method, definition: event.definition, params: event.params }
  })
  const markers = new Map<string, { readonly module: string; readonly rustName: string }>()
  for (const member of [...commands, ...events]) markers.set(member.definition, model.claimMarker(member.definition))
  const params = new Map<string, RType>()
  for (const member of [...commands, ...events]) {
    params.set(member.method, model.reference(member.params))
    if (member.result !== undefined) params.set(`${member.method}#result`, model.reference(member.result))
  }
  for (const root of EXTRA_ROOTS) model.reference(root)

  const byModule = new Map<string, Array<string>>()
  const push = (module: string, text: string): void => {
    const list = byModule.get(module) ?? []
    list.push(text)
    byModule.set(module, list)
  }
  for (const [key, item] of [...model.items()].sort(([left], [right]) => left.localeCompare(right))) {
    push(item.module, emitItem(model, key, item))
  }
  for (const command of commands) {
    const marker = markers.get(command.definition)
    if (marker === undefined) throw new Error("unreachable marker")
    const paramsType = params.get(command.method)
    const resultType = params.get(`${command.method}#result`)
    if (paramsType === undefined || resultType === undefined) throw new Error("unreachable params")
    push(marker.module, `/// <${link(command.definition)}> — \`${command.method}\`\n#[derive(Clone, Copy, Debug)]\npub struct ${marker.rustName};\n\nimpl crate::Method for ${marker.rustName} {\n    const NAME: &'static str = ${rustString(command.method)};\n    type Params = ${rustType(model, paramsType, marker.module)};\n    type Result = ${rustType(model, resultType, marker.module)};\n}\n`)
  }
  for (const event of events) {
    const marker = markers.get(event.definition)
    if (marker === undefined) throw new Error("unreachable marker")
    const paramsType = params.get(event.method)
    if (paramsType === undefined) throw new Error("unreachable params")
    push(marker.module, `/// <${link(event.definition)}> — \`${event.method}\`\n#[derive(Clone, Copy, Debug)]\npub struct ${marker.rustName};\n\nimpl crate::EventMethod for ${marker.rustName} {\n    const METHOD: &'static str = ${rustString(event.method)};\n    type Params = ${rustType(model, paramsType, marker.module)};\n}\n`)
  }
  const commandModules = new Map<string, Array<Method>>()
  for (const command of commands) {
    const marker = markers.get(command.definition)
    if (marker === undefined) throw new Error("unreachable marker")
    const list = commandModules.get(marker.module) ?? []
    list.push(command)
    commandModules.set(marker.module, list)
  }
  for (const [module, list] of commandModules) {
    const variants = list
      .map((command) => {
        const marker = markers.get(command.definition)
        const paramsType = params.get(command.method)
        if (marker === undefined || paramsType === undefined) throw new Error("unreachable")
        return `    /// <${link(command.definition)}> — \`${command.method}\`\n    ${marker.rustName}(${rustType(model, paramsType, module)}),\n`
      })
      .join("")
    const arms = list
      .map((command) => {
        const marker = markers.get(command.definition)
        if (marker === undefined) throw new Error("unreachable")
        return `            ${rustString(command.method)} => serde_json::from_value(params).map(Self::${marker.rustName}).map_err(crate::CommandError::InvalidParams),\n`
      })
      .join("")
    push(module, `#[derive(Clone, Debug, PartialEq)]\npub enum Command {\n${variants}}\n\nimpl Command {\n    pub(crate) fn parse(method: &str, params: serde_json::Value) -> core::result::Result<Self, crate::CommandError> {\n        match method {\n${arms}            _ => Err(crate::CommandError::UnknownCommand),\n        }\n    }\n}\n`)
  }
  const moduleNames = [...byModule.keys()].filter((module) => module !== "").sort()
  const rootItems = byModule.get("") ?? []
  const modules = moduleNames
    .map((module) => `#[rustfmt::skip]\npub mod ${module} {\n${indent((byModule.get(module) ?? []).join("\n"))}}\n`)
    .join("\n")
  const commandModuleNames = [...commandModules.keys()].sort()
  const rootVariants = commandModuleNames.map((module) => `    ${upperCamel(module)}(${module}::Command),\n`).join("")
  const prefixes = new Map<string, string>()
  for (const command of commands) {
    const marker = markers.get(command.definition)
    if (marker === undefined) throw new Error("unreachable marker")
    const prefix = command.method.slice(0, command.method.lastIndexOf("."))
    const existing = prefixes.get(prefix)
    if (existing !== undefined && existing !== marker.module) throw new Error(`${prefix} maps to two modules`)
    prefixes.set(prefix, marker.module)
  }
  const rootArms = [...prefixes]
    .sort(([left], [right]) => left.localeCompare(right))
    .map(([prefix, module]) => `            Some(${rustString(prefix)}) => ${module}::Command::parse(method, params).map(Self::${upperCamel(module)}),\n`)
    .join("")
  const root = `#[rustfmt::skip]\n#[derive(Clone, Debug, PartialEq)]\npub enum Command {\n${rootVariants}}\n\n#[rustfmt::skip]\nimpl Command {\n    /// <${SPEC}/#handle-an-incoming-message>\n    pub fn parse(method: &str, params: serde_json::Value) -> Result<Self, CommandError> {\n        match method.rsplit_once('.').map(|(module, _)| module) {\n${rootArms}            _ => Err(CommandError::UnknownCommand),\n        }\n    }\n}\n`
  return [
    `// ${SPEC}/\n`,
    rootItems.map(skipEach).join("\n"),
    modules,
    root,
    envelopes(protocol),
    SUPPORT,
  ].join("\n")
}

// https://w3c.github.io/webdriver-bidi/#protocol — the message envelopes: `result:|params:` carry one command's or event's own types, so the structs are generic where the CDDL unions every module's result or event
function envelopes(protocol: BidiProtocol): string {
  const success = envelopeTag(protocol, "CommandResponse", ["type", "id", "result"], ["Extensible"], "success")
  const error = envelopeTag(
    protocol,
    "ErrorResponse",
    ["type", "id", "error", "message", "stacktrace"],
    ["Extensible"],
    "error",
  )
  const event = envelopeTag(protocol, "Event", ["type"], ["EventData", "Extensible"], "event")
  const tag = (name: string, variant: string, literal: string): string =>
    `#[rustfmt::skip]\n/// <${SPEC}/#protocol> — \`${name}.type\`\n#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Deserialize, serde::Serialize)]\npub enum ${name}Type {\n    #[serde(rename = ${rustString(literal)})]\n    ${variant},\n}\n\n#[rustfmt::skip]\nimpl ${name}Type {\n    #[must_use]\n    pub fn as_str(self) -> &'static str {\n        match self {\n            Self::${variant} => ${rustString(literal)},\n        }\n    }\n}\n`
  return [
    `#[rustfmt::skip]\n/// <${SPEC}/#protocol> — \`CommandResponse\`\n#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]\npub struct CommandResponse<R> {\n    #[serde(rename = "type")]\n    pub r#type: CommandResponseType,\n    pub id: JsUint,\n    pub result: R,\n    #[serde(flatten)]\n    pub extensible: serde_json::Map<String, serde_json::Value>,\n}\n`,
    tag("CommandResponse", "Success", success),
    `#[rustfmt::skip]\n/// <${SPEC}/#protocol> — \`ErrorResponse\`\n#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]\npub struct ErrorResponse {\n    #[serde(rename = "type")]\n    pub r#type: ErrorResponseType,\n    #[serde(deserialize_with = "crate::required")]\n    pub id: Nullable<JsUint>,\n    pub error: ErrorCode,\n    pub message: String,\n    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::present")]\n    pub stacktrace: Option<String>,\n    #[serde(flatten)]\n    pub extensible: serde_json::Map<String, serde_json::Value>,\n}\n`,
    tag("ErrorResponse", "Error", error),
    `#[rustfmt::skip]\n/// <${SPEC}/#protocol> — \`Event\`\n#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]\npub struct Event<P> {\n    #[serde(rename = "type")]\n    pub r#type: EventType,\n    pub method: String,\n    pub params: P,\n    #[serde(flatten)]\n    pub extensible: serde_json::Map<String, serde_json::Value>,\n}\n`,
    tag("Event", "Event", event),
  ].join("\n")
}

function envelopeTag(
  protocol: BidiProtocol,
  definition: string,
  fields: ReadonlyArray<string>,
  spreads: ReadonlyArray<string>,
  literal: string,
): string {
  const found = protocol.byName.get(definition)
  if (found === undefined) throw new Error(`unresolved CDDL reference ${definition}`)
  if (found.type.kind !== "group" || found.type.variants.length !== 1) {
    throw new Error(`${definition} must be a single map for the envelope types`)
  }
  const entries = found.type.variants[0]?.entries ?? []
  const names: string[] = []
  for (const entry of entries) {
    if (entry.kind === "field") {
      names.push(entry.name)
      continue
    }
    if (entry.kind !== "spread" || entry.type.kind !== "reference" || !spreads.includes(entry.type.name)) {
      throw new Error(`${definition} has an unexpected entry for the envelope types`)
    }
  }
  if (names.join(",") !== fields.join(",")) {
    throw new Error(`${definition} fields ${names.join(", ")} do not match the envelope types`)
  }
  const tag = entries.find((entry) => entry.kind === "field" && entry.name === "type")
  if (tag === undefined || tag.kind !== "field" || tag.type.kind !== "literal" || tag.type.value !== literal) {
    throw new Error(`${definition}.type must be ${JSON.stringify(literal)} for the envelope types`)
  }
  return literal
}

function skipEach(text: string): string {
  return `#[rustfmt::skip]\n${text.replaceAll(/^impl([ <])/gm, "#[rustfmt::skip]\nimpl$1")}`
}

function indent(text: string): string {
  return text
    .split("\n")
    .map((line) => (line === "" ? "" : `    ${line}`))
    .join("\n")
}

const SUPPORT = `/// <https://w3c.github.io/webdriver-bidi/#commands>
pub trait Method {
    const NAME: &'static str;
    type Params: serde::de::DeserializeOwned;
    type Result: serde::Serialize;
}

/// <https://w3c.github.io/webdriver-bidi/#events>
pub trait EventMethod {
    const METHOD: &'static str;
    type Params: serde::Serialize;
}

/// <https://w3c.github.io/webdriver-bidi/#handle-an-incoming-message>
#[derive(Debug)]
pub enum CommandError {
    UnknownCommand,
    InvalidParams(serde_json::Error),
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-2.2.2> — \`T / null\`: a present null, distinct from a missing field
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Nullable<T> {
    Null,
    Value(T),
}

impl<T: serde::Serialize> serde::Serialize for Nullable<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Null => serializer.serialize_none(),
            Self::Value(value) => value.serialize(serializer),
        }
    }
}

impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Nullable<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Option::<T>::deserialize(deserializer)? {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-3.2> — \`[+T]\`: one or more
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize)]
#[serde(transparent)]
pub struct NonEmpty<T>(Vec<T>);

impl<T> NonEmpty<T> {
    #[must_use]
    pub fn new(items: Vec<T>) -> Option<Self> {
        if items.is_empty() {
            None
        } else {
            Some(Self(items))
        }
    }

    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.0
    }

    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.0
    }
}

impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for NonEmpty<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let items = Vec::<T>::deserialize(deserializer)?;
        Self::new(items).ok_or_else(|| serde::de::Error::invalid_length(0, &"at least one element"))
    }
}

/// <https://w3c.github.io/webdriver-bidi/#transport>
/// <https://tc39.es/ecma262/#sec-numeric-types-number-tostring> — an integral Number serializes without a fraction, as JSON.stringify writes it
pub fn to_json<T: serde::Serialize>(value: &T) -> serde_json::Result<String> {
    let mut out = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, JsNumberFormatter);
    value.serialize(&mut serializer)?;
    String::from_utf8(out).map_err(<serde_json::Error as serde::ser::Error>::custom)
}

struct JsNumberFormatter;

impl serde_json::ser::Formatter for JsNumberFormatter {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "an f64 with no fraction and a magnitude below 2^53 is an exact integer"
    )]
    fn write_f64<W: ?Sized + std::io::Write>(
        &mut self,
        writer: &mut W,
        value: f64,
    ) -> std::io::Result<()> {
        if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
            serde_json::ser::CompactFormatter.write_i64(writer, value as i64)
        } else {
            serde_json::ser::CompactFormatter.write_f64(writer, value)
        }
    }
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-3.2> — an optional field that is present must match its type, so null only where the type allows null
fn present<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-2.2.2> — a required \`T / null\` field must be present, even when its value is null
fn required<'de, D: serde::Deserializer<'de>, T: serde::Deserialize<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    T::deserialize(deserializer)
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-3.5.1> — a CDDL map matches a JSON object, never an array
struct MapOnly<D>(D);

impl<'de, D: serde::Deserializer<'de>> serde::Deserializer<'de> for MapOnly<D> {
    type Error = D::Error;

    fn deserialize_any<V: serde::de::Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.0.deserialize_any(visitor)
    }

    fn deserialize_struct<V: serde::de::Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, D::Error> {
        self.0.deserialize_map(visitor)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit
        unit_struct newtype_struct seq tuple tuple_struct map enum identifier ignored_any
    }
}

/// <https://www.rfc-editor.org/rfc/rfc8610#section-3.8.1> — an integer range matches a JSON number with no fraction, as Chromium and Firefox read \`640.0\`
fn integer<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<i128, D::Error> {
    struct Integer;

    impl serde::de::Visitor<'_> for Integer {
        type Value = i128;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            formatter.write_str("an integer")
        }

        fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<i128, E> {
            Ok(i128::from(value))
        }

        fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<i128, E> {
            Ok(i128::from(value))
        }

        #[expect(
            clippy::cast_possible_truncation,
            reason = "an f64 with no fraction and a magnitude below 2^53 is an exact integer"
        )]
        fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<i128, E> {
            if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
                Ok(value as i128)
            } else {
                Err(E::invalid_type(serde::de::Unexpected::Float(value), &self))
            }
        }
    }

    deserializer.deserialize_any(Integer)
}
`
