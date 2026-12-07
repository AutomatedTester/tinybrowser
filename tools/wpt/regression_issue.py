"""Regression issue for a `main` run: context from the chunk reports, and a
recheck verdict from rerunning the regressed harness-lane files at the new and
the previous commit."""

from __future__ import annotations

import argparse
import json
from dataclasses import dataclass
from enum import Enum
from pathlib import Path

HARNESS_REPORT_PREFIX = "wpt-report-harness-"
MESSAGE_CHARS = 160
LISTED_FILES = 50


class Verdict(Enum):
    REPRODUCED = "reproduced"
    BASELINE_NOT_RECHECKED = "baseline not rechecked"
    NOT_RECHECKED = "not rechecked"
    FAILS_AT_BOTH = "fails at both commits"
    FLAKY = "flaky"


REPORTED = (Verdict.REPRODUCED, Verdict.BASELINE_NOT_RECHECKED, Verdict.NOT_RECHECKED)
VERDICT_ORDER = (
    Verdict.REPRODUCED,
    Verdict.BASELINE_NOT_RECHECKED,
    Verdict.NOT_RECHECKED,
    Verdict.FAILS_AT_BOTH,
    Verdict.FLAKY,
)
SECTION_TITLES = {
    Verdict.REPRODUCED: "Reproduced: fail on every rerun at the new commit, pass on every rerun at the previous one",
    Verdict.BASELINE_NOT_RECHECKED: "Reproduced at the new commit; the previous commit's binary was unavailable",
    Verdict.NOT_RECHECKED: "Not rechecked (WebDriver or test262 lane)",
    Verdict.FAILS_AT_BOTH: "Fails at both commits on rerun (the previous run passed by chance)",
    Verdict.FLAKY: "Flaky: passed on at least one rerun at the new commit",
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


def context_of(result: dict, chunk: str) -> Context:
    message = result.get("message") or ""
    if not message:
        for subtest in result.get("subtests") or []:
            if subtest["status"] != "PASS" and subtest.get("message"):
                message = subtest["message"]
                break
    return Context(chunk, result["status"], first_line(message))


def chunk_contexts(reports: Path) -> dict[str, Context]:
    contexts: dict[str, Context] = {}
    for path in sorted(reports.glob("*.json")):
        chunk = path.stem.removeprefix("wpt-report-")
        for result in read_results(path):
            contexts[result["test"]] = context_of(result, chunk)
    return contexts


def harness_lane_tests(reports: Path) -> set[str]:
    tests: set[str] = set()
    for path in reports.glob(f"{HARNESS_REPORT_PREFIX}*.json"):
        tests.update(result["test"] for result in read_results(path))
    return tests


def rerun_path(test: str) -> str:
    return test.split("?", 1)[0].lstrip("/")


def rerun_paths(entries: list[Entry], harness_tests: set[str]) -> list[str]:
    return sorted(
        {rerun_path(entry.test) for entry in entries if entry.test in harness_tests}
    )


def is_failing(status: str) -> bool:
    return status not in ("PASS", "OK")


def rerun_status(run: Outcomes, entry: Entry) -> str | None:
    file_status = run.get((entry.test, ""))
    if file_status is None:
        return None
    return run.get((entry.test, entry.subtest), file_status)


def entry_verdict(
    entry: Entry, new_runs: list[Outcomes], old_runs: list[Outcomes]
) -> Verdict:
    new = [
        status for run in new_runs if (status := rerun_status(run, entry)) is not None
    ]
    if not new_runs or len(new) != len(new_runs):
        return Verdict.NOT_RECHECKED
    if not all(is_failing(status) for status in new):
        return Verdict.FLAKY
    old = [
        status for run in old_runs if (status := rerun_status(run, entry)) is not None
    ]
    if not old_runs or len(old) != len(old_runs):
        return Verdict.BASELINE_NOT_RECHECKED
    if all(not is_failing(status) for status in old):
        return Verdict.REPRODUCED
    if all(is_failing(status) for status in old):
        return Verdict.FAILS_AT_BOTH
    return Verdict.FLAKY


def file_verdicts(
    entries: list[Entry], new_runs: list[Outcomes], old_runs: list[Outcomes]
) -> dict[str, Verdict]:
    verdicts: dict[str, Verdict] = {}
    for entry in entries:
        verdict = entry_verdict(entry, new_runs, old_runs)
        current = verdicts.get(entry.test)
        if current is None or VERDICT_ORDER.index(verdict) < VERDICT_ORDER.index(
            current
        ):
            verdicts[entry.test] = verdict
    return verdicts


def render(
    diff: dict,
    entries: list[Entry],
    contexts: dict[str, Context],
    verdicts: dict[str, Verdict],
    repo_url: str,
    run_url: str,
) -> str | None:
    if not any(verdict in REPORTED for verdict in verdicts.values()):
        return None
    sha = diff["sha"]
    previous = diff.get("previous_sha")
    lines = ["## WPT regressions on `main`", "", f"- Commit: `{sha}`"]
    if previous:
        lines.append(f"- Previous scored commit: `{previous}`")
        lines.append(f"- Commit range: {repo_url}/compare/{previous}...{sha}")
    lines.append(f"- Run: {run_url}")
    lines.append("")
    lines.append(
        "Regressed harness-lane files were rerun twice at the new and the previous commit. "
        "Each line shows the file status, the regressed subtest count, the CI chunk, "
        "and the first failure message."
    )
    subtests: dict[str, int] = {}
    for entry in entries:
        subtests[entry.test] = subtests.get(entry.test, 0) + (1 if entry.subtest else 0)
    for verdict in VERDICT_ORDER:
        tests = sorted(test for test, value in verdicts.items() if value is verdict)
        if not tests:
            continue
        lines.append("")
        lines.append(f"### {SECTION_TITLES[verdict]} ({len(tests)})")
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
            lines.append(f"- `{test}`: {' · '.join(parts)}")
        if len(tests) > LISTED_FILES:
            lines.append(f"- and {len(tests) - LISTED_FILES} more; see the run.")
    lines.append("")
    lines.append(
        "The job summary of the run has the full diff. CI opens or updates this issue and closes nothing."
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
    parser.add_argument("--out", required=True, type=Path)
    ns = parser.parse_args(argv)
    diff = json.loads(ns.diff.read_text(encoding="utf-8"))
    entries = load_entries(diff)
    harness_tests = harness_lane_tests(ns.reports)
    new_runs = [outcomes(read_results(path)) for path in ns.new]
    old_runs = [outcomes(read_results(path)) for path in ns.old]
    verdicts = {
        test: verdict if test in harness_tests else Verdict.NOT_RECHECKED
        for test, verdict in file_verdicts(entries, new_runs, old_runs).items()
    }
    body = render(
        diff, entries, chunk_contexts(ns.reports), verdicts, ns.repo_url, ns.run_url
    )
    if body is None:
        print("no regression reproduced on rerun")
        return 0
    ns.out.write_text(body, encoding="utf-8")
    return 0


def selftest() -> None:
    entry = Entry("/a.html", "x", "FAIL")
    timeout = Entry("/b.html", "", "TIMEOUT")
    failing = {
        ("/a.html", ""): "OK",
        ("/a.html", "x"): "FAIL",
        ("/b.html", ""): "TIMEOUT",
    }
    passing = {("/a.html", ""): "OK", ("/a.html", "x"): "PASS", ("/b.html", ""): "OK"}
    assert (
        entry_verdict(entry, [failing, failing], [passing, passing])
        is Verdict.REPRODUCED
    )
    assert (
        entry_verdict(timeout, [failing, failing], [passing, passing])
        is Verdict.REPRODUCED
    )
    assert entry_verdict(entry, [failing, passing], [passing, passing]) is Verdict.FLAKY
    assert (
        entry_verdict(entry, [failing, failing], [failing, failing])
        is Verdict.FAILS_AT_BOTH
    )
    assert entry_verdict(entry, [failing, failing], [failing, passing]) is Verdict.FLAKY
    assert (
        entry_verdict(entry, [failing, failing], []) is Verdict.BASELINE_NOT_RECHECKED
    )
    assert entry_verdict(entry, [], []) is Verdict.NOT_RECHECKED
    assert entry_verdict(entry, [failing, {}], []) is Verdict.NOT_RECHECKED
    assert (
        entry_verdict(entry, [failing], [{("/a.html", ""): "OK"}]) is Verdict.REPRODUCED
    )
    assert (
        entry_verdict(entry, [failing], [{("/a.html", ""): "ERROR"}])
        is Verdict.FAILS_AT_BOTH
    )
    assert (
        entry_verdict(entry, [{("/a.html", ""): "ERROR"}], [passing])
        is Verdict.REPRODUCED
    )
    assert file_verdicts(
        [entry, Entry("/a.html", "y", "FAIL")],
        [{**failing, ("/a.html", "y"): "PASS"}],
        [passing],
    ) == {"/a.html": Verdict.REPRODUCED}
    assert rerun_paths([Entry("/c.html?x=1", "", "ERROR"), entry], {"/c.html?x=1"}) == [
        "c.html"
    ]
    diff = {"sha": "new", "previous_sha": "old"}
    contexts = {"/a.html": Context("harness-5", "OK", "assert `x`")}
    assert render(diff, [entry], contexts, {"/a.html": Verdict.FLAKY}, "R", "U") is None
    body = render(diff, [entry], contexts, {"/a.html": Verdict.REPRODUCED}, "R", "U")
    assert body is not None
    assert "- `/a.html`: OK · 1 regressed subtests · harness-5 · `assert 'x'`" in body
    assert "R/compare/old...new" in body
    assert first_line("one\ntwo") == "one"
    assert len(first_line("x" * 500)) == MESSAGE_CHARS
