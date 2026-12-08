# demand-36e6fecd562a434a9ca6ad27e927e5f6 (post-check fix attempt)

- Fix pyright reportArgumentType in tools/oracle/gen_cases_math.py:106: annotate a, b as dict[str, object] and args as list[dict[str, object]].
- Annotation only: no runtime change, generated output unchanged; generator has no MANIFEST sha line.
- ruff check with tools/lint/ruff.toml: clean. tools/gate.sh: GATE GREEN.
- Done.
