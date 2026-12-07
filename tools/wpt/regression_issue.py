"""Regression issue for a `main` run: context from the chunk reports, and a
verdict from rerunning the regressed harness-lane files twice at the new and
twice at the previous commit."""

from __future__ import annotations

import argparse
import json
from dataclasses import dataclass
from enum import Enum
from pathlib import Path

HARNESS_REPORT_PREFIX = "wpt-report-harness-"
MESSAGE_CHARS = 160
LISTED_FILES = 50
MAX_RERUN_FILES = 150
PASSING = ("PASS", "OK")
UNKNOWN = "SKIP"


class Verdict(Enum):
    REGRESSION = "regression"
    UNVERIFIED = "unverified"
    FLAKY = "flaky"
    ALREADY_FAILING = "already failing"


class Reason(Enum):
    OTHER_LANE = "WebDriver or test262 lane; the recheck reruns the harness lane only"
    TOO_MANY = (
        f"more than {MAX_RERUN_FILES} regressed files; the recheck skipped the reruns"
    )
    NEW_RERUN_FAILED = "a rerun at the new commit skipped it or produced no result"
    OLD_RERUN_FAILED = "no result at the previous commit (binary expired, missing, or failed, or the test was skipped)"


@dataclass(frozen=True)
class Classified:
    verdict: Verdict
    reason: Reason | None = None


FILED = (Verdict.REGRESSION, Verdict.UNVERIFIED)
ORDER = (Verdict.REGRESSION, Verdict.UNVERIFIED, Verdict.FLAKY, Verdict.ALREADY_FAILING)
TITLES = {
    Verdict.REGRESSION: "Regressions: fail 2/2 at the new commit, pass 2/2 at the previous one",
    Verdict.UNVERIFIED: "Unverified: could not be rerun",
    Verdict.FLAKY: "Flaky: passed at least once in the reruns",
    Verdict.ALREADY_FAILING: "Already failing: fail 2/2 at both commits (the previous CI run passed by chance)",
}


@dataclass(frozen=True)
class Entry:
    test: str
    subtest: str
    status: str


@dataclass(frozen=True)
class Context:
    chunk: str
    file_status: str
    message: str


Outcomes = dict[tuple[str, str], str]


def load_entries(diff: dict) -> list[Entry]:
    rows = list(diff.get("regressions") or []) + list(diff.get("new_timeouts") or [])
    return [
        Entry(row["test"], row.get("subtest", ""), row.get("status", "FAIL"))
        for row in rows
    ]


def read_results(path: Path) -> list[dict]:
    with path.open(encoding="utf-8") as handle:
        return json.load(handle).get("results") or []


def read_rerun(path: Path) -> Outcomes | None:
    try:
        return outcomes(read_results(path))
    except (OSError, ValueError, KeyError):
        return None


def outcomes(results: list[dict]) -> Outcomes:
    table: Outcomes = {}
    for result in results:
        test = result["test"]
        table[(test, "")] = result["status"]
        for subtest in result.get("subtests") or []:
            table[(test, subtest["name"])] = subtest["status"]
    return table


def first_line(text: str) -> str:
    line = text.strip().splitlines()[0] if text.strip() else ""
    return line if len(line) <= MESSAGE_CHARS else line[: MESSAGE_CHARS - 1] + "…"


def context_of(result: dict, chunk: str, regressed: set[str]) -> Context:
    message = ""
    for subtest in result.get("subtests") or []:
        if subtest["name"] in regressed and subtest.get("message"):
            message = subtest["message"]
            break
    if not message:
        message = result.get("message") or ""
    return Context(chunk, result["status"], first_line(message))


def chunk_contexts(reports: Path, entries: list[Entry]) -> dict[str, Context]:
    regressed: dict[str, set[str]] = {}
    for entry in entries:
        regressed.setdefault(entry.test, set()).add(entry.subtest)
    contexts: dict[str, Context] = {}
    for path in sorted(reports.glob("*.json")):
        chunk = path.stem.removeprefix("wpt-report-")
        for result in read_results(path):
            if result["test"] in regressed:
                contexts[result["test"]] = context_of(
                    result, chunk, regressed[result["test"]]
                )
    return contexts


