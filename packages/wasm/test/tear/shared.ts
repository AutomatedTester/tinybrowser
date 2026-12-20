import type {
  FetchOutcome,
  RawBrowser,
  RawCdpSession,
  RawExtensionAction,
  RawExtensionGrant,
  RawExtensionSource,
  RawInstalledExtension,
  RawUserContext,
  RawUserContextOptions,
  RawWebDriverCore,
  WebsocketMessage,
  WebsocketOutcome,
} from "../../src/types.js";

export class RecordingEngine implements RawBrowser {
  createUserContext(_options: RawUserContextOptions): RawUserContext {
    throw new Error("the tear model does not create user contexts");
  }

  userContextIds(): string[] {
    return [];
  }

  bindUserContext(_id: string): RawUserContext {
    throw new Error("the tear model does not bind user contexts");
  }

  createCdpSession(_targetTab?: bigint): RawCdpSession {
    throw new Error("the tear model does not create CDP sessions");
  }

  createWebdriverCore(_wsBaseUrl?: string): RawWebDriverCore {
    throw new Error("the tear model does not create WebDriver cores");
  }

  installExtension(
    _source: RawExtensionSource,
    _grant: RawExtensionGrant,
  ): string {
    throw new Error("the tear model does not install extensions");
  }

  uninstallExtension(_id: string): void {
    throw new Error("the tear model does not uninstall extensions");
  }

  extensions(): RawInstalledExtension[] {
    return [];
  }

  extensionActionView(_id: string, _tab?: bigint): RawExtensionAction {
    throw new Error("the tear model does not read extension actions");
  }

  registerFont(_data: Uint8Array): number {
    throw new Error("the tear model does not register fonts");
  }

  completeFetch(_id: bigint, _outcome: FetchOutcome): boolean {
    throw new Error("the tear model does not fetch");
  }

  completeFileRead(_id: bigint, _outcome: unknown): boolean {
    throw new Error("the tear model does not read files");
  }

  completeExtensionRead(_id: bigint, _outcome: unknown): boolean {
    throw new Error("the tear model does not read an extension");
  }

  completeWebsocket(_id: bigint, _outcome: WebsocketOutcome): boolean {
    throw new Error("the tear model does not open websockets");
  }

  receiveWebsocket(_id: bigint, _message: WebsocketMessage): boolean {
    throw new Error("the tear model does not open websockets");
  }

  closedWebsocket(
    _id: bigint,
    _clean: boolean,
    _code: number,
    _reason: string,
  ): boolean {
    throw new Error("the tear model does not open websockets");
  }

  step(): bigint | undefined {
    throw new Error("the tear model drives no engine step");
  }

  cdpJsonVersion(_wsHost: string): string {
    throw new Error("the tear model exposes no CDP");
  }

  cdpJsonList(_wsHost: string): string {
    throw new Error("the tear model exposes no CDP");
  }

  cdpJsonProtocol(): string {
    throw new Error("the tear model exposes no CDP");
  }
}

export interface Reply {
  accepted: boolean;
}

export function asReply(value: unknown): Reply {
  if (typeof value !== "object" || value === null) {
    throw new Error("the tear host returned no reply");
  }
  const accepted: unknown = Reflect.get(value, "accepted");
  if (typeof accepted !== "boolean") {
    throw new Error("the tear host replied without accepted");
  }
  return { accepted };
}
