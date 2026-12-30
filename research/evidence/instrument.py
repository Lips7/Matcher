from pathlib import Path
import shutil,sys,subprocess
d=Path(sys.argv[1])
out=Path('probe')
if out.exists():
    raise FileExistsError(out)
shutil.copytree(d/'matcher_rs/src', out/'matcher_rs/src')
shutil.copyfile(d/'matcher_rs/README.md',out/'matcher_rs/README.md')
src=Path('matcher_rs/tests/unit/compiler/input.rs')
(out/src).parent.mkdir(parents=True,exist_ok=True)
shutil.copyfile(d/src,out/src)
with open('stream27-all.patch','rb') as patch:
    subprocess.run(['patch','--batch','--quiet','-p1'],cwd=out,stdin=patch,check=True)
ff=Path('matcher_rs/src/query/literals/first.rs')
old=(d/ff).read_text()
p=out/ff
s=p.read_text()
i=old.index('    pub(crate) fn first_literal(')
s+='\nimpl Compiled {\n'+old[i:].replace('fn first_literal(', 'fn first_before(')
def update(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a)
    s=s.replace(a,b)
update('let mut copied = 0;', '''crate::record("eligible",1);
    crate::record("skipped",offset);
    let mut copied = 0;''')
update('let end = offset + at + ch.len_utf8();','''let end = offset + at + ch.len_utf8();
        crate::record("scalars",1);
        crate::record("source",ch.len_utf8());''')
update('state = dfa.next_state(state, byte);','''crate::record("steps",1);
            state = dfa.next_state(state, byte);''')
update('let len = dfa.pattern_len(pattern);','''crate::record("outputs",1);
                    let len = dfa.pattern_len(pattern);''')
update('if let Some(id) = posting(pattern, range.clone()) {','''if len > copied {
                        crate::record("reverse",1);
                        crate::record("reverse_bytes",range.len());
                    }
                    if let Some(id) = posting(pattern, range.clone()) {''')
update('if let Some(word) = &posting.raw','''crate::record("raw_checks",usize::from(posting.raw.is_some()));
                    if let Some(word) = &posting.raw''')
update('&& text[range] != **word\n                    {','''&& text[range] != **word
                    {
                        crate::record("rejected",1);''')
update('// A width-preserving fold can change the bytes', '''match group.pipeline {
        Transform::NONE => { crate::record("raw_views",1); crate::record("raw_view_bytes",view.text.len()); }
        Transform::NORMALIZE => {
            crate::record("norm_views",1);
            crate::record("norm_view_bytes",view.text.len());
            if matches!(view.text, std::borrow::Cow::Owned(_)) {
                crate::record("owned",1);
                crate::record("owned_bytes",view.text.len());
            }
            if !view.has_identity_offsets() {
                crate::record("mapped",1);
                crate::record("mapped_bytes",view.text.len());
            }
        }
        _ => unreachable!(),
    }
    // A width-preserving fold can change the bytes''')
update('let prefix = &text[..text.floor_char_boundary(cut)];','''crate::record("prefix_calls",1);
    let prefix = &text[..text.floor_char_boundary(cut)];''')
i=s.index('fn first_before(')
s=s[:i]+s[i:].replace('if let Some(dfa) = group.stream_dfa(text, Goal::First) {','''if let Some(dfa) = group.stream_dfa(text, Goal::First) {
                crate::record("stream_calls",1);''').replace('if let Some(plan) = group.shift(text) {','''if let Some(plan) = group.shift(text) {
                crate::record("shift_calls",1);''').replace('for group in self.query_groups(text, None, true) {','''for group in self.query_groups(text, None, true) {
            crate::record("groups",1);
            if group.single_literal_proof() { crate::record("single_literal",1); }''')
p.write_text(s)
lib=Path('matcher_rs/src/lib.rs')
(out/lib).write_text((d/lib).read_text()+'\ninclude!("../../../driver.rs");\n')
