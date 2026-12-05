# tinybrowser end-to-end example

Stock [`@playwright/test`](https://playwright.dev/) drives
[`@tinybrowser/wasm`](../../packages/wasm/README.md) over the Chrome DevTools
Protocol (CDP). Everything runs in Node, including StackBlitz's in-browser
Node (WebContainer). The test runner, the browser under test, and the app
under test all run in a single Node process tree, with no Chromium download.

[Open in StackBlitz](https://stackblitz.com/github/tinybrowser-dev/tinybrowser/tree/main/examples/e2e)

StackBlitz installs the dependencies and runs `npm test` when the project
opens.

## Run locally

Requires Node 22 or later.

```sh
npm install
npm test
```

Run the tests with `npm test`, not `npx playwright test`. The `test` script
preloads [`webcontainer-shim.js`](webcontainer-shim.js); see
[WebContainer workarounds](#webcontainer-workarounds).

## How it works

- [`servers.mjs`](servers.mjs) starts two servers:
  - the todo app under test on `http://localhost:5173/`;
  - tinybrowser, with `serveCdp()` from `@tinybrowser/wasm/node` on
    `http://localhost:9222`.
- [`global-setup.js`](global-setup.js) starts both servers inside the
  Playwright runner process. It returns a teardown function that closes them.
- [`tests/fixtures.js`](tests/fixtures.js) replaces Playwright's `browser`
  fixture with `chromium.connectOverCDP("http://localhost:9222")`. Playwright's
  own `context` and `page` fixtures then work unchanged against tinybrowser.
- [`tests/todo.spec.js`](tests/todo.spec.js) is an ordinary Playwright test.
- [`.stackblitzrc`](.stackblitzrc) tells StackBlitz to install the
  dependencies and run `npm test`.

## WebContainer workarounds

WebContainer's Node differs from real Node in three ways that break
Playwright. Each workaround below is harmless on real Node. Remove a
workaround when WebContainer fixes the matching gap, and confirm the
example still passes on StackBlitz.

### Attempt-timeout shim

- **Symptom:** every `connectOverCDP` call throws
  `RangeError: The value of "options.autoSelectFamilyAttemptTimeout" is out of range. It must be an integer. Received NaN`.
- **Cause:** In WebContainer, `net.getDefaultAutoSelectFamilyAttemptTimeout()`
  returns `undefined` instead of an integer; real Node returns 250 by default.
  `playwright-core` computes
  `Math.max(5000, net.getDefaultAutoSelectFamilyAttemptTimeout())` once, when
  it loads, and passes the resulting `NaN` to every socket it opens. Node then
  rejects the socket options.
- **Workaround:** [`webcontainer-shim.js`](webcontainer-shim.js) replaces the
  function with one that returns 250. It does so only when the real function
  does not return an integer. The shim must run before Playwright loads, so
  the `test` script preloads it with `node --require`. Loading it from the
  Playwright config is too late.
- **Remove when:** `net.getDefaultAutoSelectFamilyAttemptTimeout()` returns an
  integer in WebContainer. Then change the `test` script back to
  `playwright test`.

### CommonJS config and tests

- **Symptom:** `playwright test` fails with
  `TypeError: Failed to fetch dynamically imported module: file:///.../playwright.config.js`.
  It fails the same way for test files.
- **Cause:** Playwright loads ES-module config and test files through a loader
  that it registers with `module.register()`. In WebContainer, imports that go
  through that loader fail.
- **Workaround:** `package.json` has no `"type": "module"`, so
  [`playwright.config.js`](playwright.config.js) and the files in
  [`tests/`](tests/) are CommonJS and use `require()`.
  [`servers.mjs`](servers.mjs) stays an ES module, because
  [`global-setup.js`](global-setup.js) loads it with a plain `import()`, which
  works.
- **Remove when:** Playwright's module loader works in WebContainer.

### Servers in `globalSetup` instead of `webServer`

- **Symptom:** with Playwright's `webServer` option, all tests pass but
  `playwright test` never prints its summary or exits.
- **Cause:** Playwright starts each `webServer` command as a detached process
  group and stops it with `process.kill(-pid, "SIGKILL")`. WebContainer has no
  process groups, so that call fails with `ESRCH`. Playwright ignores the error
  and waits forever for the server to close.
- **Workaround:** [`global-setup.js`](global-setup.js) starts both servers in
  the runner process, so no child process needs to be killed.
- **Remove when:** this one is optional. `webServer` works again once
  WebContainer supports killing a process group.

## Verified environments

- Node 26 on Linux.
- WebContainer Node 24.22, booted with `@webcontainer/api` in headless
  Chromium.
