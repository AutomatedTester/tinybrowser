# tinybrowser

A headless browser for AI agents in one small Rust binary.

- Homepage: <https://tinybrowser.ericc.ch>
- Live Wasm demo: <https://tinybrowser.ericc.ch/demo>
- WPT conformance: <https://tinybrowser.ericc.ch/wpt>

It is still experimental. Some Web APIs are missing, JavaScript runs on
QuickJS-ng with no JIT, there is no out-of-process iframe isolation yet, and
rendering is headless one-shot PNG only. The
[WPT page](https://tinybrowser.ericc.ch/wpt) is the honest scoreboard.

## Install

macOS and Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/tinybrowser-dev/tinybrowser/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/tinybrowser-dev/tinybrowser/main/install.ps1 | iex
```

npm CLI launcher:

```sh
npx tinybrowser --help
npm install -g tinybrowser
```

The launcher downloads the release binary for your platform on first run,
verifies its SHA-256, caches it, and then runs it. Platforms, cache paths, and
`TINYBROWSER_*` overrides are in [packages/cli/README.md](packages/cli/README.md).

JavaScript / TypeScript (WebAssembly):

```sh
npm install @tinybrowser/wasm
# or
bun add @tinybrowser/wasm
```

See [packages/wasm/README.md](packages/wasm/README.md).

Or download an archive directly from [GitHub Releases](https://github.com/tinybrowser-dev/tinybrowser/releases).

## Usage

`tinybrowser` runs a profile-locked loopback daemon that serves **Chrome
DevTools Protocol (CDP)** and **W3C WebDriver** on the same port.

```sh
# Start the daemon in the background and wait until it is ready.
# Prints the endpoint as JSON on stdout:
tinybrowser daemon start
# -> {"profile":"default","pid":12345,"host":"127.0.0.1","port":41234,"url":"http://127.0.0.1:41234"}

# Use a named profile or a fixed port:
tinybrowser daemon start --profile agent
tinybrowser daemon start --port 4444

# Inspect or stop it:
tinybrowser daemon status
tinybrowser daemon stop

# Run in the foreground (Docker, systemd, supervisors):
tinybrowser daemon serve --port 4444
```

Connect from Playwright over CDP:

```js
import { chromium } from "playwright-core";

const browser = await chromium.connectOverCDP("http://127.0.0.1:41234");
const page = browser.contexts()[0].pages()[0];
await page.goto("https://example.com");
console.log(await page.title());
await page.screenshot({ path: "example.png" });
```

Or point any W3C WebDriver Classic client at `http://127.0.0.1:<port>`
(`GET /status`, `POST /session`). BiDi clients use the WebSocket endpoints
`WS /session` for a standalone session or `WS /session/<id>` to attach to an
existing Classic session.

For Node, Workers, or the browser, the same engine compiles to WebAssembly and
ships as [`@tinybrowser/wasm`](packages/wasm/README.md). The
[live demo](https://tinybrowser.ericc.ch/demo) runs it in your browser. The
official Executor app in [apps/executor](apps/executor) runs the Wasm engine
inside Executor's `workerd` isolate and keeps cookies, storage, and tab history
in SQLite.

Run `tinybrowser --help` for the full command reference.

## Building from source

```sh
git clone --recurse-submodules https://github.com/tinybrowser-dev/tinybrowser
cd tinybrowser
nix develop          # or use rustup; rust-toolchain.toml selects the nightly
cargo build --release
tools/binary-path --release
```

The release profile needs the pinned nightly toolchain (`build-std`,
`force-unwind-tables=no`), so stable `cargo` will not produce the same binary.

`--recurse-submodules` also checks out `third_party/wpt`, which is large and
only needed for the conformance harness. If you are not running WPT, init just
the engine submodules instead:

```sh
git clone https://github.com/tinybrowser-dev/tinybrowser
cd tinybrowser
git submodule update --init third_party/blitz third_party/rquickjs third_party/html5ever
git -C third_party/rquickjs submodule update --init sys/quickjs
```

Read [CONTRIBUTING.md](CONTRIBUTING.md) for the workflow and
[docs/owners.md](docs/owners.md), [docs/priorities.md](docs/priorities.md), and
[docs/adr/](docs/adr/) before changing engine code.

## License & credits

MIT licensed ([LICENSE](LICENSE)). Third-party notices live in [NOTICE](NOTICE) and project acknowledgements in [CREDITS.md](CREDITS.md).
