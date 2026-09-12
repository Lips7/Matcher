# Matcher

A high-performance Rust library for multi-pattern matching with logical operators (`&`/`~`/`|`) and configurable text normalization pipelines. Designed for content moderation, keyword filtering, and any scenario where you need to match thousands of rules against text with precision control over recall.

For internal architecture details, see the [Design Document](../DESIGN.md).

## Quick Start

```shell
cargo add matcher_rs
```

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

let matcher = SimpleMatcherBuilder::new()
    .add_word(ProcessType::None, 1, "apple&pie")
    .add_word(ProcessType::VariantNorm, 2, "你好")
    .build()
    .unwrap();

assert!(matcher.is_match("I like apple and pie"));
let results = matcher.process("你好世界");
assert_eq!(results[0].word_id, 2);
```

## How It Works

```
Rules → parse & dedup → build transform trie → compile AC automata
                                                        │
Query text → walk trie (transform + scan each variant) → evaluate rules → results
```

All sub-patterns are deduplicated into one pattern set shared by bytewise and charwise Aho-Corasick automata. Each scan selects one engine; its cost depends on text length and the number of reported hits. Text transformations share a prefix trie so `VariantNorm|Delete` reuses the VariantNorm result rather than recomputing it. Per-rule state uses generation stamps to avoid clearing every rule on ordinary queries; storage growth and generation wraparound still require bulk work.

## ProcessType

Controls which text transformations are applied before matching:

| Flag | Example |
|------|---------|
| `None` | Match against the original input text |
| `VariantNorm` | CJK variant normalization: `測試` → `测试`, `ｶﾀｶﾅ` → `カタカナ` |
| `Delete` | Remove punctuation/symbols/whitespace: `hello, world!` → `helloworld` |
| `Normalize` | NFKC casefold + numeric: `ＡＢⅣ①` → `ab41` |
| `Romanize` | CJK → space-separated romanization: `你好` → ` ni hao`, `한글` → ` han geul` |
| `RomanizeChar` | CJK → romanization (no spaces): `你好` → `nihao` |
| `EmojiNorm` | Emoji → English words (CLDR short names): `👍🏽` → ` thumbs_up`, `🔥` → ` fire` |

Compose with `|`: `ProcessType::VariantNorm | ProcessType::Delete`. Pre-defined aliases: `DeleteNormalize`, `VariantNormDeleteNormalize`.

**Note:** `EmojiNorm` does not compose usefully with `Delete` — Delete removes emoji before EmojiNorm can see them. Use `EmojiNorm | Normalize` for emoji→word matching.

`None` combined with another flag is normalized away: `None | Delete` behaves like `Delete`. Add a separate rule under `None` when you explicitly need raw-text matching. Delete already scans both original and deleted variants.

## Rule Syntax

| Operator | Meaning | Example |
|----------|---------|---------|
| `&` | All sub-patterns must appear (any order) | `"apple&pie"` fires when both appear |
| `\|` | Any alternative matches the segment | `"color\|colour"` fires when either appears |
| `~` | Following sub-pattern must be absent | `"banana~peel"` fires when banana appears without peel |
| `\b` | Word boundary at start/end of sub-pattern | `"\bcat\b"` matches "the cat" but not "concatenate" |

`|` binds tighter than `&`/`~`: `"a|b&c|d~e|f"` means (a OR b) AND (c OR d) AND NOT (e OR f).
`\b` is per-sub-pattern (after `&`/`~`/`|` splitting): `"\bcat\b&dog"` requires "cat" as whole word, "dog" as substring.

Repeated segments count: `"无&法&无&天"` requires two matches of `"无"`.

## Examples

### Text Processing

```rust
use matcher_rs::{text_process, reduce_text_process, ProcessType};

let result = text_process(ProcessType::Delete, "你好，世界！");
let results = reduce_text_process(ProcessType::VariantNormDeleteNormalize, "你好，世界！");
```

### AND Matching

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

let matcher = SimpleMatcherBuilder::new()
    .add_word(ProcessType::VariantNorm, 1, "你好&世界")
    .build()
    .unwrap();

assert!(matcher.is_match("你好，世界！"));
assert!(!matcher.is_match("你好"));
```

### OR Matching

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

let matcher = SimpleMatcherBuilder::new()
    .add_word(ProcessType::None, 1, "color|colour")
    .build()
    .unwrap();

