# Tinybrowser Executor app

An Executor app that exposes a stateful headless browser through MCP tools. It
runs tinybrowser's WebAssembly engine inside Executor's `workerd` isolate and
stores each session's cookies, localStorage, indexedDB, tab history, and
sessionStorage in the app's SQLite database.

## Tools

| Tool | Kind | Purpose |
| --- | --- | --- |
| `browse.navigate` | mutation | Open a URL, wait for a lifecycle state, and return the page. |
| `browse.eval` | mutation | Evaluate JavaScript, optionally navigating first; skipped when the navigation fails. |
| `browse.back` | mutation | Move back through the persisted tab history. |
| `browse.forward` | mutation | Move forward through the persisted tab history. |
| `sessions.get` | query | Inspect metadata, cookie counts, origins, and tabs. |
| `sessions.exportState` | query | Export Playwright-compatible `storageState` and optional `tabState`. |
| `sessions.importState` | mutation | Import `storageState` and optional `tabState`. |
| `sessions.delete` | mutation | Delete a session and every row it owns. |

`sessionId` is the durable identity. `tabId` defaults to `"main"` and keeps its
own history and sessionStorage. `browse.navigate` and `browse.eval` create a
session on first use; `browse.back` and `browse.forward` require an existing
session.

`browse.navigate`, `browse.back`, and `browse.forward` accept `waitUntil`,
`timeoutMs`, and `maxSteps`, and return `ok`, `reason`, `url`, `title`, `text`,
`steps`, `idleSteps`, `elapsedMs`, and an optional `error`. `browse.navigate`
also takes an optional `userAgent` for this and later calls.

`browse.eval` takes `script`, an optional `url` to navigate to first, the eval
budget `evalTimeoutMs` (default 5000), the navigation budget
`navigationTimeoutMs` (default tinybrowser's 25000 ms), and `waitUntil`. It
returns the evaluation result as text plus the navigation result. If the
navigation fails, it skips the eval and returns no `result`.

## Install

The app pins the framework version the local host reports:

```sh
executor apps framework
# {"version":"0.0.1-beta.148"}
```

`package.json` must use that exact `apps` version. It also depends on
`@tinybrowser/wasm@^0.0.11`; install after that package is published:

```sh
cd examples/executor-app
bun install
```

`node_modules` and lockfiles are ignored by git and are never deployed. The CLI
sends the directory minus `.git` and `node_modules`.

## Typecheck

```sh
npx -y -p typescript@7 tsc --ignoreConfig --noEmit --strict --skipLibCheck \
  --module esnext --moduleResolution bundler --target es2022 \
  index.ts browser.ts store.ts wasm.d.ts
```

Executor's build resolves the app with a bundler. The app's own relative
imports use `.js` specifiers, so the source also works under NodeNext
resolution.

The tests use `bun:sqlite` and are run separately:

```sh
bun test
```

## Deploy locally

Run deploy commands from the repository root. The local CLI starts the
background Executor host when needed.

```sh
executor apps create --name "Tinybrowser" --files ./examples/executor-app
executor apps source --app <app-id> | jq -r .revision.commit
executor apps deploy --app <app-id> --commit <first-commit>
```

After the first deploy, save and deploy each revision:

```sh
executor apps commit --app <app-id> --files ./examples/executor-app \
  --expected <last-commit> --message "Describe the change"
executor apps deploy --app <app-id> --commit <new-commit>
```

A commit saves working source but does not change the running app. Deploy the
`revision.commit` the commit returns, not the `--expected` commit. Migrations in
`migrations/` are applied on deploy in one transaction.

## Deploy to Executor Cloud or self-host

Sign in once. Use `--host <origin>` for a self-hosted Executor.

```sh
executor login
# executor login --host https://executor.example.com
```

Then use the same create, commit, and deploy commands, adding
`--organization <organization-id>` when the signed-in default is not the target
organization:

```sh
executor apps create --name "Tinybrowser" --organization <org> \
  --files ./examples/executor-app
executor apps commit --app <app-id> --organization <org> \
  --files ./examples/executor-app --expected <last-commit> \
  --message "Describe the change"
executor apps deploy --app <app-id> --organization <org> --commit <new-commit>
```

After a deploy, start a new `execute` session so the new tools are discovered.

Do not deploy this app until `@tinybrowser/wasm@0.0.11` is on npm. The local
proof for this milestone is `bun test` plus the TypeScript check above.

## Runtime design

The app does not instantiate tinybrowser at module scope. The first tool call
creates one shared `TinyBrowser` per isolate and caches the promise. Reusing one
instance keeps a single Wasm linear memory even when Executor runs calls
concurrently.

Each call still has its own `ctx.fetch` and `ctx.signal`. A per-owner transport
router maps each tab's `owner()` to a `createWorkersTransport` bound to that
call's `ctx.fetch`; the map entry is removed when the tab and context are
disposed. This keeps every network hop tied to the call that started it without
`AsyncLocalStorage` and without re-instantiating the engine. Bodies are capped at
4 MiB.

Every call hydrates a fresh `BrowserContext` and `BrowserTab` from SQLite, runs,
exports the updated storage and tab state, and persists them in one synchronous
transaction. Nothing awaits inside `ctx.sql.transaction`. Same-session calls
are last-write-wins; use one session per concurrent worker when that matters.

The schema keeps each cookie, storage entry, history entry, and sessionStorage
entry in its own row so no normalized row approaches Durable Object SQLite's
2 MB per-value limit. Page text is returned to the caller and is not stored.
