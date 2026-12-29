"""Generate standalone trial diff from 9b9fdadf, without touching a checkout."""
from pathlib import Path
import subprocess,difflib
repo='/workspace/Matcher'
def read(path):
    return subprocess.check_output(['git','-C',repo,'show','9b9fdadf:'+path],text=True)
def patch(path,old,new):
    formatted=subprocess.check_output(['rustfmt','--edition','2024','--config','skip_children=true'],input=new,text=True)
    return ''.join(difflib.unified_diff(old.splitlines(True),formatted.splitlines(True),fromfile='a/'+path,tofile='b/'+path))
path='matcher_rs/src/search/window.rs'
original=read(path)
s=original.replace('    max_offset: usize,','    max_offset: usize,\n    multiplier: u32,')
start=s.index('// Shifting the multiplier')
end=s.index('fn bit(',start)
s=s[:start]+'''const PRODUCT: u32 = 0x9e37_79b9;
const TRIGRAM: u32 = PRODUCT << 8;

fn row(x: u32, multiplier: u32) -> usize {
    (x.wrapping_mul(multiplier) >> (32 - ROWS.ilog2())) as usize
}

'''+s[end:]
s=s.replace('freq[row(x)]','freq[row(x, TRIGRAM)]').replace('freq[row(x >> 8)]','freq[row(x >> 8, TRIGRAM)]').replace('let k = row(x);','let k = row(x, TRIGRAM);')
s=s.replace('        let mut index = Self {','''        // The vector witness scanner probes buckets directly, without a
        // fourth-byte mask. Separate entries that differ in that byte when
        // every anchor includes it. Scalar plans keep their trigram filter.
        let mut multiplier = TRIGRAM;
        if pairs.is_some() && entries.iter().all(|e| e.len >= 4) {
            multiplier = PRODUCT;
            for entry in &entries {
                rows[row(entry.bytes, TRIGRAM)] = Row::default();
            }
            for entry in &entries {
                let r = &mut rows[row(entry.bytes, multiplier)];
                r.mask |= bit(entry.bytes);
                r.len += 1;
            }
        }
        let mut index = Self {''')
s=s.replace('            max_offset,','            max_offset,\n            multiplier,')
s=s.replace('index.rows[row(x)]','index.rows[row(x, multiplier)]').replace('index.rows[row(entry.bytes)]','index.rows[row(entry.bytes, multiplier)]')
s=s.replace('self.rows[row(x)]','self.rows[row(x, self.multiplier)]')
Path('lit7-controls-vector.patch').write_text(patch(path,original,s))
path='matcher_rs/tests/unit/search/window.rs'
original=read(path)
new=original+'''
#[test]
fn vector_buckets_separate_anchors_with_the_same_trigram() {
    use crate::search::Patterns;
    // All fourth bytes occur in pairs with the same low five bits.
    // One trigram makes the first three pair masks selective on any backend.
    let words: Vec<_> = (0..16u8)
        .chain(32..48)
        .map(|i| format!("key{}", char::from(i)))
        .collect();
    if super::pairs::backend(words.len()).is_none() {
        return;
    }
    let refs: Vec<_> = words.iter().map(String::as_str).collect();
    let windows = super::Windows::build(&refs, None).unwrap();
    let packed = words.concat();
    let ends: Vec<u32> = (1..=32).map(|n| 4 * n).collect();
    let patterns = Patterns {text: &packed, ends: &ends};
    for pad in [0, 31, 64] {
        let prefix = "_".repeat(pad);
        assert_eq!(windows.any(patterns, &format!("{prefix}key")), Ok(None));
        for (id,word) in words.iter().enumerate() {
            assert_eq!(windows.bucket(super::load(word.as_bytes())).len(),1);
            let text=format!("{prefix}{word}");
            assert_eq!(windows.any(patterns,&text),Ok(Some(id)));
            let hit=windows.first(patterns,&text,false).unwrap().unwrap();
            assert_eq!((hit.pattern,hit.start,hit.end),(id,pad,text.len()));
        }
    }
}
'''
Path('lit7-controls-tests.patch').write_text(patch(path,original,new))
