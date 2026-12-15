# Protocol codegen

Generates the Chrome DevTools Protocol and WebDriver BiDi types from the
vendored specs in `vendor/`, for `@tinybrowser/sdk` (`packages/sdk/src/generated`,
`packages/sdk/src/promise/generated`)
and the engine's Rust protocol crates (`crates/cdp-protocol/generated/lib.rs`, `crates/bidi-protocol/generated/lib.rs`). The generated
files are committed. Do not edit them by hand.

```sh
bun run generate         # rewrite every generated file
bun run check:generated  # fail when the committed output is stale
bun run check            # check:generated plus a type check of the generator
```

`vendor/devtools-protocol/README.md` and `vendor/webdriver-bidi/README.md` record
the upstream revision of each spec and how to move to a newer one.
