# Matcher query costs

The parent of this validation commit is the production revision
`5036736` on `perf/matcher`. The old `perf/batch` tip is preserved at
`archive/perf-batch` (`b53a2d8`). The earlier reference for cumulative
results is `0b44ee5`. See [release.txt](release.txt) for the current
measurements and [REPLAY.md](REPLAY.md) for offline checks and new runs.

## Single documents first

The numbers below are percentage changes in CPU time per document.
Negative values mean less CPU time. Each panel stands on its own.

| Panel | Cells | Since b53a2d8 | Since 0b44ee5 |
| --- | ---: | ---: | ---: |
| Original corpus, seven single APIs | 294 | −0.74% | −0.80% |
| Main single panel, including the original corpus | 728 | | −11.73% |
| German, Spanish, English, single | 504 | | −9.50% |
| French, Italian, Dutch, single | 504 | −11.94% | −14.01% |
| Same three languages, short | 168 | −1.52% | −5.11% |
| Medium | 168 | −13.11% | −16.02% |
| Long | 168 | −20.20% | −20.20% |
| Same three languages, excluding mixed and normalization | 315 | −0.80% | −3.23% |
| Original corpus, five batch APIs | 210 | −0.31% | −2.26% |
| All built-in batch cases, including the original corpus | 770 | | −13.61% |
| German, Spanish, English, batch | 360 | | −10.89% |
| French, Italian, Dutch, batch | 360 | −12.69% | −15.69% |

Blank entries have no direct measurement. The original corpus is close
to flat. Removing the generated varied fixtures reduces the cumulative
single improvement to 1.02%. The combination of raw and normalized rules
and the cost of preparing Unicode views explain most of the observed gains.
Among the French, Italian and Dutch fixtures, removing the top and bottom
10% of fixture log ratios leaves 6.52% lower single CPU time against the
old branch. Each language separately shows lower cost in aggregate.
The short-message signal is small next to run-to-run variation. On
the 504-cell comparison against the old tip, 114 reductions passed both
clock thresholds, zero increases passed both and 390 were inconclusive.
The median change was −2.16%. These results support a substantial gain
on some input types and little movement on many others.

### What changed after the branch rename

* `2d54bd7` uses the generated mapping keys to prove that the remaining
  UTF-8 suffix needs only ASCII lowercasing. A non-ASCII key still
  requires the normal mapper. In a subset of position queries the
  engine can settle the earliest match from a short prefix before
  creating a full projection. Ties and unresolved boundaries keep
  the full search.
* `f2e4851` samples the actual input when a selective dense DFA risks
  paying for a candidate search on almost every character. Distributed
  candidates favor independent lanes. Both scans cover the required
  range. A first-hit query can finish on the initial probe.
* `5036736` keeps the block visitor out of line. In the previous build the
  compiler reserved a 16 KiB lane buffer in several callers even on
  queries that never used a block. In the x86-64 profile executable
  `visit_plain` explicitly subtracted 17,064 bytes from the stack on
  entry. It now subtracts 408. The block path still allocates the buffer.
  Example on 256 short Chinese documents and 128 literals, simulated
  instructions for `match_ids` went from 128,704 at the old tip to 138,432
  at the intermediate build and 126,656 with the buffer isolated.
  [Frame audit](dispatch-log/frames.tsv) and [executable sizes](dispatch-log/size.txt)
  show a trade of about 13.3 KiB more executable text versus the
  intermediate profile binary. These sizes depend on code generation.

The stack issue surfaced in the direct rechecks of the original corpus.
The earlier prefix scan itself took the same number of instructions.
Both [separating the result paths](dispatch-log/separate.patch) and
[isolating the allocation](dispatch-log/fenced.patch) improved CPU time by
about 3.4% across the 252 single and batch ID and position cells. Only the
second option also removed the large frame from the shared visitor. It
needs one code annotation and preserves query dispatch.

## How to interpret the measurements

The collection host was a Linux VM with an AMD EPYC 9V74, a four-CPU
quota and Rust 1.101.0. Native workers use Cargo's bench profile. Each
side has its own process on the same logical CPU, with equal pass counts
within each block. Two fresh worker pairs each sample four ABBA or BAAB
blocks with a nominal five milliseconds per sample. The dispatch screen
uses four milliseconds and the separate synthetic matrix uses three. Other workers may run on different vCPUs.
Preemption, frequency and VM quota can affect both clocks.

The reports compare median log ratios within each pair and then across
pairs. They give each fixture equal weight after averaging its APIs.
`lower` and `higher` require every process pair to clear both clock
thresholds in the same direction. Each threshold is the 90th percentile
of absolute cell log ratios for a matched run with identical executables.
For the two-part single panels we use the larger threshold on each clock.
The thresholds describe drift. They are unsuitable as confidence intervals.
`other` includes noisy, mixed and small effects. Fixture medians, tail
trimming, language omissions and five-contract weighting help reveal
sensitivity to aliases and case selection. No single score pools batch
with single results.

The rechecks target adverse observations in the intermediate build.
[flag.py](flag.py) selected changes of at least +12% CPU or at least +8%
with agreement beyond drift. [direct-flags.py](direct-flags.py) selected
+12% CPU or any regression beyond both thresholds against the old branch.
The same frozen sets were measured for the release with three new pairs
and nine millisecond samples. These selected results have no extra weight
in the main comparisons.

Callgrind 3.24 verifies 2,266 pairs with identical units and result
signatures, including 1,309 single queries, 770 batch queries and 187
builds. Their geometric mean simulated instruction changes from the early
baseline were −6.38%, −12.36% and −4.08%. Callgrind can hide native vector
backends such as AVX-512 VBMI. The host denied hardware counter access.
We draw no IPC conclusion. The 102 allocation cases reduced total
allocation and reallocation calls from 2,350 to 2,202 on first use and
from 148 to zero on reuse. The scratch space can retain more capacity
per thread.

