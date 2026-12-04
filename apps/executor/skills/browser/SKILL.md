---
name: browser
description: Drive real web pages through the Tinybrowser Executor app. Read single pages statelessly, or keep cookies, storage, history, and tabs across calls with a session. Use snapshot refs with browse.act for deterministic interaction.
---

# Browser

Use this skill to choose between stateless reads and stateful browsing, then to run the snapshot-act-verify loop.

## Choose the smallest workflow

Start stateless when one page answers the question. Pass `url` and omit `sessionId` to `browse.read`, `browse.snapshot`, `browse.extract`, or `browse.screenshot`. These calls create a temporary context, touch no session rows, and discard everything afterwards.

Move to a session when cookies, localStorage, history, tabs, or multi-step interaction matter.

1. `sessions.configure` with a `sessionId` to set the profile.
2. `browse.navigate` to open a page and persist the tab.
3. `browse.snapshot` with the same `sessionId` to get refs and a `snapshotId`.
4. `browse.act` with that `snapshotId` and the actions.
5. `browse.snapshot` again to verify the result.
6. `browse.more` to page truncated text, or `browse.logs` to read console, page errors, and network entries.

Reuse one `sessionId` per logical login or workflow. Use one `tabId` per tab. The default tab id is `main`.

## Read content

- `browse.read` returns Markdown. Set `onlyMainContent` to drop navigation and footers, and `maxChars` to cap the response. A truncated result includes a `handle` for `browse.more`.
- `browse.extract` returns JSON-LD, meta tags, Open Graph, Twitter cards, headings, links, forms, and tables. Use it before writing a selector.
- `browse.screenshot` returns the image as an MCP image content block, with `url`, `mimeType`, `width`, and `height` metadata. Set `fullPage` for the whole document, or `clip` for a region. `executor call` writes the image to a file and prints its path.
- `browse.eval` runs JavaScript in the page. Prefer `browse.extract` or `browse.read` first.

## Act on a page

`browse.act` runs actions in order on one hydrated tab, so a form fill and submit keep their SPA state. It stops on the first failure and returns `haltedAt`, `error`, `code`, and a fresh snapshot.

Actions use either a `ref` from the last snapshot or a CSS `selector`:

- `click` with `ref`, `selector`, or `x` and `y`; add `button`, `doubleClick`, or `modifiers`.
- `fill` with `ref` or `selector`, then `value`.
- `select` with `value`, `label`, or `index`.
- `check` and `uncheck` toggle only when needed.
- `press` with a key such as `Enter`, `Escape`, `Tab`, or `ArrowDown`, plus optional `modifiers`.
- `hover` with `ref`, `selector`, or coordinates.
- `scroll` with `direction` and `amount`, or a `ref` or `selector` to bring into view.
- `upload` with `files`, each `{ name, mimeType, base64 }`.
- `waitFor` with `text` or `selector`, and an optional `timeoutMs`.

Pass the `snapshotId` that produced the refs. When the page navigates or changes, refs go stale: `browse.act` returns `code: "stale_snapshot"` or `code: "stale_ref"`. Call `browse.snapshot` again and retry with the new refs. Do not reuse refs across navigation.

## Manage profiles and state

- `sessions.list` shows ids, profiles, tab counts, and cookie counts.
- `sessions.configure` sets `label`, `userAgent`, `viewport`, `extraHeaders`, `blockedUrls`, `initScripts`, and `dialogPolicy`. Every hydrated tab applies the profile; `viewport` defaults to 1280x800.
- `sessions.clone` copies a session and its profile. Set `includeTabs` or `overwrite` when needed.
- `sessions.exportState` returns Playwright-compatible `storageState`, the profile, and every tab state.
- `sessions.importState` restores `storageState`, an optional profile, and optional tabs.
- `sessions.delete` removes the session and every row it owns.

Set `dialogPolicy` to `accept` or `dismiss` to answer script dialogs deterministically.
