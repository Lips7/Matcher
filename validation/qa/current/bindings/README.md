# Binding QA — f2e4851

Commit: `f2e4851cdcdd96e85b62896f6cbcb73075220b47`
Worktree: `/workspace/scratch/flow/binding-current` (detached, clean after QA)

All builds and tests ran pinned to CPU 3 at nice 5 with `CARGO_BUILD_JOBS=1` and `CARGO_TARGET_DIR=/workspace/scratch/architecture/bind-target`. Touched the Rust build script and Python/Node/Java Cargo manifests in this detached worktree to force rebuilds.

Results: Python 97 passed; Java 26 passed; Bun native and wasm 42 passed, 0 failed. See the corresponding raw logs.

Java environment workaround: cached JDK package is missing the runtime's supported `--release` table and Maven failed with `release version 17 not supported`. Compiled and tested using Java 17 source/target settings, with the Java POM restored immediately after the run. This was an environment workaround; Java tests passed.
