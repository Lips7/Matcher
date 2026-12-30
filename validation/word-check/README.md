# Independent correction to the held-out boundary model

The frozen reference used Python str.isalnum() for neighboring scalars. The Rust matcher uses char::is_alphanumeric() plus underscore and treats nonword spelling edges as unconstrained. Sixteen characters occurring in the held documents have different classifications, including U+093E. The two tables also use different Unicode versions. Nine Hindi configurations had an incorrect reference, seven common and two singleton. The original oracle failure is preserved. The original and both candidate workers agreed with one another.

unicode.rs uses only the Rust standard library, independently of the matcher. The compressed table pins the Unicode version used by these workers. check.py uses this table and the public spelling-edge semantics in the straightforward Python evaluator. It enumerates the same 36 fixtures, 288 queries and the same rules, documents, row counts and rule digests. emit.py rejects changes to any of those inputs. The corrected tables override only expected results. The initial expected.tsv and reference.tsv are retained for audit.

The checksums of the measured programs, frozen inputs, schedules and raw times were unchanged. The held-labels directory retains the initial strata.py and corrected validated.py. Each of the three sets of 288 selector results agrees with the corrected reference on all 48 observations. Running replay.py with a label-held panel first verifies the original input archive, then regenerates the corrected reference.

To reproduce the Unicode classification independently under the same Rust version, run the following commands inside word-check.

~~~sh
rustc unicode.rs -o /tmp/matcher-unicode
/tmp/matcher-unicode >/tmp/matcher-classes
gzip -dc classes.bin.gz |cmp - /tmp/matcher-classes
~~~
