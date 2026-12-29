I will inspect the CI image reference and changelog context, then replace the gate image digest and add one changelog line.
I will search for the old digest, preserving the release workflow as directed.
I will run focused workflow and changelog checks because the full gate exceeds the session limit.
The CI workflow now pins the requested digest, and CHANGELOG.md has one Unreleased entry.
The initial note write failed because docs/worker-notes did not exist; I created the folder and wrote the note.
Next I will verify no old digest remains, the release workflow is unchanged, and the patch has no whitespace errors.
Focused checks passed: old digest is absent, ci.yml changes only its image digest, release-ci.yml is unchanged, and git diff --check is clean.
I did not run tools/gate.sh because the session budget explicitly forbids its 23-minute median run; the factory runs it after this task.
Task edits are complete; stop here.
