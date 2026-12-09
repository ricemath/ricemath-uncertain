#!/usr/bin/env python3
"""Check .github/workflows/npm.yml.

Rules:
  - a step that runs `npm publish` without `--dry-run` runs only on a tag
    (its job or its step has `if:` with github.ref_type == 'tag');
  - the job that publishes has `environment: npm`;
  - the tag pattern is `npm-v*`;
  - the tag is checked against the version of wasm/js/package.json;
  - every `uses:` is pinned by a 40-character commit sha.

Standard library only. Usage: check_npm_workflow.py FILE | check_npm_workflow.py --self-test
"""
import re
import sys

TAG_IF = "github.ref_type == 'tag'"
TAG_RULE = "tag pattern must be npm-v*"


def check(text, name):
    lines = text.splitlines()
    problems = []

    def fail(number, message):
        problems.append(f"{name}:{number}: {message}")

    # Split the jobs section into job blocks: (job name, header line, [(line no, text)]).
    jobs = []
    in_jobs = False
    current = None
    for number, line in enumerate(lines, 1):
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if in_jobs and re.match(r"^\S", line):
            in_jobs = False
        if not in_jobs:
            continue
        header = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if header:
            current = {"name": header[1], "no": number, "lines": []}
            jobs.append(current)
        elif current is not None:
            current["lines"].append((number, line))

    for job in jobs:
        body = job["lines"]
        job_if = ""
        environment = None
        for index, (number, line) in enumerate(body):
            found = re.match(r"^    if:\s*(.*)$", line)
            if found:
                job_if = found[1]
            found = re.match(r"^    environment:\s*(.*)$", line)
            if found:
                value = found[1].strip().strip("'\"")
                if value == "" and index + 1 < len(body):
                    nxt = re.match(r"^      name:\s*(\S+)\s*$", body[index + 1][1])
                    value = nxt[1].strip("'\"") if nxt else ""
                environment = value
        # Each step starts at a line "      - ".
        steps = []
        for number, line in body:
            if re.match(r"^      - ", line):
                steps.append({"lines": [(number, line)]})
            elif steps:
                steps[-1]["lines"].append((number, line))
        for step in steps:
            step_if = ""
            for number, line in step["lines"]:
                found = re.match(r"^        if:\s*(.*)$", line)
                if found:
                    step_if = found[1]
            for number, line in step["lines"]:
                if line.lstrip().startswith("#") or not re.search(r"\bnpm publish\b", line):
                    continue
                if "--dry-run" in line:
                    continue
                if TAG_IF not in job_if and TAG_IF not in step_if:
                    fail(number, "npm publish without --dry-run can run on workflow_dispatch")
                if environment != "npm":
                    fail(job["no"], f"job {job['name']} publishes but has no environment: npm")

    # Tag pattern on the push trigger.
    tag_values = None
    tag_no = 1
    for number, line in enumerate(lines, 1):
        found = re.match(r"^\s*tags:\s*\[(.*)\]\s*$", line)
        if found:
            tag_values = [v.strip().strip("'\"") for v in found[1].split(",") if v.strip()]
            tag_no = number
            break
    if not tag_values or any(v != "npm-v*" for v in tag_values):
        fail(tag_no, TAG_RULE)

    # Tag/version check: the script compares the tag with npm-v and the package version.
    if "wasm/js/package.json" not in text or "npm-v$" not in text:
        fail(1, "tag/version check missing: the tag must equal npm-v plus the version of wasm/js/package.json")

    # Every action is pinned by a full commit sha.
    for number, line in enumerate(lines, 1):
        found = re.match(r"^\s*(?:-\s+)?uses:\s*(\S+)", line)
        if found and not re.fullmatch(r"[^@\s]+@[0-9a-f]{40}", found[1]):
            fail(number, f"action is not pinned by a 40-character sha: {found[1]}")

    return problems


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
    environment: npm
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
     GOOD.replace("    environment: npm\n", "", 1),
     "has no environment: npm"),
    ("tag pattern not npm-v*",
     GOOD.replace("tags: ['npm-v*']", "tags: ['v*']", 1),
     TAG_RULE),
    ("tag/version check missing",
     GOOD.replace("wasm/js/package.json", "other/package.json"),
     "tag/version check missing"),
    ("action not pinned by sha",
     GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4", 1),
     "not pinned by a 40-character sha"),
]


def self_test():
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
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    problems = check(text, path)
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print(f"{path}: npm workflow check ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
