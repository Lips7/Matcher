from pathlib import Path
from difflib import unified_diff
import subprocess
repo=Path(__file__).resolve().parent/'../../main/bounds11'
def patch(src, dst, rel):
    lines=[f'diff --git a/{rel} b/{rel}\n']
    lines.extend(unified_diff(src.splitlines(True),dst.splitlines(True),'a/'+rel,'b/'+rel))
    return ''.join(lines)
src='matcher_rs/src/query/position.rs'
test='matcher_rs/tests/unit/compiler/input.rs'
def source(s):
    s=s.replace('''    // Each joined fact has one scope. Keep partial counts alongside
    // their anchors, and publish the end only on the threshold hit.
    // Later alternatives may still improve the first interval.
''','''    // Each joined fact has one scope. Until the threshold, every end
    // is bounded by the eventual completion. Only the earliest start
    // matters, so the second anchor coordinate can hold the count.
''')
    s=s.replace('''        bound.anchor = bound.anchor.min((source.start, source.end));
        if bound.end != usize::MAX {
            return false;
        }
        bound.count += 1;
        if bound.count == segment.threshold {
            bound.end = source.end;
''','''        if bound.end != usize::MAX {
            // A later alternative can still start earlier.
            bound.anchor = bound.anchor.min((source.start, source.end));
            return false;
        }
        bound.anchor.0 = bound.anchor.0.min(source.start);
        bound.anchor.1 += 1;
        if bound.anchor.1 == segment.threshold as usize {
            bound.anchor.1 = source.end;
            bound.end = source.end;
''')
    s=s.replace('''pub(super) struct Bounds {
    count: u32,
    anchor:''','''pub(super) struct Bounds {
    // While end is unset, a counted joined proof holds (start, count).
    anchor:''')
    s=s.replace('''            count: 0,
            anchor: (usize::MAX, usize::MAX),''','''            anchor: (usize::MAX, 0),''')
    assert 'bound.count' not in s and s.count('bound.anchor.1 += 1;')==1
    return s
def tests(s):
    s=s.replace('''                    "end~aa{3,}",
''','''                    "end~aa{3,}",
                    "pie|applepiepiex{2,}&p",
                    "i|ffix{2,}",
''',1)
    s=s.replace('''                ("applepiepiex", "pie"),
''','''                ("applepiepiex", "pie"),
                ("ﬃx", ""),
                ("ﬃx", "ffix"),
''',1)
    assert 'pie|applepiepiex{2,}&p' in s and '("ﬃx", "ffix")' in s
    return s
full=[]; extra=[]
for rel, fn in ((src,source),(test,tests)):
    s = (repo/rel).read_text()
    original = subprocess.check_output(['git','-C',str(repo),'show','32351e04:'+rel], text=True)
    dst=fn(s)
    full.append(patch(original,dst,rel))
    extra.append(patch(s,dst,rel))
Path('compact11-all.patch').write_text(''.join(full))
Path('compact11-after-bounds11.patch').write_text(''.join(extra))
