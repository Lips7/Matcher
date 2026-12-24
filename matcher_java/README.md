# Matcher Java JNI Bindings

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/lips7/Matcher/test.yml)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)

Use Java 17 or newer. Add the following Maven dependency.

```xml
<dependency>
  <groupId>io.github.lips7</groupId>
  <artifactId>matcher</artifactId>
  <version>1.0.0</version>
</dependency>
```

The release JAR supports macOS on Apple Silicon, plus Linux (glibc) and Windows
on x86-64 and ARM64. It extracts the JVM's library to a private temporary directory.
Pass `--enable-native-access=ALL-UNNAMED` for classpath applications. If your
temporary directory disallows executable code, set `-Dmatcher.native.path` to
the absolute path of the matching library from the GitHub release.

See the [public matching contract](../matcher_rs/README.md) for query semantics.

## Build from source

Install stable Rust, JDK 17 or newer and just. Use the included Maven wrapper.

```shell
git clone https://github.com/Lips7/Matcher.git
cd Matcher
just build-java
```

Run `just test-java` to build and exercise the JNI library. Both Java recipes
write the selected native library path to `target/matcher-java.args` for VS Code.
Run `just build-java` again after switching backends or changing target directories.

Run `just package-java` to build the JNI library, run tests and package a local JAR. The JAR
contains only Java classes. From the repository root, start Java with
`java @target/matcher-java.args` followed by your classpath and main class.
The argument file enables native access for classpath libraries. When launching
without it, set `-Djava.library.path` to the JNI library directory and pass
`--enable-native-access=ALL-UNNAMED` for classpath use. For a named module,
grant access to the module that loads the JNI library.

Maven compiles with `--release 17`. A single newer JDK such as JDK 25 can build
and test the project locally. CI runs the tests on JDK 17.

## Usage

Use `Transform.NORMALIZE | Transform.DIACRITIC` to combine flags. See [Transform and expression semantics](../matcher_rs/README.md)
for their behavior and execution order.

### Matcher

The builder accepts globally unique unsigned 32-bit rule IDs represented by Java
`long`. The matcher owns native memory and supports try-with-resources.
Each build clears the builder, including when compilation fails. Invalid rules
and duplicate IDs are skipped with a warning on stderr. The first valid rule
for each ID wins. Building with no valid rules fails. IDs must fit an unsigned
32-bit integer and masks an unsigned 16-bit integer. Out-of-range values and
malformed text fail at the binding boundary. A malformed JSON row rejects
the table. In-range masks with unknown bits or conflicting modes are skipped
during compilation. Malformed tables, empty builds and entirely invalid rule
sets raise `IllegalArgumentException`. Index construction failures and queries on
a closed matcher raise `IllegalStateException`. Serializing a closed matcher
raises `NotSerializableException`. Repeated calls to `close()` are safe.

```java
import com.matcherjava.Matcher;
import com.matcherjava.MatcherBuilder;
import com.matcherjava.extensiontypes.Transform;

try (Matcher matcher = new MatcherBuilder()
    .addExpression(1, Transform.NONE, "hello&world")
    .addExpression(2, Transform.DELETE, "你好")
    .build()) {
    boolean matched = matcher.isMatch("hello,world");
    var anyId = matcher.findAny("hello,world"); // OptionalLong
    long[] ids = matcher.matchIds("hello,world");
    var first = matcher.find("hello,world"); // Optional<Match>
    var all = matcher.findAll("hello,world"); // Match[]
    var rule = matcher.rule(1); // Optional<Rule>
}
```

Each match contains the rule ID and a half-open range of UTF-8 byte offsets
in the original input. `findAll` returns one earliest proof per matching
rule, in unspecified order. Rule metadata contains the original text, kind and transform bit mask.
Transform masks must contain only known bits. NONE is zero. ROMANIZE and
ROMANIZE_COMPACT cannot be combined. Java strings with unpaired UTF-16 surrogates are rejected.

Java serialization exports the native rule list on demand and recompiles it
when read. The matcher must be open when serialized. Native state is never
serialized.

A serialized list can also be passed to `new Matcher(byte[])`. Its JSON
shape is an array of rules with either a literal or an expression.

```json
[{"id":1,"transform":0,"expression":"hello&world"},{"id":2,"transform":2,"literal":"你好"}]
```

The first accepted definition reserves its ID. The compiler rejects proven
count conflicts, including overlapping upper bounds. An accepted expression
can still be impossible to match.

### Batch operations

```java
String[] texts = {"hello,world", "你好", ""};
boolean[] matched = matcher.batchIsMatch(texts);
long[] anyIds = matcher.batchFindAny(texts); // -1 when absent
long[][] ids = matcher.batchMatchIds(texts);
var first = matcher.batchFind(texts); // null when absent
var all = matcher.batchFindAll(texts);
```

Batch results preserve input order. Each batch uses one JNI call. UTF-8 strings
are length-prefixed and packed into a single buffer up to 1 MiB. Larger batches
use individual byte arrays. Concurrent queries are supported, and closing waits
for active native calls to finish.

Unlike 0.15.5, a batch processes its rows on the calling thread without
an internal Rayon pool. To use multiple cores, submit separate batches
to your own worker pool. Workers can share one matcher.

Use `MatcherBuilder.addLiteral(id, transform, text)` to treat operators as text.
See the [expression and transform contract](../matcher_rs/README.md#literal-text-and-rule-expressions).
