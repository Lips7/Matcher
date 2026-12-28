import '../common.just'

suite := compile + " bench --locked -p matcher_rs --bench suite -- --focus"
profiler := script + " scripts/perf/profile_run.py --runner " + quote(runner) + " --target-dir " + quote(target_dir)

# Pin the median of five suite processes until the next calibration.
[group('benchmarks')]
bench-baseline tier='standard':
    {{script}} scripts/perf/bench.py --calibrate --tier {{quote(tier)}} --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

# Compare the standard suite with its calibrated or latest compatible run.
[group('benchmarks')]
bench: (_bench "standard")

[group('benchmarks')]
bench-quick: (_bench "quick")

[group('benchmarks')]
bench-full: (_bench "full")

_bench tier:
    {{script}} scripts/perf/bench.py --tier {{tier}} --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

# Compare two suite binaries with counterbalanced runs.
[group('benchmarks')]
bench-pair baseline candidate +cases: _prepare
    {{script}} scripts/perf/bench_pair.py {{quote(baseline)}} {{quote(candidate)}} {{cases}}

[group('benchmarks')]
bench-batch *args:
    {{suite}} batch {{args}}

[group('benchmarks')]
bench-matrix *args:
    {{suite}} matrix {{args}}

[group('benchmarks')]
bench-corpus *args: _prepare
    {{suite}} corpus-dev {{args}}

[group('benchmarks')]
bench-scaling *args: _prepare
    {{suite}} scaling {{args}}

_prepare:
    {{script}} scripts/perf/prepare_bench.py

[group('profiling')]
profile case query='match_ids_into' seconds='3': _prepare
    {{profiler}} {{quote(case)}} {{quote(query)}} {{quote(seconds)}}

[group('profiling')]
profile-hardware case query='match_ids_into' seconds='3': _prepare
    {{profiler}} --hardware {{quote(case)}} {{quote(query)}} {{quote(seconds)}}

[group('profiling')]
profile-memory case query='match_ids_into': _prepare
    {{compile}} bench --locked -p matcher_rs --bench memory -- {{quote(case)}} {{quote(query)}}

# Verify both complete corpus splits without collecting timing samples.
[group('tests')]
check-corpus:
    #!/usr/bin/env bash
    set -euo pipefail
    {{script}} scripts/perf/prepare_bench.py --verify
    actual=$(mktemp)
    trap 'rm -f "$actual"' EXIT
    {{suite}} corpus-dev --large --verify-only > "$actual"
    {{suite}} corpus-dev --large --verify-only --holdout | tail -n +2 >> "$actual"
    diff -u matcher_rs/benches/corpus/proofs.tsv "$actual"
