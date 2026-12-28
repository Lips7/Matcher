from pathlib import Path
import subprocess
def base(path):return subprocess.check_output(['git','show',f'HEAD:{path}']).decode()
p=Path('matcher_rs/build.rs')
s=base(p).replace('    fs::write(\n        out.join("transform_scalar_mask.bin"),','''    // For each transform, classify the UTF-8 lead byte and the top three
    // payload bits of its successor. ASCII keys ignore the following byte.
    let mut prefixes=[[0u8;256];u16::BITS as usize];
    for (code, &keys) in scalar_mask.iter().enumerate().filter(|&(_,m)|*m!=0) {
        let ch=char::from_u32(code as u32).unwrap();
        let mut bytes=[0;4];
        ch.encode_utf8(&mut bytes);
        let class=if ch.is_ascii(){u8::MAX}else{1<<((bytes[1]&63)>>3)};
        for (bit,table) in prefixes.iter_mut().enumerate(){
            if keys&(1<<bit)!=0 {table[bytes[0] as usize]|=class;}
        }
    }
    fs::write(out.join("transform_prefix.bin"), prefixes.as_flattened()).unwrap();
    fs::write(
        out.join("transform_scalar_mask.bin"),''')
p.write_text(s)
p=Path('matcher_rs/src/views/mapping/mod.rs')
s=base(p)
a=s.index('pub(crate) fn may_change(')
b=s.index('// Scalar folds',a)
s=s[:a]+'''#[cfg(any(target_arch="x86", target_arch="x86_64"))]
mod prefix;

#[inline]
fn unchanged_prefix(text:&str,bits:u16)->usize {
    #[cfg(any(target_arch="x86", target_arch="x86_64"))]
    if text.len()>=128 && bits.is_power_of_two() {
        return prefix::skip(text,bits);
    }
    0
}

pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    let start=unchanged_prefix(text,bits);
    text[start..].chars().any(|ch|scalar_mask(ch)&bits!=0)
}

'''+s[b:]
s=s.replace('''    // Each skipped block is ASCII, so both offsets are UTF-8 boundaries.
    text[left..right]''','''    let left=left+unchanged_prefix(&text[left..right],stage.keys.bits());
    text[left..right]''')
p.write_text(s)
