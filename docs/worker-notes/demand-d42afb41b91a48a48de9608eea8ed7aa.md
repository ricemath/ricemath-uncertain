I will preserve the existing MATLAB documentation and package acceptance criteria.
I will resolve the retained README merge conflict while preserving both bindings.
I will reduce the MATLAB/package implementation to the 400-line budget.
I will run focused Octave tests and tools/gate.sh, recording any remaining failure.
Focused Octave docs and package tests passed; simplified package copying with built-in copyfile and removed redundant checks, reducing the reported 423 lines to 397 including the README addition. README already contains both binding additions without conflict markers. Running the full gate next.
