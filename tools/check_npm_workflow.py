"""Check .github/workflows/npm.yml: a publish needs a tag and environment npm.

Rules: a `npm publish` without --dry-run runs only on a tag; its job names
environment npm; the tag pattern is npm-v*; the tag is compared with the
package version; every action is pinned by a sha (see check_action_pins.py).
Standard library only. Usage: check_npm_workflow.py FILE | --self-test
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_action_pins import check as check_pins

TAG_IF = "github.ref_type == 'tag'"
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
TAGS = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")


def jobs_of(lines: list[str]) -> dict[str, tuple[int, list[tuple[int, str]]]]:
    """Map each job name to (header line number, [(line number, text)])."""
    jobs: dict[str, tuple[int, list[tuple[int, str]]]] = {}
    name: str | None = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        in_jobs = in_jobs or line.startswith("jobs:")
        if in_jobs and line[:1] not in ("", " ", "#") and not line.startswith("jobs:"):
            in_jobs = False
        header = JOB.match(line) if in_jobs else None
        if header:
            name = header[1]
            jobs[name] = (number, [])
        elif in_jobs and name is not None:
            jobs[name][1].append((number, line))
    return jobs


def if_value(lines: list[str], indent: int) -> str:
    """Return the last `if:` value written at this indent, or ''."""
    pattern = re.compile(rf"^{' ' * indent}if:\s*(.*)$")
    values = [m[1] for m in (pattern.match(x) for x in lines) if m]
    return values[-1] if values else ""


def publish_problems(name: str, number: int, body: list[tuple[int, str]]) -> list[tuple[int, str]]:
    """Return (line, message) pairs for the non-dry-run publish lines of one job."""
    lines = [text for _, text in body]
    job_if = if_value(lines, 4)
    problems: list[tuple[int, str]] = []
    publishing = False
    for index, (line_no, text) in enumerate(body):
        code = text.strip()
        if "npm publish" not in code or code.startswith("#") or "--dry-run" in code:
            continue
        publishing = True
        starts = [i for i in range(index + 1) if lines[i].startswith("      - ")]
        step_if = if_value(lines[starts[-1] :], 8) if starts else ""
        if TAG_IF not in job_if and TAG_IF not in step_if:
            problems.append((line_no, "npm publish without --dry-run can run on workflow_dispatch"))
    has_env = any(
        re.match(r"^    environment:\s*(name:\s*)?'?npm'?\s*$", x)
        or (re.match(r"^      name:\s*'?npm'?\s*$", x) and i and lines[i - 1] == "    environment:")
        for i, x in enumerate(lines)
    )
    if publishing and not has_env:
        problems.append((number, f"job {name} publishes but has no environment: npm"))
    return problems


def tag_problems(lines: list[str]) -> list[tuple[int, str]]:
    """Return (line, message) pairs when the push tags are not exactly npm-v*."""
    for number, line in enumerate(lines, 1):
        found = TAGS.match(line)
        if found:
            values = [v.strip().strip("'\"") for v in found[1].split(",")]
            return [] if values == ["npm-v*"] else [(number, "tag pattern must be npm-v*")]
    return [(1, "tag pattern must be npm-v*: no tags line found")]


def check(text: str, name: str) -> list[str]:
    """Return one `name:line: message` string per problem."""
    lines = text.splitlines()
    found = tag_problems(lines)
    for job_name, (number, body) in jobs_of(lines).items():
        found += publish_problems(job_name, number, body)
    if "npm-v$" not in text or "wasm/js/package.json" not in text:
        found.append(
            (1, "tag/version check missing: compare the tag with npm-v plus the package version")
        )
    out = [f"{name}:{n}: {m}" for n, m in sorted(found)]
    return out + check_pins(name, text)


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
jobs:
  test:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag check
        if: github.ref_type == 'tag'
        run: |
          v=$(node -p "require('./wasm/js/package.json').version")
          test "$GITHUB_REF_NAME" = "npm-v$v"
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment:
      name: npm
    steps:
      - run: npm publish --provenance --access public
"""

CASES: list[tuple[str, str, str | None]] = [
    ("good file", GOOD, None),
    (
        "publish on dispatch",
        GOOD.replace(
            "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""
        ),
        "can run on workflow_dispatch",
    ),
    (
        "no environment",
        GOOD.replace("    environment:\n      name: npm\n", ""),
        "has no environment: npm",
    ),
    (
        "tag pattern",
        GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "tag pattern must be npm-v*",
    ),
    (
        "tag check missing",
        GOOD.replace('"npm-v$v"', '"v$v"'),
        "tag/version check missing",
    ),
    (
        "unpinned action",
        GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683", "@v4"),
        "40-character",
    ),
]


def self_test() -> int:
    """Return 0 when every case gives its expected result, else 1."""
    failed = []
    for label, text, expected in CASES:
        problems = check(text, "<self-test>")
        if expected is None:
            if problems:
                failed.append(label)
        elif not any(expected in p for p in problems):
            failed.append(label)
    if failed:
        print(f"self-test failed: {failed}", file=sys.stderr)
        return 1
    print(f"self-test ok: {len(CASES)} cases")
    return 0


def main(argv: list[str]) -> int:
    """Run --self-test, or check the workflow file named in argv."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    problems = check(Path(argv[0]).read_text(encoding="utf-8"), argv[0])
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
