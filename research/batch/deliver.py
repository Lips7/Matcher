"""Prepare a separate control specializing only the stable uncounted consumer."""
import subprocess as sp
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parents[2]
REPO = SCRATCH.parent/'Matcher'
FMT = SCRATCH/'rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustfmt'
BASE = '74e6c8ea57ea20c7c798c9b78df44ecb6f49aed6'
FILES = ['matcher_rs/src/query/position.rs','matcher_rs/tests/unit/query/evaluate.rs']
PATCH = HERE/'deliver27-all.patch'


with tempfile.TemporaryDirectory(dir=HERE) as folder:
    root = Path(folder)
    def run(*args):
        return sp.check_output(args, cwd=root)
    run('git','init','-q')
    for f in FILES:
        path = root/f
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_bytes(run('git','-C',str(REPO),'show',BASE+':'+f))
    run('git','add',*FILES)
    query,tests = [root/f for f in FILES]
    src = query.read_text()
    old = """                return self.uncounted_folded(group, text, scratch, goal);"""
    assert src.count(old)==1
    src = src.replace(old,"""                // Choose one consumer for the whole scan. A witness promoted
                // to Ids still needs ordinary nominations after its last veto.
                return match goal {
                    Goal::First | Goal::Positions => {
                        Self::uncounted_folded(group, text, false, |fact, span| {
                            scratch.ranges.entry_or_default(fact)
                                .add((span.start, span.end), span.end);
                            ControlFlow::Continue(())
                        })
                    }
                    Goal::MaskedIds => Self::uncounted_folded(group, text, false, |fact, _| {
                        scratch.ids.mask_fact(self, fact);
                        ControlFlow::Continue(())
                    }),
                    Goal::Ids | Goal::Witness => {
                        let witness = matches!(goal, Goal::Witness);
                        Self::uncounted_folded(group, text, witness, |fact, _| {
                            scratch.ids.notify(self, fact, witness)
                        })
                    }
                };""")
    begin = src.index('    fn uncounted_folded(')
    end = src.index('    // Before a non-ASCII normalization key', begin)
    inner = src[begin:end]
    inner = inner.replace('        &self,\n','').replace("""        scratch: &mut Scratch,
        goal: Goal,""","""        witness: bool,
        mut record: impl FnMut(usize, &Range<usize>) -> ControlFlow<usize>,""")
    inner = inner.replace("""        let positions = matches!(goal, Goal::First | Goal::Positions);
        let witness = matches!(goal, Goal::Witness);
""","")
    old = """                if positions {
                    scratch
                        .ranges
                        .entry_or_default(target.fact)
                        .add((span.start, span.end), span.end);
                } else {
                    scratch.ids.joined(self, target.fact, goal, witness)?;
                }"""
    assert old in inner
    inner = inner.replace(old,'                record(target.fact, &span)?;')
    assert 'goal' not in inner and 'scratch' not in inner
    query.write_text(src[:begin]+inner+src[end:])
    tests.write_text(tests.read_text()+r"""
#[test]
fn uncounted_subscribers_keep_witnesses_separate_from_masked_ids() {
    let mut c = Compiled::build(vec![
        rule(1, Transform::NONE, r"\bword\b~stop"),
        rule(2, Transform::NORMALIZE, r"\bword\b~stop"),
    ]).unwrap();
    let group = c.joint_fold().unwrap();
    assert!(group.uncounted && !group.early_witness);
    let cases: &[(&str, &[u32], usize)] = &[
        ("word", &[1,2], 0),
        ("xword WORD", &[2], 6),
        ("word STOP", &[1], 0),
        ("word stop", &[], 0),
        ("wording", &[], 0),
        ("word word", &[1,2], 0),
    ];
    for masked in [true,false] {
        if !masked {
            assert!(c.facts.masks.take().is_some());
        }
        for &(text, expected, start) in cases {
            check_ids(&c, text, expected);
            assert_eq!(c.is_match(text), !expected.is_empty());
            let witness = c.find_any(text);
            assert_eq!(witness.is_some(), !expected.is_empty());
            if let Some(id) = witness {
                assert!(expected.contains(&id));
            }
            let mut hits = Vec::new();
            c.append_find_all(text, &mut hits);
            hits.sort_unstable_by_key(|h| h.id);
            assert!(hits.iter().map(|h| h.id).eq(expected.iter().copied()));
            assert!(hits.iter().all(|h| h.range()==(start..start+4)));
            assert_eq!(c.find(text).as_ref(), hits.first());
        }
    }
}
""")
    run(str(FMT),'--config','skip_children=true','--edition','2024',*FILES)
    run(str(FMT),'--check','--config','skip_children=true','--edition','2024',*FILES)
    run('git','diff','--check')
    patch = run('git','diff','--abbrev=8','--',*FILES)
    if PATCH.exists():
        assert patch==PATCH.read_bytes()
    else:
        PATCH.write_bytes(patch)
    run('git','apply','--reverse','--check',str(PATCH))
    run('git','checkout','--',*FILES)
    run('git','apply','--check',str(PATCH))
    run('git','apply',str(PATCH))
    assert patch==run('git','diff','--abbrev=8','--',*FILES)
    print(BASE)
    print(run('git','diff','--stat').decode(),end='')
