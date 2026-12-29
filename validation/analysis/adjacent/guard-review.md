# Sharing both boundary classes in scan_normalized

**Drop this fusion for the current panels.** A pattern callback can only reuse the same neighbors across raw and transformed guards when both exist for that spelling. Two owners and two guards are different conditions. The ordinary projected census contains 27,243 dual-scope visits among 75,266 reports in the 52 case-width fixtures that have a changing raw key and a non-ASCII median projected start. Zero rows in these fixtures have guards in both scopes.

| Mixed panel | Candidate case-width fixtures | Lexical reports | Dual-scope reports | With guards in both scopes |
|---|---:|---:|---:|---:|
| Case variety | 10 | 15,591 | 3,830 | 0 |
| Natural | 30 | 35,787 | 12,908 | 0 |
| Additional languages | 12 | 23,888 | 10,505 | 0 |
| Extra scale | 22 | 18,403 | 75 | 0 |

The candidate flag uses only two necessary conditions for the baseline remapped scalar index. Other compiler admission checks, exact byte tests, fallback cuts and early witnesses can lower exposure. The scanner may retry an overlap after a cut. A zero structural intersection stays zero under any such repeat. The complete ordinary short and medium census also finds 5,260 projected reports with both guards outside these candidates. They come from the Western and Rules fixtures. Of those 5,260 reports, 1,995 are simple two-owner rows.

## Stable scalar extension and aliases

The syntax-only upper bound includes all 460 mixed fixtures, including long cases. It marks any explicitly written edge on either end, even when guard normalization could drop the test. Every dictionary with a jointly guarded spelling has an ASCII median start. That excludes the current remapped scalar path. The stable alternative in joint9 requires an existing Charwise index. All starts are ASCII in these dictionaries except the six non-ASCII starts in the 136-spelling French localized dictionary. A mixed first-ASCII dictionary can only choose Charwise through a dense non-ASCII tail, which requires at least 1,024 distinct initials in search/plan.rs and search/double_array.rs. Six starts cannot qualify.

Rows keep their original spelling identity when normalization maps distinct spellings to the same key. Even merging guards across these otherwise independent rows reveals only one guarded projected key in the scalar candidates. It occurs in the Bulgarian rank512n1024 dictionary. That key has one, two and five projected reports on short, medium and long text, respectively. The corresponding guarded raw spelling never occurs literally in the source. Its exact-byte check must fail before guard evaluation.

The lexical model supports the restricted syntax of these generated fixtures. Its conclusions do not apply automatically to a user-defined dictionary that deliberately pairs guarded forms in both scopes. If such a workload becomes relevant, validate it separately.

## Reproduction

Run from the evidence directory with REPO at 2b1cf62e and SCRATCH containing the fixture roots configured in count.py. The scripts read text only and run no matcher executable.

```sh
python3 guards.py --repo "$REPO" --scratch "$SCRATCH" > guards.tsv
python3 guard_bound.py --repo "$REPO" --scratch "$SCRATCH" > guard_bound.tsv
python3 guards-summary.py > guards-summary.tsv
python3 alias.py --repo "$REPO" --scratch "$SCRATCH" > aliases.txt
```