def harness_lane_tests(reports: Path) -> set[str]:
    tests: set[str] = set()
    for path in reports.glob(f"{HARNESS_REPORT_PREFIX}*.json"):
        tests.update(result["test"] for result in read_results(path))
    return tests


def rerun_path(test: str) -> str:
    return test.split("?", 1)[0].lstrip("/")


def rerun_paths(entries: list[Entry], harness_tests: set[str]) -> list[str]:
    paths = sorted(
        {rerun_path(entry.test) for entry in entries if entry.test in harness_tests}
    )
    return paths if len(paths) <= MAX_RERUN_FILES else []


def is_failing(status: str) -> bool:
    return status not in PASSING


def rerun_status(run: Outcomes | None, entry: Entry) -> str | None:
    if run is None:
        return None
    file_status = run.get((entry.test, ""))
    if file_status is None:
        return None
    status = run.get((entry.test, entry.subtest))
    if status is None:
        status = file_status if is_failing(file_status) else None
    return None if status == UNKNOWN else status


def entry_verdict(
    entry: Entry, new_runs: list[Outcomes | None], old_runs: list[Outcomes | None]
) -> Classified:
    new = [rerun_status(run, entry) for run in new_runs]
    if not new or None in new:
        return Classified(Verdict.UNVERIFIED, Reason.NEW_RERUN_FAILED)
    if not all(is_failing(status) for status in new if status is not None):
        return Classified(Verdict.FLAKY)
    old = [rerun_status(run, entry) for run in old_runs]
    if not old or None in old:
        return Classified(Verdict.UNVERIFIED, Reason.OLD_RERUN_FAILED)
    failing_old = [is_failing(status) for status in old if status is not None]
    if not any(failing_old):
        return Classified(Verdict.REGRESSION)
    if all(failing_old):
        return Classified(Verdict.ALREADY_FAILING)
    return Classified(Verdict.FLAKY)


def file_verdicts(
    entries: list[Entry],
    harness_tests: set[str],
    rerun: bool,
    new_runs: list[Outcomes | None],
    old_runs: list[Outcomes | None],
) -> dict[str, Classified]:
    verdicts: dict[str, Classified] = {}
    for entry in entries:
        if entry.test not in harness_tests:
            classified = Classified(Verdict.UNVERIFIED, Reason.OTHER_LANE)
        elif not rerun:
            classified = Classified(Verdict.UNVERIFIED, Reason.TOO_MANY)
        else:
            classified = entry_verdict(entry, new_runs, old_runs)
        current = verdicts.get(entry.test)
        if current is None or ORDER.index(classified.verdict) < ORDER.index(
            current.verdict
        ):
            verdicts[entry.test] = classified
    return verdicts


