"""Generate the shared-borrow prototype from the committed Rust sources, offline."""
import subprocess as sp
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parents[2]
REPO = SCRATCH.parent/'Matcher'
FMT = SCRATCH/'rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustfmt'
BASE = '74e6c8ea57ea20c7c798c9b78df44ecb6f49aed6'
FILES = ['matcher_rs/'+p+'/batch.rs' for p in ('src/matcher','src/query','tests/unit/query')]
PATCH = HERE/'scratch27-all.patch'


def edit(path, old, new):
    src = path.read_text()
    assert src.count(old)==1
    path.write_text(src.replace(old,new))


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
    public,query,tests = [root/f for f in FILES]
    for api,method in [('match_ids_into','all'),('find_all_into','all_positions')]:
        line = f'            |text, slot| self.{api}(text, slot),'
        edit(public,line,line+f'\n            |text, scratch, slot| self.compiled.{method}(text, scratch, slot),')
    line = "    fallback: impl Fn(&'t str, &mut Vec<T>),"
    edit(query,line,line+"\n    general: impl Fn(&'t str, &mut super::Scratch, &mut Vec<T>),")
    target = """        for (slot, &doc) in output.iter_mut().zip(texts) {
            fallback(doc, slot);
        }"""
    edit(query,target,"""        // General rows use the same consumers as single-document queries.
        // Literal plans can recurse into a remainder that needs this scratch.
        if !compiled.literal_queries() {
            return super::SCRATCH.with_borrow_mut(|scratch| {
                for (slot, &doc) in output.iter_mut().zip(texts) {
                    slot.clear();
                    if !doc.is_empty() {
                        general(doc, scratch, slot);
                    }
                }
            });
        }
"""+target)
    tests.write_text(tests.read_text()+r"""
#[test]
fn general_batch_reuses_rows_across_edits_counts_and_late_vetoes() {
    let repeated = "word ".repeat(crate::search::MIN_BLOCK_BYTES / 5 + 1);
    let veto = format!("{repeated}stop");
    let edited = format!("{repeated}ＳＴＯＰ");
    let mut docs = [
        "word", "", "WORD", "word stop", "ＷＯＲＤ", "aaaaa", "aaaaaa",
        "aaaaaaa", "a", "éword", "k003 test", "blue kiwi pear lime",
        &repeated, &veto, &edited,
    ];
    for counted in [false, true] {
        for sparse in [false, true] {
            let mut b = Matcher::builder()
                .add_expression(1, Transform::NONE, r"\bword\b~stop")
                .add_expression(2, Transform::NORMALIZE, r"\bword\b~stop")
                .add_expression(3, Transform::NORMALIZE, if counted { "aaaa{2,3}" } else { "aaaa~stop" });
            if sparse {
                b = b.add_expression(4, Transform::NONE, "blue&kiwi&pear&lime");
            }
            for i in 0..16 {
                let scope = if i % 2 == 0 { Transform::NONE } else { Transform::NORMALIZE };
                b = b.add_expression(10+i, scope, format!("k{i:03}&test~deny"));
            }
            let m = b.build().unwrap();
            assert!(m.compiled.joint_fold().is_some());
            assert_eq!(m.compiled.facts.masks.is_none(), sparse);
            assert!(m.batch_match_ids(&[&veto])[0].is_empty());
            let mut hits = m.batch_find_all(&docs);
            let mut ids = m.batch_match_ids(&docs);
            for n in [15, 1, 7, 8, 0, 15] {
                docs.rotate_left(4);
                let rows = &docs[..n];
                m.batch_find_all_into(rows, &mut hits);
                m.batch_match_ids_into(rows, &mut ids);
                assert_eq!((hits.len(), ids.len()), (n, n));
                for (i, &text) in rows.iter().enumerate() {
                    let mut expected = m.find_all(text);
                    expected.sort_unstable_by_key(|h| h.id);
                    hits[i].sort_unstable_by_key(|h| h.id);
                    ids[i].sort_unstable();
                    assert_eq!(hits[i], expected, "{text:?}");
                    assert!(ids[i].iter().copied().eq(expected.iter().map(|h| h.id)));
                }
            }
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
