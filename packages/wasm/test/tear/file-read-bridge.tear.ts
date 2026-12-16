import { assert, choice, expect, host, test, type Choice } from "@anomaly/tear/mbt";

import { HostBridge } from "../../src/host-bridge.js";
import type {
  ExtensionReadOutcome,
  FileReadOutcome,
} from "../../src/types.js";
import { asReply, RecordingEngine, type Reply } from "./shared.js";

const OK_FILES: FileReadOutcome = {
  tag: "ok",
  val: [["a.txt", new Uint8Array([1])]],
};
const ERR_FILES: FileReadOutcome = {
  tag: "err",
  val: { tag: "not-found", val: "a.txt" },
};
const OK_EXTENSION: ExtensionReadOutcome = {
  tag: "ok",
  val: { files: [["manifest.json", new Uint8Array([2])]], rootPathForId: "/ext" },
};
const ERR_EXTENSION: ExtensionReadOutcome = {
  tag: "err",
  val: { tag: "failed", val: "boom" },
};

type Delivery =
  | { kind: "files"; id: number; tag: "ok" | "err" }
  | { kind: "extension"; id: number; tag: "ok" | "err" };

class ReadRecordingEngine extends RecordingEngine {
  readonly deliveries: Delivery[] = [];

  override completeFileRead(id: bigint, outcome: FileReadOutcome): boolean {
    this.deliveries.push({ kind: "files", id: Number(id), tag: outcome.tag });
    return true;
  }

  override completeExtensionRead(
    id: bigint,
    outcome: ExtensionReadOutcome,
  ): boolean {
    this.deliveries.push({ kind: "extension", id: Number(id), tag: outcome.tag });
    return true;
  }
}

interface Exchange {
  resolved: boolean;
  resolve(tag: "ok" | "err"): void;
  reject(error: Error): void;
}

interface BridgeApp {
  readonly bridge: HostBridge;
  readonly engine: ReadRecordingEngine;
  readonly exchanges: Map<number, Exchange>;
  readonly wakes: number[];
  readonly errors: unknown[];
}

function openBridge(): BridgeApp {
  const engine = new ReadRecordingEngine();
  const exchanges = new Map<number, Exchange>();
  const wakes: number[] = [];
  const errors: unknown[] = [];
  const bridge = new HostBridge({
    webSocket: () => {
      throw new Error("the tear read model starts no websockets");
    },
    exchange: () =>
      Promise.reject(new Error("the tear read model starts no fetches")),
    cancelExchange: () => undefined,
    readFiles: (id) =>
      new Promise<FileReadOutcome>((resolve, reject) => {
        exchanges.set(Number(id), {
          resolved: false,
          resolve: (tag) => {
            const entry = exchanges.get(Number(id));
            if (entry === undefined || entry.resolved) return;
            entry.resolved = true;
            resolve(tag === "ok" ? OK_FILES : ERR_FILES);
          },
          reject: (error) => {
            const entry = exchanges.get(Number(id));
            if (entry === undefined || entry.resolved) return;
            entry.resolved = true;
            reject(error);
          },
        });
      }),
    readExtension: (id) =>
      new Promise<ExtensionReadOutcome>((resolve, reject) => {
        exchanges.set(Number(id), {
          resolved: false,
          resolve: (tag) => {
            const entry = exchanges.get(Number(id));
            if (entry === undefined || entry.resolved) return;
            entry.resolved = true;
            resolve(tag === "ok" ? OK_EXTENSION : ERR_EXTENSION);
          },
          reject: (error) => {
            const entry = exchanges.get(Number(id));
            if (entry === undefined || entry.resolved) return;
            entry.resolved = true;
            reject(error);
          },
        });
      }),
    onLoopWake: () => {
      wakes.push(0);
    },
    onWake: () => {
      throw new Error("a file read wakes no owner");
    },
    onError: (error) => {
      errors.push(error);
    },
  });
  bridge.bind(engine);
  return { bridge, engine, exchanges, wakes, errors };
}

type Kind = "files" | "extension";

type ChoiceAct =
  | { op: "start"; kind: Kind }
  | { op: "settle"; id: number; tag: "ok" | "err" }
  | { op: "reject"; id: number };

type Act =
  | { op: "start"; id: number; kind: Kind }
  | { op: "settle"; id: number; tag: "ok" | "err" }
  | { op: "reject"; id: number };

