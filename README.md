# tinybrowser

A headless browser for AI agents in one small Rust binary.

- Homepage: <https://tinybrowser.ericc.ch>
- Live Wasm demo: <https://tinybrowser.ericc.ch/>
- WPT conformance: <https://tinybrowser.ericc.ch/wpt>

## Install

To install on macOS or Linux, run:

```sh
curl -fsSL https://raw.githubusercontent.com/tinybrowser-dev/tinybrowser/main/install.sh | sh
```

To install on Windows, run this in PowerShell:

```powershell
irm https://raw.githubusercontent.com/tinybrowser-dev/tinybrowser/main/install.ps1 | iex
```

To use the npm CLI launcher, run:

```sh
npx tinybrowser --help
npm install -g tinybrowser
```

npm installs the matching native binary for your operating system and CPU as
an optional dependency, so `tinybrowser` runs without a runtime download. When
npm skips optional dependencies or you set `TINYBROWSER_VERSION`, the launcher
downloads the GitHub Release archive and checks its SHA-256 against the
release `sha256sums.txt`. Platforms, packages, cache paths, and
`TINYBROWSER_*` overrides are in
[packages/cli/README.md](packages/cli/README.md).

To use the engine from JavaScript or TypeScript, install the WebAssembly
package:

```sh
npm install @tinybrowser/wasm
# or
bun add @tinybrowser/wasm
```

See [packages/wasm/README.md](packages/wasm/README.md).

To install without a package manager, download an archive from
[GitHub Releases](https://github.com/tinybrowser-dev/tinybrowser/releases).

## Usage

`tinybrowser` runs a profile-locked loopback daemon. The daemon serves the
**Chrome DevTools Protocol (CDP)** and **W3C WebDriver** on the same port.

```sh
# Start the daemon in the background and wait until it is ready.
# It prints the endpoint as JSON on stdout:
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

To connect from Playwright over CDP, pass the printed URL to
`chromium.connectOverCDP`:

```js
import { chromium } from "playwright-core";

const browser = await chromium.connectOverCDP("http://127.0.0.1:41234");
const page = browser.contexts()[0].pages()[0];
await page.goto("https://example.com");
console.log(await page.title());
await page.screenshot({ path: "example.png" });
```

To use a W3C WebDriver Classic client, point it at
`http://127.0.0.1:<port>` and call `GET /status`, then `POST /session`. To
attach a BiDi client, use the WebSocket endpoint `WS /session` for a standalone
session, or `WS /session/<id>` to attach to an existing Classic session.

For Node, Workers, or the browser, the same engine compiles to WebAssembly and
ships as [`@tinybrowser/wasm`](packages/wasm/README.md). The
[live demo](https://tinybrowser.ericc.ch/) runs it in your browser. The
official Executor app in [apps/executor](apps/executor) runs the Wasm engine
inside Executor's `workerd` isolate. It keeps cookies, storage, and tab
history in SQLite.

Run `tinybrowser --help` for the full command reference.

## Building from source

To build from source, run:

```sh
git clone --recurse-submodules https://github.com/tinybrowser-dev/tinybrowser
cd tinybrowser
nix develop          # or use rustup; rust-toolchain.toml selects the nightly
cargo build --release
tools/binary-path --release
```

The release profile needs the pinned nightly toolchain (`build-std`,
`force-unwind-tables=no`), so stable `cargo` will not produce the same binary.

To build the WebAssembly component instead, follow
[packages/wasm/README.md](packages/wasm/README.md).

`--recurse-submodules` also checks out `third_party/wpt`, which is large and
needed only for the conformance harness. If you are not running WPT, initialize
only the engine submodules:

```sh
git clone https://github.com/tinybrowser-dev/tinybrowser
cd tinybrowser
git submodule update --init third_party/blitz third_party/rquickjs third_party/html5ever
git -C third_party/rquickjs submodule update --init sys/quickjs
```

Before you change engine code, read [CONTRIBUTING.md](CONTRIBUTING.md),
[docs/owners.md](docs/owners.md), [docs/priorities.md](docs/priorities.md), and
[docs/adr/](docs/adr/).

## Source pointers

| Trigger                             | Read or run                                        |
| ----------------------------------- | -------------------------------------------------- |
| Wasm component interface            | `crates/wasm/wit/browser.wit`                      |
| Wasm JavaScript driver              | `packages/wasm/src/driver.ts`                      |
| Wasm install, transports, and state | [packages/wasm/README.md](packages/wasm/README.md) |
| Native CLI commands                 | `src/cli.rs`, or run `tinybrowser --help`          |
| npm CLI, platform packages, cache   | [packages/cli/README.md](packages/cli/README.md)   |
| Executor app and MCP tools          | `apps/executor/index.ts`                           |
| Module ownership                    | [docs/owners.md](docs/owners.md)                   |
| Priorities and gaps                 | [docs/priorities.md](docs/priorities.md)           |
| Architecture decisions              | [docs/adr/](docs/adr/)                             |

## License and credits

MIT licensed ([LICENSE](LICENSE)). Third-party notices live in [NOTICE](NOTICE).
Project acknowledgements live in [CREDITS.md](CREDITS.md).