## Inputs and limitations

The [first panel generator](kit/prepare.py) uses Universal Dependencies
r2.16 training and test splits from [German GSD](https://github.com/UniversalDependencies/UD_German-GSD/tree/r2.16),
[Spanish AnCora](https://github.com/UniversalDependencies/UD_Spanish-AnCora/tree/r2.16)
and [English EWT](https://github.com/UniversalDependencies/UD_English-EWT/tree/r2.16).
Refer to the upstream repositories for attribution and license terms.
The [second panel](confirm-log/README.md) uses French GSD, Italian ISDT
and Dutch Alpino, including the noncommercial terms for Italian ISDT.
The archive contains generation scripts and hashes and omits the corpora.

Each panel has 72 fixtures from three languages, three lengths and eight
dictionary designs. Short rows are 12–110 UTF-8 bytes. Medium and long
rows pack sentences to at least 300 and 4,096 bytes. Dictionaries come
from training text. Test sentences are deduplicated against training and
earlier test sentences. Literal sets cover frequent, midrank, rare and
large dictionaries. Other fixtures use normalization, expressions and two
sizes of mixed dictionaries. Inputs are correlated across sizes and
contracts. The first panel became development data. The second was
reserved through selection of the scanner, then used to evaluate the
stack fix. Neither represents a known product traffic mix.

[Independent byte searches](kit/positions.tsv) count the earliest literal
end per document and check the number of matching documents. German
and Italian long midrank fixtures both have zero matches in the first
16 bytes, yet their Boolean timings moved in opposite directions. Where
a first match occurs and which other matches a parallel scanner can find
matter. A single threshold on prefix success cannot distinguish these
inputs. The long Italian midrank fixture contains only twelve documents.
On the three-pair rechecks against `0b44ee5`, that Italian fixture cost
77.8% more CPU for `is_match` and 73.9% more for `find_any`. Directly
against the old branch these two changes were −2.50% and +3.10%. On
the original English long 128-literal fixture the same APIs cost 20.6%
and 30.1% more than the early baseline. The data do not justify a switch
based on language, dictionary size or a single observed hit position.

A separate single-document matrix of 83 synthetic fixtures across all
seven APIs costs 1.05% less CPU than the old branch, with 40 cells lower,
35 higher and 506 inconclusive by the two-clock rule. The `compound-dense`
case repeats “alpha beta” 1,489 times. The conjunction succeeds almost
immediately, so sampling far into the input is overhead. The measured
CPU increases were 67.36% for `is_match` and 71.23% for `find_any`.
The original corpus also retained a 7.54% increase in a recheck of
`zh-short-normalize/is_match`. In batch, the early baseline remains
faster on generated long rows with immediate witnesses.

A final [eight-byte comparison trial](dispatch-log/word8.patch) tested
the same decision using word arithmetic. It recovered about 16% on
two APIs for the dense conjunction. Across 166 matrix cells it cost
0.11% more CPU and 0.26% more elapsed time. The script and burst
panels improved by about half a percent. Deliberate decoys improved by
3.58%, while two fanout cells regressed by over 20%. This code stays
in the validation archive. Independent reviews favored keeping the
stack isolation and leaving the sampling code unchanged until there
is evidence of broader benefit.

## Alternatives and evidence trail

Earlier work shared compatible literal evidence across raw and transformed
rules, added checked SIMD prefix filters and improved allocation reuse and
batch probes. See [mixed plans](general-log/README.md),
[Unicode filters](other-log/README.md), [AVX2](avxp-log/README.md),
[batch witnesses](witness-log/README.md) and [SIMD probes](vector-log/README.md).
Retained alternatives include rejected changes for comparison.

* The larger two-byte DFA, unconditional lane scans and early normalization
  probes all lost on other panels. A probe before the streaming paths
  could duplicate work on inputs that had already found their answer.
* The [density trials](dense-log/README.md) show why the final heuristic
  requires candidates throughout the input. A single midpoint was easy to
  fool. Dispersed samples can still be fooled by periodic clusters. On 120
  generated script cells the scanner cut CPU time by 39.89% versus
  `2d54bd7`, with most gains on medium and long documents. Sparse synthetic
  controls included regressions. Part of the decoy screen overlapped a
  job on the same CPU, so use it only as a diagnostic. Two attempts to
  reuse the first candidate had little effect on the script set.
* The earlier [summary](summary.txt) compares the old branch with
  `0b44ee5` and includes pilot and diagnostic panels.
  [primary.txt](primary.txt) covers the intermediate `f2e4851` build.
  In the raw data, `final` denotes the old branch in work files,
  `current` in the native single and batch runs denotes `2d54bd7`,
  `selected` denotes `f2e4851`, and `fenced` denotes `5036736`.
  Worker aliases, logical CPUs and sampling settings are in [labels](labels).
  The first `fresh-bits-ab` exploratory binary was stale. The checked
  report uses the rebuilt `fresh-bits2-ab`. The early baseline was also
  rebuilt and its binary hash verified. Some trial scripts refer to
  collection-host paths. Use the replay guide for portable commands.

## Correctness

See [release test logs](qa/release) for Rust, format, Clippy, benchmark
tooling, AArch64 under QEMU, WebAssembly scalar and SIMD, Python, Java
and Bun. The separately run extended oracle supplements the default
workspace tests. The binding log documents a temporary Java compiler
configuration for the host JDK. Cross-platform tests establish functional
coverage only. Performance figures come from the x86-64 host.
