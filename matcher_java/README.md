# Matcher Java JNI Bindings

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/lips7/Matcher/test.yml)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)

Java JNI bindings for the [Matcher](https://github.com/Lips7/Matcher) library — a high-performance matcher designed to solve **LOGICAL** and **TEXT VARIATIONS** problems in word matching, implemented in Rust.

For the matching contract, see the [Rust design](../DESIGN.md).

Use Java 21+ and the included Maven wrapper. JNI returns typed Java objects directly.

## Installation

### Build from source

Requires stable Rust, JDK 21 and just.

```shell
git clone https://github.com/Lips7/Matcher.git
cd Matcher
just build-native
```

Run `just test-java` to build and exercise the JNI library. For a local JAR,
run `cd matcher_java && ./mvnw package -DskipTests`. Supply the native library
directory separately when starting Java. With Cargo use
`-Djava.library.path=/absolute/path/to/target/release`. With Forge use
`target/forge/release` instead. The JAR contains only Java classes.

## Usage

### Transform

| Enum | Value | Description |
|------|-------|-------------|
| `NONE` | `0b00000001` | No transformation; match raw input |
| `VARIANT_NORM` | `0b00000010` | CJK variant normalization |
| `DELETE` | `0b00000100` | Remove symbols, punctuation, whitespace |
| `NORMALIZE` | `0b00001000` | Apply scalar NFKC normalization and case folding |
| `DELETE_NORMALIZE` | `0b00001100` | Delete + Normalize combined |
| `VARIANT_NORM_DELETE_NORMALIZE` | `0b00001110` | VariantNorm + Delete + Normalize combined |
| `ROMANIZE` | `0b00010000` | CJK characters to space-separated romanization (Pinyin, Romaji, RR) |
| `ROMANIZE_CHAR` | `0b00100000` | CJK characters to romanization without boundary spaces |
| `EMOJI_NORM` | `0b01000000` | Emoji → English words (CLDR short names), strips modifiers |
| `DIACRITIC` | `128` | Strip diacritics |
| `CONFUSABLE` | `256` | Map confusable characters |
| `NUMBER` | `512` | Normalize numbers |

### Matcher

The builder accepts globally unique unsigned 32-bit rule IDs represented by Java
`long`. The matcher owns native memory and supports try-with-resources.

```java
import com.matcherjava.Matcher;
import com.matcherjava.MatcherBuilder;
import com.matcherjava.extensiontypes.Transform;

try (Matcher matcher = new MatcherBuilder()
    .addRule(1, Transform.NONE, "hello&world")
    .addRule(2, Transform.DELETE, "你好")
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
rule, in unspecified order. Rule metadata contains the original expression
and the transform bit mask. Transform masks must contain only known bits and
must be nonzero. Java strings with unpaired UTF-16 surrogates are rejected.

Java serialization exports the native rule table on demand and recompiles it
when read. The matcher must be open when serialized. Native state is never
serialized.

A serialized table can also be passed to `new Matcher(byte[])`. Its JSON
shape groups expressions by transform mask and rule ID.

```json
{"1":{"1":"hello&world"},"4":{"2":"你好"}}
```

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

Use `MatcherBuilder.addLiteral(id, transform, text)` to add text containing rule operators literally. Rule metadata exposes the encoded expression, such as `|=AT&T`.
