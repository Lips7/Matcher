from pathlib import Path
import subprocess
p=Path("matcher_rs/src/views/mapping/prefix.rs")
s=subprocess.check_output(["git","show",f"HEAD:{p}"]).decode()
s=s.replace('''    #[cfg(target_arch = "aarch64")]
    {
        neon(text, bit, table)
''','''    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        // SAFETY: the CPU supports this scanner.
        return unsafe { avx2(text, bit, table) };
    }
    #[cfg(target_arch = "aarch64")]
    {
        neon(text, bit, table)
''')
v=Path('/workspace/scratch/flow/other-log/avx2.rs').read_text().replace('''    // Each lead byte c0..ff needs one shuffle from the corresponding row.
    // ASCII other than normalized uppercase is either inert by ASCII_STAGES
    // or a potential deletion, always delegated to exact verification.''','''    // Only 0xc0..0xff can begin a non-ASCII scalar. One 16-byte row
    // per high nibble, repeated in each shuffle lane, covers this range.''')
v=v.replace('''    let classes=_mm256_set1_epi64x(0x8040_2010_0804_0201u64 as i64);''','''    // The low three bits after shifting select 1, 2, 4, ..., 128.
    let classes=_mm256_set1_epi64x(0x8040_2010_0804_0201u64 as i64);''')
v=v.replace('''        let ascii=if bit==super::Transform::NORMALIZE.bits(){''','''        // ASCII_STAGES proves that only uppercase normalization and
        // deletion can act on ASCII. Conservatively admit every ASCII
        // deletion candidate and leave dense blocks to the scalar walk.
        let ascii=if bit==super::Transform::NORMALIZE.bits(){''')
s=s.replace('\n#[cfg(target_arch = "aarch64")]\nfn neon',v+'\n#[cfg(target_arch = "aarch64")]\nfn neon')
s+='''

#[cfg(all(test,any(target_arch="x86",target_arch="x86_64")))]
#[path="../../../tests/unit/views/mapping/prefix.rs"]
mod tests;
'''
p.write_text(s)
