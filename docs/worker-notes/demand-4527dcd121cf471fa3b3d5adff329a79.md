I will expose the core covariance matrix through the C API and preserve its exact bits.
I will add unit, replay, and C smoke coverage without changing fixtures or generators.
I will verify the replay test detects an upper-triangle mutation, restore it, and run the repository gate.
The launcher handles commits; I will leave the required files correct on disk.
The tests first failed to compile for the missing export; the wrapper, replay comparisons, header, smoke checks and docs are now written. Next I will run focused tests and the upper-triangle mutation experiment.
Focused C API unit, replay and thread tests passed. Mutation check: zeroing upper-triangle entries made --test replay fail (exit 101, matrix differences); correct code restored. This result should be included in the launcher commit message. Next: full gate.
Completed: tools/gate.sh exited 0 with final line gate: green; C99 smoke passed 265 checks, C++11 header and static/shared examples passed. Diff whitespace check passed. All requested code and tests are written, mutation restored, and files are ready for the launcher to commit.
