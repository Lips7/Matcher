# Text and word corpora

Reusable inputs for experiments with text matching.

## Haystacks (`text/`)

| File | Lines | Description |
|------|-------|-------------|
| `text/cn/三体.txt` | ~12K | Chinese novel excerpt (dense CJK text) |
| `text/en/sherlock.txt` | ~13K | English novel excerpt (ASCII-heavy text) |

## Word Lists (`word/`)

| File | Lines | Description |
|------|-------|-------------|
| `word/cn/jieba.txt` | ~349K | Chinese word list (jieba segmentation dictionary) |
| `word/en/dictionary.txt` | ~123K | English word list |

Sample subsets of the word lists to construct matchers and scan the corresponding haystack.

## Benchmark inputs

Run from the repository root:

```sh
python3 scripts/prepare_bench.py --verify
```

This uses only checked-in files and writes UTF-8, one document or term per line, under
`target/bench-data/`. The optional `--refresh-downloads` fetches the pinned sources
below and regenerates the two checked-in CSV samples. It requires network access;
ordinary preparation and benchmarks do not. SHA-256 checks reject changed sources.
The verification option checks split isolation, counts and byte-identical regeneration.

Each split has 256 `bank.txt` and 256 `zh-short.txt` utterances, and eight
approximately 8 KiB `zh-long.txt` and `en-long.txt` passages. Long passages
join consecutive whole lines with spaces. Sixteen nonoverlapping passages are
spread across each source and alternated between splits. Gutenberg headers and
license text are excluded. The `zh-*.txt` dictionaries sample 128, 1,024, 4,096,
32,768 and 131,072 evenly spaced entries from the sorted unique repository list
of words consisting entirely of U+4E00 through U+9FFF, with at least two
characters. The English literal
dictionaries sample the sorted unique entries of `word/en/dictionary.txt` after
stripping and lowercasing, retaining only ASCII words matching `[a-z]{3,}`.
They contain 128, 1,024, 4,096, 16,384 and 32,768 words. Each size samples index
`i * word_count // size` independently. The English
dictionary is separate from the passage source.

The mixed literal cases use 1,024 English terms followed by 1,024 Chinese
terms, except the 8,192-term case, which uses 4,096 of each. They pair
corresponding lines within each split, alternating language
order by pair and separating passages with one ASCII space. The two sources
must have the same nonzero number of lines.

| Case | Source per document | Documents per split |
| --- | --- | ---: |
| `mixed-short-literal-2048` | One Banking77 and MASSIVE pair | 256 |
| `mixed-medium-literal-2048` | Four consecutive short pairs joined by spaces | 64 |
| `mixed-long-literal-2048` | One English and Chinese long passage pair | 8 |
| `mixed-long-literal-8192` | One English and Chinese long passage pair | 8 |

The standard and full suites also include `en-long-normalize-1024`, using
the 1,024 English terms and the English long passages with normalization.
Run
`just bench-corpus mixed-short-literal-2048` to measure one separately.
Add `--holdout` to use the holdout split.

The optional large cases use 131,072 terms from the same sorted list:

```sh
just bench-corpus --large zh-short-literal-131072
just bench-corpus --large --holdout zh-long-literal-131072
just bench-corpus --large --verify-only
```

Without a case filter, `--large` adds both large cases to the default suite.
Each matcher is released before the next case is built. To measure peak RSS
for one case, prepare the data, build the bench with
`cargo bench --locked -p matcher_rs --features diagnostics --bench suite --no-run`, then run the reported
executable in a fresh process, for example:

```sh
/usr/bin/time -l "$CORPUS_BIN" --focus corpus-dev --large zh-long-literal-131072
```

Set `CORPUS_BIN` to that executable. Peak RSS includes input data, validation
and allocator overhead. The large dictionary `zh-131072.txt` has SHA-256
`1daa6bc066a7e40c9d7b79034514e2c2ba6901b90af3eee0ac36f76bdede181f`.
The expected results for both splits are pinned in
[`proofs.tsv`](../matcher_rs/benches/corpus/proofs.tsv). Each document contributes
its bytes and every hit in ID order, including the original byte range, transform
mask, rule kind and original text. Any-match queries may return any of those IDs. Verification
also checks row offsets and all four reusable-buffer methods.

