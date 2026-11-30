I will expose the core covariance matrix through the C API and preserve its exact bits.
I will add unit, replay, and C smoke coverage without changing fixtures or generators.
I will verify the replay test detects an upper-triangle mutation, restore it, and run the repository gate.
The launcher handles commits; I will leave the required files correct on disk.
The tests first failed to compile for the missing export; the wrapper, replay comparisons, header, smoke checks and docs are now written. Next I will run focused tests and the upper-triangle mutation experiment.
