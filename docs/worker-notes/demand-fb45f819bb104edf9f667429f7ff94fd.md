I will inspect the repository plan and generator lint findings, then refactor only the assigned generator and its lint baseline.
I will preserve arithmetic order and fixture data, updating only the permitted generator digest in the manifest.
I will run focused lint and fixture checks followed by the declared project gate.
The initial scan confirmed 47 findings; no fixture manifest or digest checker exists in this checkout. I split dispatch and skip rules, grouped skip comparison values, and removed the Python baseline entry.
