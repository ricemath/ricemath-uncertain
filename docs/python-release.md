# Python release of pyrmathuncertain

The workflow `.github/workflows/wheels.yml` builds the wheels of `pyrmathuncertain` and, on a
`py-v*` tag, publishes them to PyPI. The Rust tag `v*` (for example `v0.1.0`) does not start
this workflow.

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals
`version` in the root `Cargo.toml`. The gate fails when they differ. The first PyPI release is
0.1.1, and its tag is `py-v0.1.1`.

## Before the first release: the trusted publisher

The publish job uses PyPI trusted publishing (OpenID Connect). It has no token and no secret.
The owner must register the trusted publisher on PyPI first, with these fields:

| Field            | Value                  |
|------------------|------------------------|
| PyPI project     | `pyrmathuncertain`     |
| Owner            | `ricemath`             |
| Repository       | `ricemath-uncertain`   |
| Workflow name    | `wheels.yml`           |
| Environment name | `pypi`                 |

Make the GitHub environment `pypi` in the repository `ricemath/ricemath-uncertain` too.
Without the trusted publisher, the publish job fails.

## How to cut a release

1. Set `version` in `python/pyproject.toml` to the crate version `X.Y.Z` of the root `Cargo.toml`.
2. Merge the change to `main`.
3. Push the tag `py-vX.Y.Z` on `main`: `git tag py-vX.Y.Z` and `git push origin py-vX.Y.Z`.
4. The job `wheels` builds and tests a wheel for each platform.
5. The job `publish` starts only on a `py-v*` tag, after `wheels`. It downloads all `wheels-*`
   artifacts into `dist`. It stops with an error if the `python/pyproject.toml` version is not
   the tag without `py-v`, or if a file in `dist` does not start with `pyrmathuncertain-`. Then
   it uploads `dist` to PyPI.

A run started by hand (`workflow_dispatch`) builds the wheels only. It publishes nothing.

The gate (`tools/gate.sh`) runs `tools/check_wheels_workflow.py`. It checks the trigger, the
job order, the `id-token` permission, the version check and the commit pins of `wheels.yml`.
