# CI gating and the merge queue

Fast CI runs on every pull request (including stacked PRs against any
branch). The full WPT suite and both vendored corpora run only when a PR
carries the `full-wpt` label, and always when a PR enters the merge queue
(`merge_group`) or is finalized through it. Nothing merges to `main`
without both halves green: the `main-merge-queue` ruleset requires the
fast-CI checks, the `ci: regression & flake gate`, and the full-WPT
checks, and enables the GitHub merge queue with `ALLGREEN` grouping and
`SQUASH` merges.

## Fast CI (`.github/workflows/ci.yml`)

Triggers: `push` to `main`, `pull_request` (all branches), `merge_group`,
and `workflow_dispatch`. On `merge_group` the change detector reports
`engine=true` and `blitz=true`, so every gate check runs before a queued
PR can merge.

Every test job records a structured suite report and uploads it as a
`suite-report-*` artifact, even when the tests fail:

| Suite | Producer job | Conversion |
| --- | --- | --- |
| `rust-tests` | `rust tests` (`cargo test --workspace` via `tee`) | `convert-suite --format cargo-test` |
| `rust-asan` | `rust tests (asan & lsan, …)` shards `units`, `browser-1`, `browser-2` | `convert-suite --format cargo-test`, merged by `suite-record` |
| `playwright` | `playwright: build, bridge isolation and upstream suite` | upstream `--report`, then `convert-suite --format playwright` |
| `js-packages` | `js packages, executor & website` (cli, wasm, sdk, executor, website, protocol-codegen) | `convert-suite --format js-packages` |

The `ci: regression & flake gate` job (`ci-regression-gate`) needs
`changes`, `packages`, `lint`, `check-build`, `check-tests`,
`check-cross`, `asan`, and `playwright`. It fails when a required job
failed or was cancelled, when a required job was skipped while the
engine suites were required, or when a required suite produced no
report. For each recorded suite it runs `suite-record`, publishes the
record into `suites/<suite>/` of a clone of `tinybrowser-wpt-results`,
and runs `check-gate --fail-on-regression --fail-on-flake
--fail-on-infra`. On a push to `main` it also pushes the updated
`suites/<suite>/` history back to the results repository.

## Full WPT (`.github/workflows/wpt.yml`)

Triggers: `push` to `main` (path-filtered, including `tools/cdp-tests`,
`tools/extension-tests`, `third_party/blink-cdp`, and
`third_party/chromium-extension-tests`), `pull_request` with the
`full-wpt` label, `merge_group` (always), and `workflow_dispatch`.

Two extra jobs reuse the `tinybrowser-wpt` artifact from
`build-browser-wpt`:

- `wpt: blink cdp corpus` runs `tools/cdp-tests/run --all` and records
  the `cdp-corpus` suite (`suite-report-cdp-corpus`).
- `wpt: chromium extension corpus` runs `tools/extension-tests/run
  --all` and records the `extension-corpus` suite
  (`suite-report-extension-corpus`).

`wpt: score & publish` needs both corpus jobs plus the WPT chunks. It
publishes each record into a scratch clone of the results repository
(WPT at the root, corpora under `suites/`) and runs
`check-gate --fail-on-regression --fail-on-flake --fail-on-infra` for
`wpt`, `cdp-corpus`, and `extension-corpus`. The gate result is
recorded, never lost: on a push to `main` the job first publishes and
uploads its artifacts, then fails if any suite regressed, flaked, or
hit infrastructure failures. On `pull_request` and `merge_group` the
same failure fails the job directly.

## Publishing history without clobbering

`ci.yml` and `wpt.yml` both push to `tinybrowser-wpt-results` from the
same `main` commit. Neither force-pushes. Each publish step clones the
results repository with the GitHub App token (`WPT_APP_CLIENT_ID` /
`WPT_APP_PRIVATE_KEY`), re-publishes its records into the fresh clone
(WPT at the root; other suites under `suites/<suite>/`), commits, and
pushes. A rejected push (a concurrent run landed first) retries the
whole clone-publish-push cycle up to five times, so a race can delay a
publish but never overwrite the other workflow's `suites/` history.

## Regression and flake issues (`.github/workflows/wpt-recheck.yml`)

Runs after completed `WPT` and `CI` workflow runs on `main` pushes,
downloads the `wpt-regressions` or `ci-regressions` artifact, clones
the results history, and calls `regression-issue` with
`--suites-dir results-history/suites`, so the regression and flaky
issues track every suite, not just WPT.

## Configuring the ruleset

`tools/ci/configure-ruleset.sh` idempotently creates or updates the
`main-merge-queue` ruleset on `main` (pull requests required, merge
queue with `ALLGREEN` grouping and `SQUASH` merges, and the required
status checks listed in the script). It uses the GitHub API through
`gh`; applying it needs an authenticated `gh` with admin rights.

    ./tools/ci/configure-ruleset.sh --dry-run
    ./tools/ci/configure-ruleset.sh --repo tinybrowser-dev/tinybrowser

`--dry-run` prints the exact JSON payload without calling the API.
The repository defaults to `$GH_REPO`, else the `origin` remote.

The required check names are the workflows' job display names. Renaming
a job breaks its required check until the list in
`tools/ci/configure-ruleset.sh` is updated in the same change.