def render(
    diff: dict,
    entries: list[Entry],
    contexts: dict[str, Context],
    verdicts: dict[str, Classified],
    repo_url: str,
    run_url: str,
) -> str:
    sha = diff["sha"]
    previous = diff.get("previous_sha")
    lines = ["## WPT regressions on `main`", "", f"- Commit: `{sha}`"]
    if previous:
        lines.append(f"- Previous scored commit: `{previous}`")
        lines.append(f"- Commit range: {repo_url}/compare/{previous}...{sha}")
    lines.append(f"- Run: {run_url}")
    lines.append("")
    lines.append(
        "CI saw these files fail where the previous run passed. Each harness-lane file was then "
        "rerun twice at each commit. Each line shows the file status, the regressed subtest count, "
        "the CI chunk, and the first regressed failure message."
    )
    subtests: dict[str, int] = {}
    for entry in entries:
        subtests[entry.test] = subtests.get(entry.test, 0) + (1 if entry.subtest else 0)
    for verdict in ORDER:
        tests = sorted(
            test for test, value in verdicts.items() if value.verdict is verdict
        )
        if not tests:
            continue
        lines.append("")
        lines.append(f"### {TITLES[verdict]} ({len(tests)})")
        for test in tests[:LISTED_FILES]:
            parts = []
            context = contexts.get(test)
            if context is not None:
                parts.append(context.file_status)
            if subtests[test]:
                parts.append(f"{subtests[test]} regressed subtests")
            if context is not None:
                parts.append(context.chunk)
                if context.message:
                    parts.append(f"`{context.message.replace('`', chr(39))}`")
            reason = verdicts[test].reason
            if reason is not None:
                parts.append(f"unverified: {reason.value}")
            lines.append(f"- `{test}`: {' · '.join(parts)}")
        if len(tests) > LISTED_FILES:
            lines.append(f"- and {len(tests) - LISTED_FILES} more; see the run.")
    lines.append("")
    lines.append(
        "The job summary of the run has the full diff. CI opens or updates this issue and closes nothing."
    )
    return "\n".join(lines) + "\n"


def should_file(verdicts: dict[str, Classified]) -> bool:
    return any(value.verdict in FILED for value in verdicts.values())


FLAKY_DATA_PREFIX = "<!-- wpt-flaky-data "
FLAKY_DATA_SUFFIX = " -->"
FLAKY_VERDICTS = (Verdict.FLAKY, Verdict.ALREADY_FAILING)


@dataclass(frozen=True)
class FlakyRecord:
    seen: int
    first_sha: str
    last_sha: str
    last_date: str
    message: str


def read_flaky_data(body: str) -> dict[str, FlakyRecord]:
    for line in body.splitlines():
        if line.startswith(FLAKY_DATA_PREFIX) and line.endswith(FLAKY_DATA_SUFFIX):
            raw = json.loads(line[len(FLAKY_DATA_PREFIX) : -len(FLAKY_DATA_SUFFIX)])
            return {test: FlakyRecord(**record) for test, record in raw.items()}
    return {}


def update_flaky(
    records: dict[str, FlakyRecord],
    verdicts: dict[str, Classified],
    contexts: dict[str, Context],
    sha: str,
    date: str,
) -> dict[str, FlakyRecord]:
    updated = dict(records)
    for test, classified in verdicts.items():
        if classified.verdict not in FLAKY_VERDICTS:
            continue
        context = contexts.get(test)
        message = context.message if context is not None else ""
        previous = updated.get(test)
        updated[test] = FlakyRecord(
            seen=(previous.seen if previous else 0) + 1,
            first_sha=previous.first_sha if previous else sha,
            last_sha=sha,
            last_date=date,
            message=message,
        )
    return updated


def render_flaky(records: dict[str, FlakyRecord], repo_url: str) -> str:
    ranked = sorted(
        records.items(), key=lambda item: (-item[1].seen, item[1].last_date, item[0])
    )
    lines = [
        "## Flaky WPT tests on `main`",
        "",
        "Each row is a file that CI reported as a regression, but that passed at least once when "
        "the `WPT recheck` workflow reran it, or that failed at both commits on rerun although "
        "the previous CI run passed it. Every flake is a timing or race bug in the engine or in "
        "the harness. Fix the most frequent rows first, then delete the row from the data line "
        "at the bottom.",
        "",
        "| Seen | File | Last seen | Last failure |",
        "| ---: | --- | --- | --- |",
    ]
    for test, record in ranked:
        message = record.message.replace("|", "\\|").replace("`", "'")
        commit = f"[`{record.last_sha[:8]}`]({repo_url}/commit/{record.last_sha})"
        lines.append(
            f"| {record.seen} | `{test}` | {record.last_date} {commit} | {message} |"
        )
    data = {test: record.__dict__ for test, record in sorted(records.items())}
    lines.append("")
    lines.append(
        FLAKY_DATA_PREFIX + json.dumps(data, separators=(",", ":")) + FLAKY_DATA_SUFFIX
    )
    return "\n".join(lines) + "\n"


