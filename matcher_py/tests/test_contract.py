import pickle
from pathlib import Path

import pytest

from matcher_py import Matcher

FIXTURE = Path(__file__).resolve().parents[2] / "matcher_rs/tests/fixtures/contracts.tsv"


@pytest.mark.parametrize("row", [r for r in FIXTURE.read_text("utf8").splitlines() if not r.startswith("#")])
def test_shared_contract(row: str) -> None:
    case, text, expected, rules = row.split("\t")
    if expected == "error":
        with pytest.raises(ValueError):
            Matcher(rules.encode())
        return
    original = Matcher(rules.encode())
    wanted = [tuple(map(int, item.split(":"))) for item in expected.split(",") if item != "-"]
    for m in (original, pickle.loads(pickle.dumps(original))):
        hits = sorted(m.find_all(text), key=lambda h: (h.start, h.end, h.id))
        assert [(h.id, h.start, h.end) for h in hits] == wanted, case
        assert m.find(text) == (hits[0] if hits else None)
        assert m.batch_find([text]) == [m.find(text)]
        assert m.is_match(text) == bool(hits)
        assert sorted(m.match_ids(text)) == sorted(h.id for h in hits)
        assert m.find_any(text) in ([h.id for h in hits] or [None])
