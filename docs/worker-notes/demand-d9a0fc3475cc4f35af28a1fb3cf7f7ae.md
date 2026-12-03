# Worker notes: UNCERTAIN-CI-RUNS-THE-GATE-SCRIPT
- Gate error: "required tool perlcritic is not installed". tools/gate.sh already requires it; .github/workflows/gate-setup.sh installs libperl-critic-perl in CI.
- Plan: run .github/workflows/gate-prerequisites.mjs (the node tests) to find the one failing test; fix the cause in the repo, not the gate.
