# Binding checks for 0b44ee5

The test checkout used commit `0b44ee566990f307e30d34e0817eeaa7176e308b`. The commands ran serially with
`taskset -c 0` and `CARGO_BUILD_JOBS=1` using a shared Cargo target.
Release binaries were built from this checkout.

| Binding | Passed | Log |
| --- | ---: | --- |
| Python | 97 | [pytest](python.log) |
| Java | 26 | [Maven](java.log) |
| Native and WASI | 42 | [Bun](node.log) |

All tests passed. The Bun contract tests intentionally submitted invalid
rules, which produced diagnostics. The logs include the local build paths.