def paths_main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="wpt regression-paths")
    parser.add_argument("--diff", required=True, type=Path)
    parser.add_argument("--reports", required=True, type=Path)
    ns = parser.parse_args(argv)
    diff = json.loads(ns.diff.read_text(encoding="utf-8"))
    for path in rerun_paths(load_entries(diff), harness_lane_tests(ns.reports)):
        print(path)
    return 0


def issue_main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="wpt regression-issue")
    parser.add_argument("--diff", required=True, type=Path)
    parser.add_argument("--reports", required=True, type=Path)
    parser.add_argument("--new", nargs="*", default=[], type=Path)
    parser.add_argument("--old", nargs="*", default=[], type=Path)
    parser.add_argument("--repo-url", required=True)
    parser.add_argument("--run-url", required=True)
    parser.add_argument("--summary-out", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--flaky-body", required=True, type=Path)
    parser.add_argument("--flaky-out", required=True, type=Path)
    parser.add_argument("--date", required=True)
    ns = parser.parse_args(argv)
    diff = json.loads(ns.diff.read_text(encoding="utf-8"))
    entries = load_entries(diff)
    harness_tests = harness_lane_tests(ns.reports)
    rerun = bool(rerun_paths(entries, harness_tests))
    new_runs = [read_rerun(path) for path in ns.new]
    old_runs = [read_rerun(path) for path in ns.old]
    verdicts = file_verdicts(entries, harness_tests, rerun, new_runs, old_runs)
    contexts = chunk_contexts(ns.reports, entries)
    body = render(diff, entries, contexts, verdicts, ns.repo_url, ns.run_url)
    ns.summary_out.write_text(body, encoding="utf-8")
    if any(value.verdict in FLAKY_VERDICTS for value in verdicts.values()):
        previous_body = (
            ns.flaky_body.read_text(encoding="utf-8") if ns.flaky_body.is_file() else ""
        )
        records = update_flaky(
            read_flaky_data(previous_body), verdicts, contexts, diff["sha"], ns.date
        )
        ns.flaky_out.write_text(render_flaky(records, ns.repo_url), encoding="utf-8")
    if should_file(verdicts):
        ns.out.write_text(body, encoding="utf-8")
    else:
        print("no regression reproduced on rerun")
    return 0


def selftest() -> None:
    entry = Entry("/a.html", "x", "FAIL")
    timeout = Entry("/b.html", "", "TIMEOUT")
    failing: Outcomes = {
        ("/a.html", ""): "OK",
        ("/a.html", "x"): "FAIL",
        ("/b.html", ""): "TIMEOUT",
    }
    passing: Outcomes = {
        ("/a.html", ""): "OK",
        ("/a.html", "x"): "PASS",
        ("/b.html", ""): "OK",
    }
    regression = Classified(Verdict.REGRESSION)
    assert entry_verdict(entry, [failing, failing], [passing, passing]) == regression
    assert entry_verdict(timeout, [failing, failing], [passing, passing]) == regression
    assert entry_verdict(entry, [failing, passing], [passing, passing]) == Classified(
        Verdict.FLAKY
    )
    assert entry_verdict(entry, [failing, failing], [failing, failing]) == Classified(
        Verdict.ALREADY_FAILING
    )
    assert entry_verdict(entry, [failing, failing], [failing, passing]) == Classified(
        Verdict.FLAKY
    )
    assert entry_verdict(entry, [failing, failing], [passing, None]) == Classified(
        Verdict.UNVERIFIED, Reason.OLD_RERUN_FAILED
    )
    assert entry_verdict(entry, [failing, None], [passing, passing]) == Classified(
        Verdict.UNVERIFIED, Reason.NEW_RERUN_FAILED
    )
    file_ok_only: Outcomes = {("/a.html", ""): "OK"}
    file_error: Outcomes = {("/a.html", ""): "ERROR"}
    assert (
        entry_verdict(entry, [failing, failing], [file_ok_only, passing]).verdict
        is Verdict.UNVERIFIED
    )
    assert (
        entry_verdict(entry, [failing, failing], [file_error, file_error]).verdict
        is Verdict.ALREADY_FAILING
    )
    assert (
        entry_verdict(entry, [file_error, file_error], [passing, passing]) == regression
    )
    skipped: Outcomes = {("/a.html", ""): "OK", ("/a.html", "x"): "SKIP"}
    assert entry_verdict(entry, [failing, failing], [skipped, skipped]) == Classified(
        Verdict.UNVERIFIED, Reason.OLD_RERUN_FAILED
    )
    assert (
        entry_verdict(
            timeout, [{("/b.html", ""): "SKIP"}] * 2, [passing, passing]
        ).verdict
        is Verdict.UNVERIFIED
    )
    assert file_verdicts(
        [entry, Entry("/a.html", "y", "FAIL")],
        {"/a.html"},
        True,
        [{**failing, ("/a.html", "y"): "PASS"}, {**failing, ("/a.html", "y"): "PASS"}],
        [passing, passing],
    ) == {"/a.html": regression}
    assert file_verdicts([entry], set(), True, [], []) == {
        "/a.html": Classified(Verdict.UNVERIFIED, Reason.OTHER_LANE)
    }
    assert file_verdicts([entry], {"/a.html"}, False, [], []) == {
        "/a.html": Classified(Verdict.UNVERIFIED, Reason.TOO_MANY)
    }
    assert rerun_paths([Entry("/c.html?x=1", "", "ERROR"), entry], {"/c.html?x=1"}) == [
        "c.html"
    ]
    many = [
        Entry(f"/{index}.html", "", "ERROR") for index in range(MAX_RERUN_FILES + 1)
    ]
    assert rerun_paths(many, {e.test for e in many}) == []
    assert not should_file({"/a.html": Classified(Verdict.FLAKY)})
    assert should_file({"/a.html": regression})
    diff = {"sha": "new", "previous_sha": "old"}
    contexts = {"/a.html": Context("harness-5", "OK", "assert `x`")}
    body = render(diff, [entry], contexts, {"/a.html": regression}, "R", "U")
    assert "- `/a.html`: OK · 1 regressed subtests · harness-5 · `assert 'x'`" in body
    assert "R/compare/old...new" in body
    result = {
        "test": "/a.html",
        "status": "OK",
        "message": None,
        "subtests": [
            {"name": "w", "status": "FAIL", "message": "old failure"},
            {"name": "x", "status": "FAIL", "message": "new failure"},
        ],
    }
    assert context_of(result, "harness-1", {"x"}).message == "new failure"
    flaky = {
        "/a.html": Classified(Verdict.FLAKY),
        "/b.html": regression,
        "/c.html": Classified(Verdict.ALREADY_FAILING),
    }
    first = update_flaky({}, flaky, contexts, "sha1", "2026-12-07")
    assert (
        set(first) == {"/a.html", "/c.html"}
        and first["/a.html"].message == "assert `x`"
    )
    flaky_body = render_flaky(first, "R")
    assert read_flaky_data(flaky_body) == first
    assert (
        "| 1 | `/a.html` | 2026-12-07 [`sha1`](R/commit/sha1) | assert 'x' |"
        in flaky_body
    )
    second = update_flaky(
        read_flaky_data(flaky_body),
        {"/a.html": Classified(Verdict.FLAKY)},
        {},
        "sha2",
        "2026-12-08",
    )
    assert second["/a.html"] == FlakyRecord(2, "sha1", "sha2", "2026-12-08", "")
    assert render_flaky(second, "R").index("`/a.html`") < render_flaky(
        second, "R"
    ).index("`/c.html`")
    assert first_line("one\ntwo") == "one"
    assert len(first_line("x" * 500)) == MESSAGE_CHARS
