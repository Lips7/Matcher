# Binding verification on 3218111

The pinned commit is `32181116b21cbbac82296ba3d358d7870b1743d4`. The detached checkout is `/workspace/scratch/horizon/binding-check`. The builds used CPU 3, nice 4, Cargo jobs 1, the locked dependencies, and release optimization. The build helper refreshed the modification times of the matcher library root, build scripts and package manifests. The logs identify the recompiled workspace crates by absolute path. No tracked source changes were needed.

## Running again

On this host use `bash /workspace/scratch/horizon/qa/3218111/bindings/run.sh` with the checkout clean at the pinned revision. This regenerates the logs using the cached tools and dependencies under `/workspace/scratch`. The runner checks both the revision and the clean worktree. Run verify.py separately to check existing logs against the artifacts before any later build reuses the same Cargo targets.

## Coverage

* Java used the complete OpenJDK 21.0.13 tree under `bind-java/dist` with Maven 3.9.16. This JDK supports the original `--release 17` setting in pom.xml. The tests loaded the newly built JNI library in `bind-java/release`. All 26 passed, and javap reported major class version 61. See java-build.log and java.log.
* Bun 1.5.0 and Node.js 24.22.3 each passed 42 cases in node.log. Each runtime exercised 21 native addon cases and 21 WASI cases.
* The generated Node loader prefers an optional debug module when present. To check the actual release modules, wasm-releases.sh copied the unmodified contract test into an isolated temporary directory with the release loaders and native addon. Both loader filenames held the SIMD release module in one run and the scalar release module in the next, without the debug file. Each runtime passed the same 42 cases with each release module. The hashes in wasm-releases.log match the two distinct outputs of the original build. This checks both implementations on this host. A real browser or non-SIMD machine was not used.
* Python uses the local CPython 3.12 environment from uv, maturin develop --release --locked and isolated pytest invocation. All 97 cases passed on CPython 3.12.14. The environment setup and compilation are recorded in python-env.log and python.log.
