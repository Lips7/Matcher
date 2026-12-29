# Eighth isolated Callgrind checks

`run` executes the five selected cells sequentially with Callgrind, in pairs of 10 and 30 passes. It uses `on-stack6` vs `on-edges8` for the three Unicode cells, then `on-oldavx` vs `on-avxproof` for the two vector cases. `compare.py` subtracts the 10-pass total from the 30-pass total and divides by 20, and requires identical verified fixture proofs for both builds and both repetition counts.

`cells` contains the fixed API selection. Data roots follow eighth/measure and seventh/symmetry's vector dataset.
