"""Generate independent source and test patches from the immutable baseline."""
from pathlib import Path
import difflib,subprocess
repo=Path('/workspace/Matcher')
root=Path(__file__).resolve().parent
def read(path):
    return subprocess.check_output(['git','show','9b9fdadf:'+path],cwd=repo,text=True)
def write(name,path,s):
    formatted=subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true'],input=s,capture_output=True,text=True,check=True)
    script=''.join(difflib.unified_diff(read(path).splitlines(True),formatted.stdout.splitlines(True),fromfile='a/'+path,tofile='b/'+path))
    (root/f'retire-{name}.patch').write_text(script)
pos='matcher_rs/src/query/position.rs'
s=read(pos)
a=s.index('                    complete &= target.threshold == 1;')
b=s.index('                if complete {',a)
assert s[a:b].count('scratch.ids.joined')==1
s=s[:a]+'''                    // For a counted condition, retire this spelling only
                    // on the hit that records its required end. A different
                    // alternative can still improve the first interval.
                    if positions {
                        let crossed = scratch.record_position(
                            target,
                            &(source.start + source_base..source.end + source_base),
                        );
                        complete &= target.threshold == 1 || crossed;
                    } else if target.threshold == 1 || scratch.count(target.fact, target.threshold)
                    {
                        scratch.ids.joined(self, target.fact, goal, witness)?;
                    } else {
                        complete = false;
                    }
                }
'''+s[b:]
write('cross',pos,s)
s=read(pos)
i=s.index('            if !group.raw_words.is_empty() {')
s=s[:i]+'''            // Counted byte-DFA scans can retire repeated spellings once
            // the input reaches the full evidence block size. Keep all
            // witness shortcuts and independent start scans unchanged.
            let retire = |goal| {
                !matches!(goal, Goal::Witness)
                    && (text.len() >= crate::search::MIN_BLOCK_BYTES
                        || (text.len() >= crate::search::MIN_EVIDENCE_BYTES
                            && !group.uncounted
                            && group.quads.is_none()
                            && group.index.dfa().is_some()))
            };
'''+s[i:]
s=s.replace('if text.len() >= crate::search::MIN_BLOCK_BYTES {\n                    return self.scan_folded::<true, true>', 'if retire(goal) {\n                    return self.scan_folded::<true, true>')
s=s.replace('if !matches!(goal, Goal::Witness) && text.len() >= crate::search::MIN_BLOCK_BYTES {','if retire(goal) {',1)
assert s.count('if retire(goal) {')==2
write('medium',pos,s)
path='matcher_rs/tests/unit/compiler/input.rs'
s=read(path)
i=s.index('#[test]\nfn folded_repetition_keeps_other_scopes_alternatives_and_counts_live')
s=s[:i]+r'''#[test]
fn counted_spellings_retire_without_hiding_other_proofs() {
    for remap in [false, true] {
        let build = |scopes: &[P]| {
            let mut builder = Matcher::builder();
            for &scope in scopes {
                for (id, rule) in [
                    "aa{2,}&end~late",
                    "pie|applepiepiex{2,}",
                    "cat{2}",
                    "end&bad{0,2}",
                    r"\bcat\b{3,}",
                    "s{2,}",
                    "s|ss{3}",
                ]
                .into_iter()
                .enumerate()
                {
                    builder = builder.add_expression(
                        2 * id as u32 + u32::from(scope == P::NORMALIZE),
                        scope,
                        rule,
                    );
                }
                if remap && scope == P::NONE {
                    builder = builder.add_expression(20, scope, "Cat{2,}");
                }
            }
            builder.build().unwrap()
        };
        let both = build(&[P::NONE, P::NORMALIZE]);
        let exact = build(&[P::NONE]);
        let folded = build(&[P::NORMALIZE]);
        let group = if remap {
            both.compiled.combined_index().unwrap()
        } else {
            both.compiled.joint_fold().unwrap()
        };
        assert_eq!(!group.raw_words.is_empty(), remap);
        assert!(!group.uncounted && group.quads.is_none() && group.index.dfa().is_some());
        for len in [383, 384, 4095, 4096, 8193] {
            for (head, tail) in [
                // The third overlapping hit cannot erase a late veto.
                ("aaaa", "end"),
                ("aaaa", "end LATE"),
                // Two short hits precede an alternative with an earlier start.
                ("applepiepiex", "pie"),
                // One expansion yields two equal source endpoints and a suffix.
                ("ß", ""),
                ("ß", "s"),
                ("ss", "SS"),
                // Shared thresholds, guard failures and raw aliases.
                ("cat cat", ""),
                ("bad bad", "end"),
                ("bad bad bad", "bad end"),
                ("scat scat", "cat CAT cat cat"),
                ("CAT cat Cat", "Cat cat"),
            ] {
                let text = format!("{head}{}{tail}", " ".repeat(len - head.len() - tail.len()));
                let mut expected = exact.find_all(&text);
                expected.extend(folded.find_all(&text));
                expected.sort_by_key(|hit| hit.id);
                assert_eq!(checked_positions(&both, &text), expected, "{len} {head} {tail}");
            }
        }
    }
}

'''+s[i:]
write('tests',path,s)
