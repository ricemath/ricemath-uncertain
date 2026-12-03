Merge of dev-003 into the branch: one conflict, tools/gate.sh, Perl perl -c/podchecker step.
The branch gate requires every tool up front (require_tool) and has no skip paths; dev-003 added skip guards (phave, SKIPPED).
Resolved by keeping the branch's strict form, since the rest of the merged file is strict and phave is not defined here.
No conflict markers remain. Bash syntax check was not allowed to run in this session.
