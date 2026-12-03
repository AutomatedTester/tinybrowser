# tinybrowser

A small headless browser for AI agents in a single binary.

- Live Wasm demo: <https://tinybrowser.ericc.ch/demo>
- WPT conformance: <https://tinybrowser.ericc.ch/wpt>

## Install

macOS and Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/tinybrowser-dev/tinybrowser/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/tinybrowser-dev/tinybrowser/main/install.ps1 | iex
```

Or download an archive directly from [GitHub Releases](https://github.com/tinybrowser-dev/tinybrowser/releases).

## Usage

`tinybrowser` runs a profile-locked loopback daemon serving both **Chrome DevTools Protocol (CDP)** and **W3C WebDriver** on the same port.

```sh
# Start detached daemon and wait until ready (prints endpoint JSON):
tinybrowser daemon start
# -> {"profile":"default","pid":12345,"host":"127.0.0.1","port":41234,"url":"http://127.0.0.1:41234"}

# Named profile or fixed port:
tinybrowser daemon start --profile agent
tinybrowser daemon start --port 4444

# Inspect or stop explicitly:
tinybrowser daemon status
tinybrowser daemon stop

# Run in the foreground (for Docker / systemd / supervisors):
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

Or connect any W3C WebDriver Classic (`GET /status`, `POST /session`) or BiDi (`WS /session`, `WS /session/<id>`) client to `http://127.0.0.1:<port>`.

Run `tinybrowser --help` for full documentation.

## License & credits

MIT licensed ([LICENSE](LICENSE)). Third-party notices live in [NOTICE](NOTICE) and project acknowledgements in [CREDITS.md](CREDITS.md).
