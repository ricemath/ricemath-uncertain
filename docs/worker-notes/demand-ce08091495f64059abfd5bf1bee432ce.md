I will inspect the Ada math change and the project rules.
I will reduce the author change to the 400-line budget through reuse and concise structure.
I will preserve the math behavior and fixture coverage, then run the Ada tests and project gate.
The existing math port and replay are present; the overage is in repeated declarations, dispatch tables, and test scaffolding. I will consolidate these while keeping fixture and boundary coverage.
The focused build is running. I replaced redundant numeric conversions with the existing Of_64 helper; next I will remove duplicated replay dispatch scaffolding.
