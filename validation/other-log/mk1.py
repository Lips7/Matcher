from pathlib import Path
p=Path("matcher_rs/build.rs")
s=p.read_text()
s=s.replace('    fs::write(\n        out.join("transform_scalar_mask.bin"),','''    // For valid UTF-8, the first byte and low six bits of its successor
    // determine the scalar if it occupies at most two bytes. Longer prefixes
    // contribute a superset of the scalars sharing that prefix.
    let mut prefix = vec![0u16; 1<<14];
    for (code,&mask) in scalar_mask.iter().enumerate() {
        if mask==0 {continue}
        let ch=char::from_u32(code as u32).unwrap();
        let mut bytes = [0u8;4];
        ch.encode_utf8(&mut bytes);
        if ch.is_ascii() {
            for b in 0..64 {prefix[(b<<8)|code]|=mask;}
        } else {
            prefix[usize::from(u16::from_le_bytes([bytes[0],bytes[1]]) & 0x3fff)]|=mask;
        }
    }
    fs::write(out.join("transform_prefix.bin"), prefix.into_iter().flat_map(u16::to_le_bytes).collect::<Vec<_>>()).unwrap();
    fs::write(
        out.join("transform_scalar_mask.bin"),''')
p.write_text(s)
p=Path("matcher_rs/src/views/mapping/mod.rs")
s=p.read_text()
s=s.replace('''pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    text.chars().any(|ch| scalar_mask(ch) & bits != 0)
}''','''static PREFIX_MASK: &[[u8; 2]] =
    include_bytes!(concat!(env!("OUT_DIR"), "/transform_prefix.bin"))
        .as_chunks::<2>()
        .0;

#[inline]
fn prefix(window: &[u8;5], at: usize) -> u64 {
    let code = u16::from_le_bytes([window[at],window[at+1]]) & 0x3fff;
    u64::from(u16::from_le_bytes(PREFIX_MASK[code as usize]))
}

#[inline]
fn changes(text: &str, bits:u16) -> impl Iterator<Item=(usize,char,u16)> + '_ {
    let mut cursor=0;
    let mut pending=0u64;
    let pattern=0x0001_0001_0001_0001u64 * u64::from(bits);
    std::iter::from_fn(move || {
        loop {
            if pending!=0 {
                let slot=pending.trailing_zeros() as usize /16;
                pending &= !(65535u64<<(slot*16));
                let start=cursor-4+slot;
                let ch=text[start..].chars().next().unwrap();
                let mask=scalar_mask(ch)&bits;
                if mask!=0 {return Some((start,ch,mask));}
            } else if let Some(window)=text.as_bytes()[cursor..].first_chunk::<5>() {
                pending=(prefix(window,0) | prefix(window,1)<<16 | prefix(window,2)<<32 | prefix(window,3)<<48)&pattern;
                cursor+=4;
            } else {
                cursor = text.ceil_char_boundary(cursor);
                let start=cursor;
                let ch=text[start..].chars().next()?;
                cursor+=ch.len_utf8();
                let mask=scalar_mask(ch)&bits;
                if mask!=0 {return Some((start,ch,mask));}
            }
        }
    })
}

pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    if text.len() >= 96 {return changes(text,bits).next().is_some();}
    text.chars().any(|ch| scalar_mask(ch) & bits != 0)
}''')
s=s.replace('''    text[left..right]
        .char_indices()
        .filter_map(move |(start, ch)| {''','''    changes(&text[left..right], stage.keys.bits())
        .filter_map(move |(start, ch, _)| {''')
p.write_text(s)
p=Path("matcher_rs/src/views/mapping/compact.rs")
s=p.read_text()
a=s.index('    let mut rest = text;')
b=s.index('        let choice = if mask',a)
s=s[:a]+'''    let mut edits = super::changes(text,pipeline.bits());
    std::iter::from_fn(move || {
        let (start,ch,mask)=edits.next()?;
        let end=start+ch.len_utf8();
'''+s[b:]
p.write_text(s)
