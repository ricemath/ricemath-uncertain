Implement arithmetic oracle generators and seeded shared cases after checking repository scope and provenance.
Generate both committed fixture routes from licensed pinned Python tools, with provenance headers and tolerances.
Add Rust replay and header/count validation to the offline project gate, then measure maximum errors.
Keep the task plan unchanged and record verification results here for the launcher commit.
Added pinned generators and provenance metadata; generated 2,048 seeded cases and route O at 50 digits. Route X awaits a local uncertainties 3.2.4 installation; no network used.
First focused replay attempted: Cargo cannot unpack into read-only global cache; use a workspace-local Cargo home. uv also points to a read-only cache; inspect its cached uncertainties package before a local venv install. cargo-deny is not on PATH.
Route O replay passes all 2,048 cases in 0.05 seconds; largest scaled relative error 3.885780586188048e-16. Added reproduction documentation and explicit offline Rust header/count gate step. Full gate now running with local Cargo home.
Local uncertainties search found no copy. Installed pinned uncertainties 3.2.4 solely to generate required test fixtures under the network-for-tests exception; generated route X. Initial gate failure was the missing route X fixture, not an arithmetic discrepancy.
Full offline tools/gate.sh is green across std, no_std host, alloc-only, Clippy, and docs; microcontroller build is skipped because its target is not installed. Route X maximum scaled relative error is 6.661338147750939e-16; both routes and metadata check pass in 0.13 seconds. Checking byte-identical regeneration and cargo-deny licence audit next.