assert!(matcher.is_match("nice color"));   // matches "color"
assert!(matcher.is_match("nice colour"));  // matches "colour"
assert!(!matcher.is_match("nice hue"));
```

### NOT Matching

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

let matcher = SimpleMatcherBuilder::new()
    .add_word(ProcessType::None, 1, "banana~peel")
    .build()
    .unwrap();

assert!(matcher.is_match("banana split"));   // "banana" present, "peel" absent
assert!(!matcher.is_match("banana peel"));   // vetoed by "peel"
```

### Word Boundary

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

let matcher = SimpleMatcherBuilder::new()
    .add_word(ProcessType::None, 1, r"\bcat\b")
    .build()
    .unwrap();

assert!(matcher.is_match("the cat sat"));    // whole word "cat"
assert!(!matcher.is_match("concatenate"));   // "cat" is a substring, not a word
assert!(!matcher.is_match("cats and dogs")); // "cats" ≠ "cat"
```

### Combined Operators

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

// (bright) AND (color OR colour) AND NOT (\bdark\b)
let matcher = SimpleMatcherBuilder::new()
    .add_word(ProcessType::None, 1, r"bright&color|colour~\bdark\b")
    .build()
    .unwrap();

assert!(matcher.is_match("bright colour"));       // AND + OR satisfied, no veto
assert!(!matcher.is_match("bright dark color"));   // vetoed by whole-word "dark"
assert!(matcher.is_match("bright darken color"));  // "darken" ≠ "\bdark\b"
```

### Callback & Early-Exit API

Beyond `process()` (returns `Vec`) and `process_into()` (appends to a caller-owned `Vec`), two query methods avoid allocating a result vector. Internal scan state and transformed text may still allocate:

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

let matcher = SimpleMatcherBuilder::new()
    .add_word(ProcessType::None, 1, "hello")
    .add_word(ProcessType::None, 2, "world")
    .add_word(ProcessType::None, 3, "missing")
    .build()
    .unwrap();

// for_each_match — returning true stops callbacks after scanning completes
let mut ids = Vec::new();
matcher.for_each_match("hello world", |r| {
    ids.push(r.word_id);
    false // continue
});
assert_eq!(ids.len(), 2);

// find_match — stops scanning once a rule is conclusively satisfied
let first = matcher.find_match("hello world").unwrap();
assert!(first.word_id == 1 || first.word_id == 2);
```

For more examples, run `cargo run --example basic -p matcher_rs` or see [test_operators.rs](./tests/test_operators.rs).

## Feature Flags

The default `perf` feature enables bytewise DFA and optimized SIMD dispatch. `rayon` enables parallel batch calls; `serde` enables serialization and JSON-related APIs. Both are off by default in the Rust crate and enabled by the bindings.

For a smaller engine, try `--no-default-features`, optionally adding `--features simd_runtime_dispatch`. The charwise engine remains available, and transforms retain a portable SIMD fallback. Speed and memory tradeoffs depend on the workload.

See [Feature Flags in DESIGN.md](../DESIGN.md#feature-flags) for the complete feature table and platform behavior.

## Benchmarks

The benchmarks use [Chinese words](../data/word/cn/jieba.txt) and [text](../data/text/cn/三体.txt), [English words](../data/word/en/dictionary.txt) and [text](../data/text/en/sherlock.txt), plus synthetic scenarios for operators, hit density, and text length.

See [CONTRIBUTING.md](../CONTRIBUTING.md#benchmarking) for the measurement and comparison workflow. The checked-in [benchmark snapshot](./latest_benchmark.txt) is a historical result; use each run's manifest for its hardware and build context.

Useful filters include `just bench-search --filter text_transform`, `--filter rule_complexity`, and `--filter scaling::process_cn`. `just bench-all` includes construction; `just bench-viz <run_dir>` generates a dashboard for a saved run; add `--open` to open it in a browser.

### Engine Characterization

Sweep the full (engine × size × pat_cjk × text_cjk) matrix to understand dispatch behavior:

```shell
just characterize-engines                              # Full sweep (~20-30 min)
just characterize-engines-quick                        # Subset (~3 min)
just characterize-viz <csv_file>                       # Interactive Plotly heatmap
```

### Profiling

Profile with Xcode Instruments (Time Profiler):

```shell
cargo run --profile profiling --example profile_search -p matcher_rs -- --list
cargo run --profile profiling --example profile_search -p matcher_rs -- --scene all
just profile record --scene en-search --analyze
just profile record --mode is_match --dict en --rules 10000 --analyze
```

## Contributing

Contributions welcome! Open an issue for bugs or feature requests. Fork and submit a PR for code contributions.

## License

MIT OR Apache-2.0.

## More Information

[GitHub repository](https://github.com/Lips7/Matcher)
