"""Count input edits and dictionary eligibility on the natural compound panel."""
from pathlib import Path
import sys

# Run this from the Matcher checkout, with the compounds directory as argument.
directory = Path(sys.argv[1]) / "external"
normalize = dict(line.split("\t",1) for line in
                 Path("matcher_rs/process_map/NORMALIZE.txt").read_text().splitlines() if line)
assert all(normalize.values())


def changed(s, only_non_ascii=False):
    return any(c in normalize and (not only_non_ascii or not normalize[c].isascii()) for c in s)


def stable_words(path):
    terms = set()
    for i, rule in enumerate(path.read_text().splitlines()):
        # challenge.py gives only raw words guards and alternates raw/folded.
        if i % 4 == 0:
            assert rule.startswith(r"\b") and rule.endswith(r"\b")
            rule = rule[2:-2]
        for term in rule.removesuffix("{2,}").replace("~","&").split("&"):
            if i % 2:
                term = "".join(normalize.get(c,c) for c in term)
            if any(c.isascii() for c in term) or changed(term):
                return False
            terms.add(term)
    return True


print("dictionary language eligible-of-six")
for language in ["zh", "ja", "ko", "hi"]:
    dictionaries = list(directory.glob(language + "-short-*.rules"))
    assert len(dictionaries) == 6
    print(language, sum(map(stable_words, dictionaries)))
print("language length docs edits nonascii-output")
for language in ["zh", "ja", "ko", "hi"]:
    for length in ["short", "medium", "long"]:
        paths = list(directory.glob(f"{language}-{length}-*.docs"))
        assert len(paths) == 6
        s = paths[0].read_text()
        assert all(p.read_text() == s for p in paths)
        docs = s.splitlines()
        print(language, length, len(docs), sum(map(changed, docs)),
              sum(changed(d, True) for d in docs))
