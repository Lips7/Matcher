# Binding tests on 5036736

The detached checkout of `5036736ef197a0fe6dfa02d51fa673ab2f8e4652`
was clean after the tests. Build script and manifest timestamps were
refreshed to force new Rust builds with `CARGO_BUILD_JOBS=1`.
Testing started on CPU 4 at nice 4. The Bun build moved to CPU 2 once
the native measurements finished there.

| Binding | Passed | Log |
| --- | ---: | --- |
| Python | 97 | [pytest](python.log) |
| Java | 26 | [Maven](java.log) |
| Bun native and WebAssembly | 42 | [Bun](node.log) |

The cached JDK rejected `--release 17`. For the tests only, Maven used
source and target level 17. This covers compilation and the Java tests
on the host JDK. It does not check the JDK 17 API surface. The original
`matcher_java/pom.xml` was restored.
