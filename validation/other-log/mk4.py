from pathlib import Path
import subprocess
def base(path):return subprocess.check_output(['git','show',f'HEAD:{path}']).decode()
p=Path('matcher_rs/src/views/mapping/compact.rs')
p.write_text(base(p))
p=Path('matcher_rs/src/views/mapping/mod.rs')
s=p.read_text()
a=s.index('struct Masks {')
b=s.index('#[inline]\nfn changes(',a)
new=s[a:b]+'''#[inline]
fn skip(text:&str,bits:u16)->usize{
    if text.len()<128 {return 0;}
    let Some(table)=tables(bits) else {return 0};
    let mut base=0;
    #[cfg(any(target_arch="x86",target_arch="x86_64"))]
    while let Some(window)=text.as_bytes()[base..].first_chunk::<65>() {
        let mut pending=unsafe{candidates(table,window)};
        if pending.count_ones()>8{break;}
        while pending!=0 {
            let start=base+pending.trailing_zeros() as usize;
            let ch=text[start..].chars().next().unwrap();
            if scalar_mask(ch)&bits!=0 {return start;}
            pending&=pending-1;
        }
        base+=64;
    }
    text.ceil_char_boundary(base)
}

'''
s=base(p)
s=s.replace('''pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    text.chars().any''',new+'''pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    text[skip(text,bits)..].chars().any''')
s=s.replace('''    // Each skipped block is ASCII, so both offsets are UTF-8 boundaries.
    text[left..right]''','''    let left=left+skip(&text[left..right],stage.keys.bits());
    text[left..right]''')
p.write_text(s)
