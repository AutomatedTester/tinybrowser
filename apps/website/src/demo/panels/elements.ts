import type { NodeHandle, NodeState } from "@tinybrowser/wasm"

export const MAX_ELEMENTS = 3000
export const MAX_ATTRIBUTES = 40
const MAX_ATTRIBUTE_VALUE = 200
const MAX_TEXT = 120

export interface RawSnapshotNode {
  tag: string
  attrs: Array<[string, string]>
  attrCount: number
  parentIndex: number
  childCount: number
  siblingIndex: number
  text: string
}

export interface RawSnapshot {
  total: number
  truncated: boolean
  nodes: Array<RawSnapshotNode>
}

export interface SnapshotNode {
  index: number
  tag: string
  attrs: Array<[string, string]>
  attrCount: number
  parentIndex: number
  childCount: number
  siblingIndex: number
  depth: number
  key: string
  text: string
  handle: NodeHandle
}

export interface DomSnapshot {
  nodes: Array<SnapshotNode>
  byKey: Map<string, SnapshotNode>
  byHandle: Map<string, SnapshotNode>
  childIndices: Array<Array<number>>
  rootIndices: Array<number>
  total: number
  truncated: boolean
}

export interface TreeRow {
  node: SnapshotNode
  hasChildren: boolean
  expanded: boolean
}

export interface NodeFlag {
  name: string
  value: boolean
}

export function snapshotExpression(maxElements: number): string {
  return `(() => {
  const all = document.querySelectorAll("*");
  const indexOfNode = new Map();
  for (let i = 0; i < all.length; i += 1) indexOfNode.set(all[i], i);
  const limit = Math.min(all.length, ${maxElements});
  const nodes = [];
  for (let i = 0; i < limit; i += 1) {
    const el = all[i];
    const attrs = [];
    const attrCount = el.attributes.length;
    for (let j = 0; j < attrCount && j < ${MAX_ATTRIBUTES}; j += 1) {
      const attribute = el.attributes[j];
      attrs.push([attribute.name, String(attribute.value).slice(0, ${MAX_ATTRIBUTE_VALUE})]);
    }
    let text = "";
    for (const child of el.childNodes) {
      if (child.nodeType === 3) text += child.nodeValue || "";
    }
    text = text.replace(/\\s+/g, " ").trim().slice(0, ${MAX_TEXT});
    const parent = el.parentElement;
    let siblingIndex = 1;
    if (parent) {
      for (let s = 0; s < parent.children.length; s += 1) {
        if (parent.children[s] === el) {
          siblingIndex = s + 1;
          break;
        }
      }
    }
    nodes.push({
      tag: el.tagName.toLowerCase(),
      attrs,
      attrCount,
      parentIndex: parent ? (indexOfNode.get(parent) ?? -1) : -1,
      childCount: el.children.length,
      siblingIndex,
      text
    });
  }
  return JSON.stringify({ total: all.length, truncated: all.length > limit, nodes });
})()`
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
}

function requireString(value: unknown): string {
  if (typeof value !== "string") throw new Error("snapshot field is not a string")
  return value
}

function requireInteger(value: unknown): number {
  if (typeof value !== "number" || !Number.isInteger(value)) {
    throw new Error("snapshot field is not an integer")
  }
  return value
}

function requireAttributes(value: unknown): Array<[string, string]> {
  if (!Array.isArray(value)) throw new Error("snapshot attributes are not an array")
  const attrs: Array<[string, string]> = []
  for (const entry of value) {
    if (!Array.isArray(entry) || entry.length !== 2) {
      throw new Error("snapshot attribute is not a pair")
    }
    const [name, attributeValue] = entry
    attrs.push([requireString(name), requireString(attributeValue)])
  }
  return attrs
}

function parseRawNode(value: unknown): RawSnapshotNode {
  if (!isRecord(value)) throw new Error("snapshot node is not an object")
  return {
    tag: requireString(value.tag),
    attrs: requireAttributes(value.attrs),
    attrCount: requireInteger(value.attrCount),
    parentIndex: requireInteger(value.parentIndex),
    childCount: requireInteger(value.childCount),
    siblingIndex: requireInteger(value.siblingIndex),
    text: requireString(value.text),
  }
}

export function parseSnapshot(raw: string): RawSnapshot {
  const value: unknown = JSON.parse(raw)
  if (!isRecord(value) || !Array.isArray(value.nodes)) {
    throw new Error("snapshot payload is malformed")
  }
  return {
    total: requireInteger(value.total),
    truncated: value.truncated === true,
    nodes: value.nodes.map(parseRawNode),
  }
}

export function nodeHandleKey(handle: NodeHandle): string {
  return `${handle.frame.toString()}:${handle.node.toString()}:${handle.documentGeneration.toString()}`
}

export function buildSnapshot(raw: RawSnapshot, handles: Array<NodeHandle>): DomSnapshot {
  const limit = Math.min(raw.nodes.length, handles.length)
  const nodes: Array<SnapshotNode> = []
  const byKey = new Map<string, SnapshotNode>()
  const byHandle = new Map<string, SnapshotNode>()
  const childIndices: Array<Array<number>> = []
  const rootIndices: Array<number> = []

  for (let index = 0; index < limit; index += 1) {
    const source = raw.nodes[index]
    const handle = handles[index]
    if (source === undefined || handle === undefined) continue
    const parent =
      source.parentIndex >= 0 && source.parentIndex < nodes.length
        ? nodes[source.parentIndex]
        : undefined
    const depth = parent === undefined ? 0 : parent.depth + 1
    const key =
      parent === undefined ? source.tag : `${parent.key}/${source.tag}[${source.siblingIndex}]`
    const node: SnapshotNode = {
      index,
      tag: source.tag,
      attrs: source.attrs,
      attrCount: source.attrCount,
      parentIndex: parent === undefined ? -1 : parent.index,
      childCount: source.childCount,
      siblingIndex: source.siblingIndex,
      depth,
      key,
      text: source.text,
      handle,
    }
    nodes.push(node)
    byKey.set(key, node)
    byHandle.set(nodeHandleKey(handle), node)
    childIndices.push([])
    if (parent === undefined) rootIndices.push(index)
    else childIndices[parent.index]?.push(index)
  }

  return {
    nodes,
    byKey,
    byHandle,
    childIndices,
    rootIndices,
    total: raw.total,
    truncated: raw.truncated || limit < raw.nodes.length,
  }
}

