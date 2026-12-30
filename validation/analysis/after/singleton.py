"""Generate the 8-byte alternative using first20's length-carrying callers."""
import subprocess
import tempfile
from pathlib import Path
import sys

HERE=Path(__file__).resolve().parent
SRC=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else HERE.parents[1]/'twentieth/inline'
BASE='0cdf6f4f42e97cc44fc64abcaa43e0d0e202515c'
DENSE='matcher_rs/src/search/dense.rs'
TEST='matcher_rs/tests/unit/search/dense.rs'
FILES=['matcher_rs/src/search/batch.rs',DENSE,'matcher_rs/src/search/lanes.rs',TEST]

def git(*args):
    return subprocess.check_output(['git','-C',str(SRC),*args])

def generate():
    assert git('rev-parse','HEAD').decode().strip()==BASE
    assert git('diff','--','matcher_rs/src','matcher_rs/tests')==(SRC.parent/'first20-all.patch').read_bytes()
    with tempfile.TemporaryDirectory(dir=HERE) as d:
        d=Path(d)
        for f in FILES:
            for key in ('old','new'):
                path=d/key/f
                path.parent.mkdir(parents=True,exist_ok=True)
                path.write_bytes(git('show',BASE+':'+f) if key=='old' else (SRC/f).read_bytes())
        p=d/'new'/DENSE
        s=p.read_text()
        a=s.index('    // Deliver the first width and suffix')
        b=s.index('struct Pattern {',a)
        s=s[:a]+'''    // A nonzero width proves both that this is a terminal and that
    // the output chain ends here. Other heads use the pattern table.
    sole_len: u32,
}

'''+s[b:]
        s=s.replace('''                            first: patterns[output as usize],
                            terminal_len: if a < start { (depth + 1) as u32 } else { 0 },''','''                            sole_len: if a < start && patterns[output as usize].suffix == NONE {
                                (depth + 1) as u32
                            } else {
                                0
                            },''')
        a=s.index('        let mut suffix = head.first.suffix;')
        b=s.index('    pub(super) fn state_index(',a)
        s=s[:a]+'''        let mut id = head.id;
        let sole_len = head.sole_len;
        std::iter::from_fn(move || {
            if id == NONE {
                return None;
            }
            let current = id as usize;
            if sole_len != 0 {
                id = NONE;
                return Some((current, sole_len as usize));
            }
            let row = &self.patterns[current];
            id = row.suffix;
            Some((current, row.len as usize))
        })
    }

'''+s[b:]
        s=s.replace('head.terminal_len','head.sole_len')
        s=s.replace('        // start earlier and an equal start would end later.', '''        // start earlier and an equal start would end later. Terminals
        // with more outputs also satisfy the ordinary depth check below.''')
        assert 'terminal_len' not in s and 'first: Pattern' not in s
        p.write_text(s)
        p=d/'new'/TEST
        p.write_bytes((d/'old'/TEST).read_bytes())
        with p.open('a') as out:
            out.write('''
#[test]
fn only_a_sole_terminal_can_skip_the_output_chain() {
    let words = ["abcd", "bc", "bc", "c", "bcx", "mno", "n"];
    for folded in [false, true] {
        let dfa = Dfa::build(&words, folded).unwrap();
        let check = |text: &[u8], len, ids: &[(usize, usize)]| {
            let mut state = 0;
            for &b in text {
                state = dfa.next_state(state, if folded { b.to_ascii_uppercase() } else { b });
            }
            assert!(dfa.is_match(state));
            assert_eq!(dfa.heads[dfa.state_index(state)].sole_len, len);
            assert_eq!(dfa.reports(state).collect::<Vec<_>>(), ids);
        };
        check(b"abc", 0, &[(1, 2), (2, 2), (3, 1)]);
        check(b"bc", 0, &[(1, 2), (2, 2), (3, 1)]);
        check(b"mn", 0, &[(6, 1)]);
        check(b"n", 1, &[(6, 1)]);
        check(b"bcx", 3, &[(4, 3)]);
        assert_eq!(dfa.earliest(b"abcd", 0), Some(Hit::new(0, 4, 0)));
        assert_eq!(dfa.earliest(b"bcx", 0), Some(Hit::new(0, 2, 1)));
        assert_eq!(dfa.earliest(b"mno", 0), Some(Hit::new(0, 3, 5)));
    }
}
''')
        subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',DENSE,TEST],cwd=d/'new',check=True)
        diff=subprocess.run(['git','diff','--no-index','--abbrev=8','old','new'],cwd=d,capture_output=True)
        assert diff.returncode==1,diff.stderr
        patch=diff.stdout.replace(b'a/old/',b'a/').replace(b'b/new/',b'b/')
        assert patch.count(b'diff --git ')==4
        subprocess.run(['git','apply','--check','--whitespace=error','-'],cwd=d/'old',input=patch,check=True)
        subprocess.run(['git','apply','--reverse','--check','-'],cwd=d/'new',input=patch,check=True)
        (HERE/'singleton-all.patch').write_bytes(patch)

if __name__=='__main__':
    generate()
