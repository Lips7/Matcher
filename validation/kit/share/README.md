# Shared-term ID controls

Nine dictionaries combine ordinary training-derived German, English and Spanish word vocabularies with the original 127 short topic documents per language. Each dictionary has 32, 128 or 512 distinct rules. Every rule includes a guarded shared positive, two vocabulary terms and a guarded shared veto. Rules alternate raw and `NORMALIZE` scope, so both shared words recur within each scope and across scopes. The document bytes are copied unchanged; no rows are repeated or synthesized.

Generate from the ordinary panel directory containing `external/`:

```sh
python3 generate.py /path/to/ordinary /path/to/share
```

Verify the output manifest and load all 18 ID and batch cells without timing:

```sh
taskset -c 0 python3 verify-load.py /path/to/profile-on-polish
```

`share.sha256` covers generated data and both plans. The load check writes `load-verification.tsv` with the profile worker's validated proof for each cell after sending zero passes.
