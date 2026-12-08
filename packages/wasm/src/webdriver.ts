import type {
  WebDriverCoreAdapter,
  WebDriverHttpResult,
  WebDriverOutbound,
} from "./protocol.js";
import { BrowserDisposedError, resourceDispose } from "./types.js";
import type {
  RawWebDriverCore,
  WebDriverClassicResult,
  WebDriverCoreOutbound,
} from "./types.js";

export interface WebDriverAdapterHost {
  onWake(listener: () => void): () => void;
}

export class WebDriverCore {
  readonly raw: RawWebDriverCore;
  #disposed = false;

  constructor(raw: RawWebDriverCore) {
    this.raw = raw;
  }

  handleClassic(
    method: string,
    path: string,
    body: string,
  ): WebDriverClassicResult {
    this.#assertLive();
    const result = this.raw.handleClassic(method, path, body);
    if (result.tag === "immediate") {
      return {
        tag: "immediate",
        status: result.val.status,
        body: result.val.body,
      };
    }
    return { tag: "pending", id: result.val };
  }

  hasSession(sessionId: string): boolean {
    this.#assertLive();
    return this.raw.hasSession(sessionId);
  }

  openBidi(sessionId?: string): bigint {
    this.#assertLive();
    return this.raw.openBidi(sessionId);
  }

  closeBidi(connectionId: bigint): void {
    this.#assertLive();
    this.raw.closeBidi(connectionId);
  }

  handleBidi(connectionId: bigint, text: string): void {
    this.#assertLive();
    this.raw.handleBidi(connectionId, text);
  }

  takeOutbound(): WebDriverCoreOutbound[] {
    this.#assertLive();
    const messages: WebDriverCoreOutbound[] = [];
    for (const message of this.raw.takeOutbound()) {
      switch (message.tag) {
        case "http": {
          const [requestId, status, body] = message.val;
          messages.push({ tag: "http", requestId, status, body });
          break;
        }
        case "bidi": {
          const [connectionId, text] = message.val;
          messages.push({ tag: "bidi", connectionId, text });
          break;
        }
        case "bidi-close":
          messages.push({ tag: "bidi-close", connectionId: message.val });
          break;
      }
    }
    return messages;
  }

  shutdownRequested(): boolean {
    this.#assertLive();
    return this.raw.shutdownRequested();
  }

  nextDeadline(): bigint | null {
    this.#assertLive();
    return this.raw.nextDeadline() ?? null;
  }

  step(): bigint | null {
    this.#assertLive();
    return this.raw.step() ?? null;
  }

  dispose(): void {
    if (this.#disposed) return;
    this.#disposed = true;
    this.raw[resourceDispose]?.();
  }

  isDisposed(): boolean {
    return this.#disposed;
  }

  [Symbol.dispose](): void {
    this.dispose();
  }

  #assertLive(): void {
    if (this.#disposed) throw new BrowserDisposedError("WebDriverCore");
  }
}

export class WebDriverAdapter implements WebDriverCoreAdapter {
  readonly #core: WebDriverCore;
  readonly #host: WebDriverAdapterHost;
  #disposed = false;

  constructor(raw: RawWebDriverCore, host: WebDriverAdapterHost) {
    this.#core = new WebDriverCore(raw);
    this.#host = host;
  }

  handleHttp(method: string, path: string, body: string): WebDriverHttpResult {
    const result = this.#core.handleClassic(method, path, body);
    if (result.tag === "immediate") {
      return {
        tag: "reply",
        status: result.status,
        body: JSON.parse(result.body),
      };
    }
    return { tag: "pending", requestId: String(result.id) };
  }

  handleBidi(connectionId: string, text: string): void {
    this.#core.handleBidi(BigInt(connectionId), text);
  }

  openBidi(initialSession?: string): string {
    return String(this.#core.openBidi(initialSession));
  }

  closeBidi(connectionId: string): void {
    this.#core.closeBidi(BigInt(connectionId));
  }

  hasSession(sessionId: string): boolean {
    return this.#core.hasSession(sessionId);
  }

  shutdownRequested(): boolean {
    return this.#core.shutdownRequested();
  }

  takeOutbound(): readonly WebDriverOutbound[] {
    const messages: WebDriverOutbound[] = [];
    for (const message of this.#core.takeOutbound()) {
      switch (message.tag) {
        case "http":
          messages.push({
            tag: "http",
            requestId: String(message.requestId),
            status: message.status,
            body: JSON.parse(message.body),
          });
          break;
        case "bidi":
          messages.push({
            tag: "bidi",
            connectionId: String(message.connectionId),
            text: message.text,
          });
          break;
        case "bidi-close":
          messages.push({
            tag: "bidi-close",
            connectionId: String(message.connectionId),
          });
          break;
      }
    }
    return messages;
  }

  nextDeadline(): number | null {
    const value = this.#core.nextDeadline();
    if (value === null) return null;
    const milliseconds = Number(value);
    return Number.isFinite(milliseconds) ? milliseconds : null;
  }

  step(): void {
    this.#core.step();
  }

  onWake(listener: () => void): () => void {
    return this.#host.onWake(listener);
  }

  dispose(): void {
    if (this.#disposed) return;
    this.#disposed = true;
    this.#core.dispose();
  }
}
