# Tinybrowser Executor app

The app exposes a stateful headless browser through MCP tools. It runs
tinybrowser's WebAssembly engine inside Executor's `workerd` isolate. It stores
each session's cookies, localStorage, indexedDB, tab history, and
sessionStorage in the app's SQLite database.

## Tools

| Tool | Kind | Purpose |
| --- | --- | --- |
| `browse.navigate` | mutation | Open a URL, wait for a lifecycle state, and return the page |
| `browse.eval` | mutation | Evaluate JavaScript, optionally navigating first. Skipped when the navigation fails |
| `browse.back` | mutation | Move back through the persisted tab history |
| `browse.forward` | mutation | Move forward through the persisted tab history |
| `sessions.get` | query | Inspect metadata, cookie counts, origins, and tabs |
| `sessions.exportState` | query | Export Playwright-compatible `storageState` and optional `tabState` |
| `sessions.importState` | mutation | Import `storageState` and optional `tabState` |
| `sessions.delete` | mutation | Delete a session and every row it owns |

`sessionId` is the durable identity. `tabId` defaults to `"main"` and keeps its
own history and sessionStorage. `browse.navigate` and `browse.eval` create a
session on first use. `browse.back` and `browse.forward` require an existing
session.

`browse.navigate`, `browse.back`, and `browse.forward` accept `waitUntil`,
`timeoutMs`, and `maxSteps`. They return `ok`, `reason`, `url`, `title`, `text`,
`steps`, `idleSteps`, `elapsedMs`, and an optional `error`. `browse.navigate`
also takes an optional `userAgent` for this and later calls.

`browse.eval` takes `script` and an optional `url` to navigate to first. It also
takes the eval budget `evalTimeoutMs` (default 5000), the navigation budget
`navigationTimeoutMs` (default tinybrowser's 25000 ms), and `waitUntil`. It
returns the evaluation result as text plus the navigation result. If the
navigation fails, it skips the eval and returns no `result`.

## Install

The app pins the framework version the local host reports:

```sh
executor apps framework
# {"version":"0.0.1-beta.148"}
```

`package.json` must use that exact `apps` version. The app also depends on
`@tinybrowser/wasm@^0.0.13`. Install at the repository root:

```sh
bun install
```

Git ignores `node_modules` and lockfiles, and a deploy never includes them. The
CLI sends the directory minus `.git` and `node_modules`.

## Typecheck

```sh
bun run typecheck
```

The typecheck reads `@tinybrowser/wasm` types from `packages/wasm/dist`, so run
`bun run build:wasm` from the repository root first.

Executor's build resolves the app with a bundler. The app's own relative
imports use `.js` specifiers, so the source also works under NodeNext
resolution.

The tests use `bun:sqlite` and run separately:

```sh
bun test
```

## Deploy locally

Run deploy commands from the repository root. The local CLI starts the
background Executor host when needed.

```sh
executor apps create --name "Tinybrowser" --files ./apps/executor
executor apps source --app <app-id> | jq -r .revision.commit
executor apps deploy --app <app-id> --commit <first-commit>
```

After the first deploy, save and deploy each revision:

```sh
executor apps commit --app <app-id> --files ./apps/executor \
  --expected <last-commit> --message "Describe the change"
executor apps deploy --app <app-id> --commit <new-commit>
```

A commit saves working source but does not change the running app. Deploy the
`revision.commit` the commit returns, not the `--expected` commit. Executor
applies the migrations in `migrations/` on deploy in one transaction.

## Deploy to Executor Cloud or self-host

Sign in once. Use `--host <origin>` for a self-hosted Executor.

```sh
executor login
# executor login --host https://executor.example.com
```

Then use the same create, commit, and deploy commands. Add
`--organization <organization-id>` when the signed-in default is not the target
organization:

```sh
executor apps create --name "Tinybrowser" --organization <org> \
  --files ./apps/executor
executor apps commit --app <app-id> --organization <org> \
  --files ./apps/executor --expected <last-commit> \
  --message "Describe the change"
executor apps deploy --app <app-id> --organization <org> --commit <new-commit>
```

After a deploy, start a new `execute` session so the agent discovers the new
tools.

Do not deploy this app until `@tinybrowser/wasm@0.0.13` is on npm. The local
proof for this milestone is `bun test` plus the TypeScript check above.

## Runtime design

The app does not instantiate tinybrowser at module scope. The first tool call
creates one shared `TinyBrowser` per isolate and caches the promise. Reusing one
instance keeps a single Wasm linear memory even when Executor runs calls
concurrently.

Each call still has its own `ctx.fetch` and `ctx.signal`. A per-owner transport
router maps each tab's `owner()` to a `createWorkersTransport` bound to that
call's `ctx.fetch`. It removes the map entry when the tab and context are
disposed. This keeps every network hop tied to the call that started it without
`AsyncLocalStorage` and without re-instantiating the engine. Bodies are capped
at 4 MiB.

Every call hydrates a fresh `BrowserContext` and `BrowserTab` from SQLite, then
runs the tool. It exports the updated storage and tab state and persists them in
one synchronous transaction. Nothing awaits inside `ctx.sql.transaction`.
Same-session calls are last-write-wins, so use one session per concurrent worker
when that matters.

The schema keeps each cookie, storage entry, history entry, and sessionStorage
entry in its own row. That way no normalized row approaches Durable Object
SQLite's 2 MB per-value limit. The app returns page text to the caller and does
not store it.

## Source pointers

| Need | Source |
| --- | --- |
| MCP tool schemas and handlers | [apps/executor/index.ts](https://github.com/tinybrowser-dev/tinybrowser/blob/main/apps/executor/index.ts) |
| Isolate browser lifecycle and per-owner fetch routing | [apps/executor/browser.ts](https://github.com/tinybrowser-dev/tinybrowser/blob/main/apps/executor/browser.ts) |
| SQLite persistence and transaction logic | [apps/executor/store.ts](https://github.com/tinybrowser-dev/tinybrowser/blob/main/apps/executor/store.ts) and [0001_tinybrowser.sql](https://github.com/tinybrowser-dev/tinybrowser/blob/main/apps/executor/migrations/0001_tinybrowser.sql) |
| Navigation option mapping and eval gating | [apps/executor/navigation.ts](https://github.com/tinybrowser-dev/tinybrowser/blob/main/apps/executor/navigation.ts) |
| Underlying Wasm driver and WIT contract | [packages/wasm/README.md](https://github.com/tinybrowser-dev/tinybrowser/blob/main/packages/wasm/README.md) and [browser.wit](https://github.com/tinybrowser-dev/tinybrowser/blob/main/crates/wasm/wit/browser.wit) |
| Full project documentation | [tinybrowser.ericc.ch/#documentation](https://tinybrowser.ericc.ch/#documentation) |
