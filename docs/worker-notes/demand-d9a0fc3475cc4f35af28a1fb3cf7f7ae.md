# Worker notes: UNCERTAIN-CI-RUNS-THE-GATE-SCRIPT
- Gate error: "required tool perlcritic is not installed". tools/gate.sh already requires it; .github/workflows/gate-setup.sh installs libperl-critic-perl in CI.
- Checked: perlcritic is in gate.sh's tool list, in gate-prerequisites.mjs's tool list, in gate-setup.sh (libperl-critic-perl) and perl/.perlcriticrc exists. All consistent; no repo defect found.
- The sandbox refused `node --test` (needs approval), so the prerequisite tests were not run here; not retried.
- Result: the red gate is a missing tool on this machine, not a repo fault. No source change; gate not weakened.
- Plan (original): run .github/workflows/gate-prerequisites.mjs (the node tests) to find the one failing test; fix the cause in the repo, not the gate.
