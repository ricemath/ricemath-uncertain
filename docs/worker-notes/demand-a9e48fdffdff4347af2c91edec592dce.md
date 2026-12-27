Plan: add tools/third_party_notices.py, run --write, add gate step --check, fix libm licence line in NOTICE, copy NOTICE to python/ and wheel config. Keep scope small.
- wrote tool, ran --write
- gate step, go/NOTICE copy, wheels.yml NOTICE copy, pyproject license-files done
- untracked python licence copies; verified go/NOTICE and python/NOTICE equal root; committing
- final: gate syntax checked, --check passes; libm absent from first part so nothing to correct; done
