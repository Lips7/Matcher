"""Census only. Resolve literal terms with the project's scalar NORMALIZE map."""

import re
from pathlib import Path

S = Path(__file__).resolve().parent.parent.parent
src = S / "flow"
mapping = S.parent / "Matcher/matcher_rs/process_map/NORMALIZE.txt"
pairs = dict(
    line.rstrip("\r\n").split("\t", 1) for line in mapping.open() if line.strip("\r\n")
)
assert all(len(ch) == 1 for ch in pairs)
keys = {ch for ch in pairs if not ch.isascii()}


def normalize(s):
    return "".join(pairs.get(ch, ch) for ch in s).encode()


print(
    "case\twords\tnonASCII\tnormalizedDistinct\tnonASCIINorm\tASCIIStarts\twithLetter\tdocs\trawASCII\tnoKey\tnoKeyUpper\tfirstKeyBefore128\tbytes\tnoKeyBytes\tfirst64Hit\tfirst64Settled\tfirst64NoKeySettled"
)
for p in sorted((src / "data/external").glob("*-norm.docs")) + sorted(
    (src / "confirm-log/work").glob("**/*-norm.docs")
):
    words = p.with_suffix(".rules").read_text().splitlines()
    docs = p.read_text().splitlines()
    terms = {normalize(w) for w in words}
    assert all(w and w == w.lower() for w in terms)
    starts = {w[0] for w in terms if w[0] < 128}
    letters = sum(bool(re.search(b"[a-z]", w)) for w in terms)
    max_len = max(map(len, terms))
    matched = [s for s in docs if keys.isdisjoint(s)]
    assert all(normalize(s) == s.encode().lower() for s in matched)
    hit = settled = unchanged_settled = 0
    for s in docs:
        prefix = s.encode()[:64].decode("utf8", "ignore")
        view = normalize(prefix)
        first = min((view.find(word) for word in terms if word in view), default=None)
        if first is not None:
            hit += 1
            # A conservative source-independent bound for prefix completion.
            if first == 0 or first + max_len <= len(view):
                settled += 1
                unchanged_settled += keys.isdisjoint(prefix)
    print(
        p.stem,
        len(words),
        sum(not w.isascii() for w in words),
        len(terms),
        sum(not w.isascii() for w in terms),
        len(starts),
        letters,
        len(docs),
        sum(s.isascii() for s in docs),
        len(matched),
        sum(bool(re.search("[A-Z]", s)) for s in matched),
        sum(
            not keys.isdisjoint(s.encode()[:128].decode("utf8", "ignore")) for s in docs
        ),
        sum(len(s.encode()) for s in docs),
        sum(len(s.encode()) for s in matched),
        hit,
        settled,
        unchanged_settled,
        sep="\t",
    )
