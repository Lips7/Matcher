"""Assemble candidate diffs only from immutable 9b9fdadf. No worktree edits."""
from pathlib import Path
import subprocess,difflib
base='9b9fdadf'
repo='/workspace/Matcher'
def read(path):
    return subprocess.check_output(['git','-C',repo,'show',base+':'+path],text=True)
def patch(path,old,new):
    return ''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/'+path,tofile='b/'+path))
path='matcher_rs/src/search/window.rs'
original=read(path)
for mode in ('hash','full'):
    s=original.replace('    max_offset: usize,','    max_offset: usize,\n    multiplier: u32,')
    start=s.index('// Shifting the multiplier')
    end=s.index('fn bit(',start)
    s=s[:start]+'''const PRODUCT: u32 = 0x9e37_79b9;
const TRIGRAM: u32 = PRODUCT << 8;

fn row(x: u32, multiplier: u32) -> usize {
    (x.wrapping_mul(multiplier) >> (32 - ROWS.ilog2())) as usize
}

'''+s[end:]
    s=s.replace('        let mut freq = vec![0u32; ROWS];','''        // A three-byte anchor must reach the same bucket for every
        // following byte, including the zero padding at EOF. Otherwise
        // all four bytes can distinguish entries in the same bucket.
        let multiplier = if words.iter().any(|w| w.len() == 3) {
            TRIGRAM
        } else {
            PRODUCT
        };
        let mut freq = vec![0u32; ROWS];''')
    s=s.replace('freq[row(x)]','freq[row(x, TRIGRAM)]').replace('freq[row(x >> 8)]','freq[row(x >> 8, TRIGRAM)]')
    s=s.replace('                    let k = row(x);\n                    u64::from(freq[k] + freq[row(x >> 8, TRIGRAM)]) * (1 + u64::from(rows[k].len))',
        '''                    let k = row(x, TRIGRAM);
                    u64::from(freq[k] + freq[row(x >> 8, TRIGRAM)])
                        * (1 + u64::from(rows[k].start))''' if mode=='hash' else '''                    u64::from(freq[row(x, TRIGRAM)] + freq[row(x >> 8, TRIGRAM)])
                        * (1 + u64::from(rows[row(x, multiplier)].len))''')
    s=s.replace('            let k = row(x);',('''            // Keep anchor selection independent of the verifier hash.
            // Use the unassigned start fields for trigram counts.
            rows[row(x, TRIGRAM)].start += 1;
''' if mode=='hash' else '')+'            let k = row(x, multiplier);')
    if mode=='hash':
        s=s.replace('        let pairs = vector.and_then','''        for entry in &entries {
            rows[row(entry.bytes, TRIGRAM)].start = 0;
        }
        let pairs = vector.and_then''')
    s=s.replace('            max_offset,','            max_offset,\n            multiplier,')
    s=s.replace('index.rows[row(x)]','index.rows[row(x, multiplier)]').replace('index.rows[row(entry.bytes)]','index.rows[row(entry.bytes, multiplier)]')
    s=s.replace('self.rows[row(x)]','self.rows[row(x, self.multiplier)]')
    p=Path('lit7-'+mode+'.rs');p.write_text(s)
    subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',p], check=True)
    body=p.read_text()
    Path('lit7-'+mode+'.patch').write_text(patch(path,original,body))
    p.unlink()
test='matcher_rs/tests/unit/search/window.rs'
before=read(test)
after=before+'''
#[test]
fn four_byte_anchors_can_share_the_first_three_bytes() {
    use crate::search::Patterns;
    // The scalar window path is available even without SIMD. Include NUL
    // and bytes with the same low five bits as the anchor's fourth byte.
    let words: Vec<_> = (0..=127u8).map(|i| format!("key{}", char::from(i))).collect();
    let refs: Vec<_> = words.iter().map(String::as_str).collect();
    let windows = super::Windows::build(&refs, None).unwrap();
    let packed = words.concat();
    let ends: Vec<u32> = (1..=128).map(|n| 4 * n).collect();
    let patterns = Patterns { text: &packed, ends: &ends };
    for pad in [0, 31, 64] {
        let prefix = "_".repeat(pad);
        assert_eq!(windows.any(patterns, &format!("{prefix}key")), Ok(None));
        for (id, word) in words.iter().enumerate() {
            let text = format!("{prefix}{word}");
            assert_eq!(windows.any(patterns, &text), Ok(Some(id)));
            let hit = windows.first(patterns, &text, false).unwrap().unwrap();
            assert_eq!((hit.pattern, hit.start, hit.end), (id, pad, text.len()));
        }
    }
}
'''
p=Path('lit7-test.rs')
p.write_text(after)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',p],check=True)
Path('lit7-tests.patch').write_text(patch(test,before,p.read_text()))
p.unlink()
