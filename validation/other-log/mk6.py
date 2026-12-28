from pathlib import Path
p=Path("matcher_rs/src/views/mapping/mod.rs")
s=p.read_text()
a=s.index('#[inline]\nfn unchanged_prefix(')
b=s.index('// Scalar folds',a)
s=s[:a]+'''// Keep all untested scalars, including those beyond a dense block.
#[inline]
fn untested(text:&str, _bits:u16)->&str {
    #[cfg(any(target_arch="x86", target_arch="x86_64"))]
    if text.len()>=128 && _bits.is_power_of_two() {
        return &text[prefix::skip(text,_bits)..];
    }
    text
}

pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    untested(text,bits).chars().any(|ch|scalar_mask(ch)&bits!=0)
}

'''+s[b:]
s=s.replace('''    let left = left + unchanged_prefix(&text[left..right], stage.keys.bits());
    text[left..right]''','''    let rest=untested(&text[left..right],stage.keys.bits());
    let left=right-rest.len();
    rest''')
p.write_text(s)