interface ReadRecord {
  kind: Kind;
  phase: "pending" | "resolved" | "rejected";
  tag: "ok" | "err";
}

interface State {
  nextId: number;
  reads: Record<string, ReadRecord>;
}

const bridge = host<
  BridgeApp,
  Act,
  Reply,
  { deliveries: Delivery[]; wakes: number; errors: number }
>({
  open: () => openBridge(),
  act: (app, action) => {
    switch (action.op) {
      case "start": {
        const accepted =
          action.kind === "files"
            ? app.bridge.readFiles(BigInt(action.id), ["a.txt"])
            : app.bridge.readExtensionDirectory(BigInt(action.id), "/ext");
        return { accepted };
      }
      case "settle": {
        const exchange = app.exchanges.get(action.id);
        if (exchange === undefined || exchange.resolved) return { accepted: false };
        exchange.resolve(action.tag);
        return { accepted: true };
      }
      case "reject": {
        const exchange = app.exchanges.get(action.id);
        if (exchange === undefined || exchange.resolved) return { accepted: false };
        exchange.reject(new Error("the model rejected the read"));
        return { accepted: true };
      }
    }
  },
  observe: (app) => ({
    deliveries: app.engine.deliveries.map((entry) => ({ ...entry })),
    wakes: app.wakes.length,
    errors: app.errors.length,
  }),
});

export default test<ChoiceAct, State, { bridge: typeof bridge }>({
  id: "wasm-read-bridge",
  description:
    "HostBridge settles every started file or extension read exactly once under its own kind, frees the id on settle or rejection, wakes the loop per delivery, and reports each rejection without delivering it",
  maxSteps: 12,
  concurrency: 2,
  hosts: { bridge },
  state: () => ({ nextId: 1, reads: {} }),
  choices(w): Choice<ChoiceAct>[] {
    const out: Choice<ChoiceAct>[] = [
      choice<ChoiceAct>({ op: "start", kind: "files" }, 3),
      choice<ChoiceAct>({ op: "start", kind: "extension" }, 3),
    ];
    for (const [key, record] of Object.entries(w.state.reads)) {
      if (record.phase !== "pending") continue;
      const id = Number(key);
      out.push(
        choice<ChoiceAct>({ op: "settle", id, tag: "ok" }, 3),
        choice<ChoiceAct>({ op: "settle", id, tag: "err" }, 1),
        choice<ChoiceAct>({ op: "reject", id }, 1),
      );
    }
    return out;
  },
  act(w, action) {
    const record =
      action.op === "start"
        ? undefined
        : w.state.reads[String(action.id)];
    if (action.op === "start") {
      const id = w.state.nextId;
      w.state.nextId = id + 1;
      w.state.reads[String(id)] = {
        kind: action.kind,
        phase: "pending",
        tag: "ok",
      };
      w.hosts.bridge.send({ op: "start", id, kind: action.kind });
      return;
    }
    assert(record !== undefined, "known-read", `no read ${action.id}`);
    if (record.phase === "pending") {
      if (action.op === "reject") {
        record.phase = "rejected";
      } else {
        record.phase = "resolved";
        record.tag = action.tag;
      }
    }
    w.hosts.bridge.send(action);
  },
  reply(w, sent, value) {
    const reply = asReply(value);
    if (sent.action.op === "start") {
      assert(reply.accepted, "start-accepted", "the bridge refused a fresh read");
    }
  },
  check(w) {
    const app = w.apps.bridge;
    const reads = w.state.reads;
    let rejected = 0;
    for (const [key, record] of Object.entries(reads)) {
      const id = Number(key);
      const deliveries = app.engine.deliveries.filter(
        (entry) => entry.id === id,
      );
      if (record.phase === "resolved") {
        expect(deliveries.length, `settled-once-${id}`).toEqual(1);
        expect(deliveries[0]?.kind, `kind-${id}`).toEqual(record.kind);
        expect(deliveries[0]?.tag, `tag-${id}`).toEqual(record.tag);
      } else {
        expect(deliveries.length, `unsettled-silent-${id}`).toEqual(0);
      }
      if (record.phase === "rejected") rejected += 1;
    }
    expect(app.wakes.length, "wake-per-delivery").toEqual(
      app.engine.deliveries.length,
    );
    expect(app.errors.length, "error-per-rejection").toEqual(rejected);
  },
});