export function visibleRows(snapshot: DomSnapshot, expanded: ReadonlySet<string>): Array<TreeRow> {
  const rows: Array<TreeRow> = []
  const walk = (index: number): void => {
    const node = snapshot.nodes[index]
    if (node === undefined) return
    const hasChildren = node.childCount > 0
    const isExpanded = hasChildren && expanded.has(node.key)
    rows.push({ node, hasChildren, expanded: isExpanded })
    if (!isExpanded) return
    for (const child of snapshot.childIndices[index] ?? []) walk(child)
  }
  for (const root of snapshot.rootIndices) walk(root)
  return rows
}

export function ancestorChain(snapshot: DomSnapshot, key: string): Array<SnapshotNode> {
  const chain: Array<SnapshotNode> = []
  let current = snapshot.byKey.get(key)
  let guard = 0
  while (current !== undefined && guard < 2048) {
    chain.unshift(current)
    current = current.parentIndex >= 0 ? snapshot.nodes[current.parentIndex] : undefined
    guard += 1
  }
  return chain
}

export function shortLabel(node: SnapshotNode): string {
  const id = attributeValue(node, "id")
  const className = attributeValue(node, "class")
  let label = node.tag
  if (id !== undefined && id.length > 0) label += `#${id}`
  if (className !== undefined) {
    const first = className.trim().split(/\s+/).slice(0, 2).join(".")
    if (first.length > 0) label += `.${first}`
  }
  return label
}

export function attributeValue(node: SnapshotNode, name: string): string | undefined {
  return node.attrs.find(([attributeName]) => attributeName === name)?.[1]
}

export function clipAttributeValue(value: string): string {
  return value.length > 80 ? `${value.slice(0, 79)}…` : value
}

function escapeIdentifier(value: string): string {
  let escaped = value.replace(/([^\w-])/g, "\\$1")
  if (/^\d/.test(escaped)) escaped = `\\3${escaped.charAt(0)} ${escaped.slice(1)}`
  return escaped
}

export function selectorFor(snapshot: DomSnapshot, node: SnapshotNode): string {
  const parts: Array<string> = []
  let current: SnapshotNode | undefined = node
  let guard = 0
  while (current !== undefined && guard < 2048) {
    const id = attributeValue(current, "id")
    if (id !== undefined && id.length > 0) {
      parts.unshift(`#${escapeIdentifier(id)}`)
      break
    }
    parts.unshift(
      current.parentIndex < 0 ? current.tag : `${current.tag}:nth-child(${current.siblingIndex})`,
    )
    current = current.parentIndex >= 0 ? snapshot.nodes[current.parentIndex] : undefined
    guard += 1
  }
  return parts.join(" > ")
}

export function styleExpression(selector: string): string {
  return `(() => {
  const el = document.querySelector(${JSON.stringify(selector)});
  if (!el) return "";
  const style = getComputedStyle(el);
  const rows = [
    ["display", style.display],
    ["position", style.position],
    ["font-family", style.fontFamily],
    ["font-size", style.fontSize],
    ["font-weight", style.fontWeight],
    ["line-height", style.lineHeight],
    ["color", style.color],
    ["background-color", style.backgroundColor],
    ["margin", style.margin],
    ["padding", style.padding]
  ];
  return JSON.stringify(rows);
})()`
}

export function parseStyleRows(raw: string): Array<[string, string]> {
  if (raw.length === 0) return []
  const value: unknown = JSON.parse(raw)
  if (!Array.isArray(value)) throw new Error("computed style payload is malformed")
  const rows: Array<[string, string]> = []
  for (const entry of value) {
    if (!Array.isArray(entry) || entry.length !== 2) {
      throw new Error("computed style row is not a pair")
    }
    const [name, rowValue] = entry
    rows.push([requireString(name), requireString(rowValue)])
  }
  return rows
}

export function stateFlags(state: NodeState): Array<NodeFlag> {
  const flags: Array<NodeFlag> = [
    { name: "visible", value: state.visible },
    { name: "enabled", value: state.enabled },
    { name: "editable", value: state.editable },
    { name: "focusable", value: state.focusable },
    { name: "focused", value: state.focused },
    { name: "connected", value: state.connected },
    { name: "in shadow tree", value: state.inShadowTree },
    { name: "shadow host", value: state.hasShadowRoot },
    { name: "invalid", value: state.invalid },
  ]
  if (state.checked !== undefined) flags.push({ name: "checked", value: state.checked })
  if (state.selected !== undefined) flags.push({ name: "selected", value: state.selected })
  if (state.indeterminate !== undefined) {
    flags.push({ name: "indeterminate", value: state.indeterminate })
  }
  return flags
}

export function describeError(error: unknown): string {
  if (typeof error === "object" && error !== null) {
    const payload = Reflect.get(error, "payload")
    if (payload !== undefined && payload !== null) return String(payload)
  }
  if (error instanceof Error) return error.message
  return String(error)
}
