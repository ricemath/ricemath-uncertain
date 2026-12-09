"""Check .github/workflows/npm.yml: a manual run is a dry run, a publish needs a tag and environment npm.

Rules:
  - a step that runs `npm publish` without `--dry-run` runs only on a tag
    (the job or the step has an `if:` with github.ref_type == 'tag');
  - the job that publishes has `environment: npm`;
  - the tag pattern is `npm-v*`;
  - the tag is checked against the version of wasm/js/package.json;
  - every `uses:` is pinned by a 40-character commit sha.

Standard library only. Usage: check_npm_workflow.py FILE | check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

TAG_IF = "github.ref_type == 'tag'"
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP = re.compile(r"^      - ")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED = re.compile(r"[^@\s]+@[0-9a-f]{40}")
TAGS = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")


def jobs_of(lines):
    """Map each job name to (header line number, [(line number, text)])."""
    jobs, name, in_jobs = {}, None, False
    for number, line in enumerate(lines, 1):
        if line.startswith("jobs:"):
            in_jobs = True
        elif line[:1] not in ("", " ", "#"):
            in_jobs = False
        if not in_jobs:
            continue
        header = JOB.match(line)
        if header:
            name = header[1]
            jobs[name] = (number, [])
        elif name is not None:
            jobs[name][1].append((number, line))
    return jobs


def condition(lines, indent):
    """Return the text of the last `if:` at this indent, or ''."""
    found = [re.match(rf"^{' ' * indent}if:\s*(.*)$", line) for line in lines]
    values = [match[1] for match in found if match]
    return values[-1] if values else ""


def step_condition(lines):
    """Return the `if:` of the step that holds the last line of `lines`."""
    starts = [i for i, line in enumerate(lines) if STEP.match(line)]
    return condition(lines[starts[-1]:] if starts else [], 8)


def has_npm_environment(lines):
    """Return True when the job names environment npm, inline or as a block."""
    for index, line in enumerate(lines):
        if re.match(r"^    environment:\s*'?npm'?\s*$", line):
            return True
        if re.match(r"^    environment:\s*$", line) and index + 1 < len(lines):
            if re.match(r"^      name:\s*'?npm'?\s*$", lines[index + 1]):
                return True
    return False


def is_real_publish(line):
    """Return True for an executable `npm publish` that is not a dry run."""
    code = line.strip()
    return "npm publish" in code and not code.startswith("#") and "--dry-run" not in code


def publish_problems(name, number, body):
    """Return (line, message) pairs for the publish steps of one job."""
    lines = [text for _, text in body]
    job_if = condition(lines, 4)
    problems = []
    publishing = False
    for index, (line_no, text) in enumerate(body):
        if not is_real_publish(text):
            continue
        publishing = True
        step_if = step_condition(lines[: index + 1])
        if TAG_IF not in job_if and TAG_IF not in step_if:
            problems.append((line_no, "npm publish without --dry-run can run on workflow_dispatch"))
    if publishing and not has_npm_environment(lines):
        problems.append((number, f"job {name} publishes but has no environment: npm"))
    return problems


def tag_problems(lines):
    """Return (line, message) pairs for a tag pattern other than npm-v*."""
    for number, line in enumerate(lines, 1):
        found = TAGS.match(line)
        if found:
            values = [v.strip().strip("'\"") for v in found[1].split(",") if v.strip()]
            return [] if values == ["npm-v*"] else [(number, "tag pattern must be npm-v*")]
    return [(1, "tag pattern must be npm-v*: no tags line found")]


def pin_problems(lines):
    """Return (line, message) pairs for every action not pinned by a 40-character sha."""
    problems = []
    for number, line in enumerate(lines, 1):
        found = USES.match(line)
        if found and not PINNED.fullmatch(found[1]):
            problems.append((number, f"action is not pinned by a 40-character sha: {found[1]}"))
    return problems


def check(text, name):
    """Return one `name:line: message` string per problem."""
    lines = text.splitlines()
    found = tag_problems(lines) + pin_problems(lines)
    for job_name, (number, body) in jobs_of(lines).items():
        found += publish_problems(job_name, number, body)
    if "npm-v$" not in text or "wasm/js/package.json" not in text:
        found.append((1, "tag/version check missing: compare the tag with npm-v plus the package version"))
    return [f"{name}:{line_no}: {message}" for line_no, message in sorted(found)]


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  test:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: check the tag against the package version
        if: github.ref_type == 'tag'
        run: |
          test "$GITHUB_REF_NAME" = "npm-v$(node -p 'require("./wasm/js/package.json").version')"
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: test
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment:
      name: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

CASES = [
    ("good file", GOOD, None),
    ("publish runs on dispatch",
     GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "", 1),
     "without --dry-run can run on workflow_dispatch"),
    ("publish job without environment",
     GOOD.replace("    environment:\n      name: npm\n", "", 1),
     "has no environment: npm"),
    ("tag pattern not npm-v*",
     GOOD.replace("tags: ['npm-v*']", "tags: ['v*']", 1),
     "tag pattern must be npm-v*"),
    ("tag/version check missing",
     GOOD.replace("npm-v$(node", "v$(node"),
     "tag/version check missing"),
    ("action not pinned by sha",
     GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4", 1),
     "not pinned by a 40-character sha"),
]


def self_test():
    """Run every case; return 0 when each gives the expected result."""
    failed = 0
    for label, text, expected in CASES:
        problems = check(text, "<self-test>")
        if expected is None:
            ok = problems == []
        else:
            ok = any(expected in p and "<self-test>:" in p for p in problems)
        if not ok:
            failed += 1
            print(f"self-test FAILED: {label}: {problems}", file=sys.stderr)
    if failed:
        return 1
    print(f"self-test ok: {len(CASES)} cases")
    return 0


def main(argv):
    """Run the self-test with --self-test, else check the file named in argv."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    problems = check(Path(argv[0]).read_text(encoding="utf-8"), argv[0])
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print(f"{argv[0]}: npm workflow check ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
