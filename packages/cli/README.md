# tinybrowser

The npm launcher for the native [tinybrowser](https://tinybrowser.ericc.ch)
binary. No dependencies, no build step.

## Usage

Run without installing:

```sh
npx tinybrowser --help
npx tinybrowser daemon start
```

Install globally:

```sh
npm install -g tinybrowser
tinybrowser --help
```

On first run the launcher downloads the release binary for your platform,
checks its SHA-256 against the release's `sha256sums.txt`, caches it, and then
hands over stdin/stdout/stderr and the exit status. Later runs reuse the cached
binary.

## Platforms

| Platform                | Target triple               |
| ----------------------- | --------------------------- |
| Linux x64               | `x86_64-unknown-linux-musl` |
| macOS arm64             | `aarch64-apple-darwin`      |
| Windows x64             | `x86_64-pc-windows-msvc`    |
| Android / Termux arm64  | `aarch64-linux-android`     |

Any other platform fails with a clear error and a
[build-from-source](https://github.com/tinybrowser-dev/tinybrowser#building-from-source)
link.

## Environment overrides

| Variable              | Effect                                                    |
| --------------------- | --------------------------------------------------------- |
| `TINYBROWSER_VERSION` | Release tag to download, with or without the leading `v`. |
| `TINYBROWSER_BINARY`  | Run this local binary instead of downloading one.         |
| `XDG_CACHE_HOME`      | Cache root on Linux/macOS. Default: `~/.cache`.           |
| `LOCALAPPDATA`        | Cache root on Windows. Default: the OS temp directory.    |

Binaries are cached under
`$XDG_CACHE_HOME/tinybrowser/v<version>/<target>/tinybrowser` (or the Windows
equivalent under `%LOCALAPPDATA%\tinybrowser`). Download and extraction are
atomic, so concurrent `npx tinybrowser` runs cannot corrupt the cache.

## WebAssembly

This package is the native CLI only. For Node, Workers, or browser Wasm, use
[`@tinybrowser/wasm`](https://www.npmjs.com/package/@tinybrowser/wasm).

## License & credits

MIT. See [LICENSE](LICENSE), [NOTICE](NOTICE), and [CREDITS.md](CREDITS.md).