### Attribution and sources

- **BANKING77**, © PolyAI, [Casanueva et al., Efficient Intent Detection with Dual Sentence Encoders](https://arxiv.org/abs/2003.04807).
  [Upstream at the pinned revision](https://github.com/PolyAI-LDN/task-specific-datasets/tree/9d081458ff52e53cf7e848f414e6e9344e4e6696/banking_data);
  [dataset card](https://huggingface.co/datasets/PolyAI/banking77), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
  We selected from train and test for dev and holdout respectively, retained intent
  labels in the CSV, normalized whitespace and removed duplicate texts.
- **MASSIVE 1.1**, © Amazon.com Inc. or its affiliates, [FitzGerald et al.](https://arxiv.org/abs/2204.08582).
  [Dataset card and attribution](https://huggingface.co/datasets/AmazonScience/massive),
  [official archive](https://amazon-massive-nlu-dataset.s3.amazonaws.com/amazon-massive-dataset-1.1.tar.gz),
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
  We selected zh-CN dev and test utterances, retained intent labels in the CSV,
  normalized whitespace and removed duplicate texts.
- **Repository corpora:** `word/cn/jieba.txt` (jieba word list),
  `word/en/dictionary.txt` (English word list),
  `text/cn/三体.txt` (Liu Cixin, *The Three-Body Problem*) and
  `text/en/sherlock.txt` (Arthur Conan Doyle, *The Adventures of Sherlock Holmes*,
  [Project Gutenberg eBook 1661](https://www.gutenberg.org/ebooks/1661)).
  Gutenberg identifies the English work as public domain in the US; consult its
  license and local law. The [jieba project](https://github.com/fxsjy/jieba/blob/master/LICENSE)
  uses MIT, but the repository word list has no separate provenance record here.
  No redistribution license is established here for the Chinese novel; the
  benchmark reads the existing local copy. The generated passages are local
  benchmark inputs.

Utterance sampling round-robins intents in SHA-256 order, with texts ordered
by the SHA-256 of intent, a NUL separator and text. Selection is deterministic;
case folded duplicates are excluded across splits. These samples are subsets,
not official evaluation splits.

### SHA-256

| Source | SHA-256 |
| --- | --- |
| BANKING77 train.csv | `b06e26ac675513959a63135f11b94ea7786ed02da65db93a5650d8838cbc664b` |
| BANKING77 test.csv | `d12d6e3bc4c3103966ae786dc435913c0c563dfa328f5a3646d0e62cfeeb474d` |
| MASSIVE 1.1 archive | `4cba5faa11c71437928e17cb1b9b3d8b8e727e7ea363a3a9a8045e19c0491577` |
| MASSIVE 1.1/data/zh-CN.jsonl | `992bf0bef3d678f08c27e514739bc851163e8f40f530bfb4d5970a2c24408ace` |
| banking77-sample.csv | `2a6e24aed46f4b46122a7639085bd397cc1a09357adab004cb864c6fac90bd20` |
| massive-zh-cn-sample.csv | `9ee73496e587c355fbb0e46a82a940a8499834deb98abb919a411d6aa086c893` |
| word/cn/jieba.txt | `4d5d0cabe0837659b2cb4ad903b8c33b8a37280626d789b0cff121780753a777` |
| word/en/dictionary.txt | `58e8fc21838d564a423bab8cc815b418b24200809cc8e820def364f727e2c3e5` |
| text/cn/三体.txt | `fbdbe724577b32c5f443192743314eb196f0ba08b16bddfdb63d69a05f5f1be7` |
| text/en/sherlock.txt | `9b9753740669ccd5b603f879c29793d4160cd0869a1f82e1d04f7313d6950184` |
