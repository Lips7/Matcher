# Callgrind comparison

The ten cases in cells compare profile-ax-isolated (c85ef090) to profile-on-aligned (3e2fc231). Each fixture replays documents in its original order. The difference between 30 and 10 passes, divided by 20, removes most setup and construction costs. Results are per pass through that fixture. Fixture sizes differ. Summing them does not estimate the cost of any particular production workload.

Callgrind 3.24.0 reports a virtual processor and models caches and predictors. Run-time feature selection can differ from the native workers. In particular these results cannot isolate the AVX-512 VBMI implementation. Instruction and data references can indicate avoided work. Cache events do not by themselves determine elapsed time. Negative differences in tiny miss counts can come from the subtraction.

All 40 event totals are kept. Run python3 -B compare.py to reproduce results.txt. Short Greek tail128 exhaustive work and Russian tail512 ID work each retire about 58% fewer instructions. The two batch fixtures retire 22–27% fewer. The Italian choices and Portuguese long mixed controls stay within 1%. Some D1 write miss counts and I1 miss counts rise, including the short German batch.
