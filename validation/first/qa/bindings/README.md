# Binding checks for 950558c

The test checkout used commit `950558cec85368f6cb4493534f78d2acda9e5c1c`. The commands ran serially with
`taskset -c 0` and `CARGO_BUILD_JOBS=1` using a shared Cargo target.
Release binaries were built from this checkout.

| Binding | Passed | Log |
| --- | ---: | --- |
| Python | 97 | [pytest](python.log) |
| Java | 26 | [Maven](java.log) |
| Native and WASI | 42 | [Bun](node.log) |

All tests passed. The Bun contract tests intentionally submitted invalid
rules, which produced diagnostics. The logs include the local build paths.
