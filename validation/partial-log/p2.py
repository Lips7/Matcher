from pathlib import Path
from subprocess import check_output
src=Path('matcher_rs/src/search')
def orig(p):return check_output(['git','show',f'HEAD:{p}']).decode()
p=src/'simd/mod.rs'
s=orig(p).replace('    fn load(bytes: &[u8]) -> Self;', '''    fn load(bytes: &[u8]) -> Self;
    // A backend with masked loads can probe a single short vector.
    fn partial<P: Probe>(_probe: &P, _bytes: &[u8]) -> Option<Self> {
        None
    }''')
s=s.replace('fn candidates<V: Block>(&self, bytes: &[u8]) -> V','fn candidates<V: Block>(&self, load: impl Fn(usize) -> V) -> V')
s=s.replace('V::load(bytes)','load(0)').replace('std::array::from_fn(|i| V::load(&bytes[i..]))','std::array::from_fn(load)')
for i in range(1,6):s=s.replace(f'V::load(&bytes[{i}..])',f'load({i})')
s=s.replace('    let mut pos = 0;', '''    if bytes.len() < size {
        if let Some(v) = V::partial(probe, bytes) {
            v.visit(0, &mut visit)?;
            return ControlFlow::Continue(bytes.len() - P::EXTRA);
        }
        return ControlFlow::Continue(0);
    }
    let mut pos = 0;''')
s=s.replace('.candidates::<V>(&bytes[pos..pos + size])','.candidates::<V>(|i| V::load(&bytes[pos + i..pos + size]))')
s=s.replace('.candidates::<V>(&bytes[base..])','.candidates::<V>(|i| V::load(&bytes[base + i..]))')
p.write_text(s)
p=src/'simd/x86.rs'
s=orig(p).replace('$bits:expr) => {','$bits:expr $(, $masked_load:ident, $masked_move:ident)?) => {')
s=s.replace('                fn and(self, other: Self) -> Self {','''                $(
                fn partial<P: Probe>(probe: &P, bytes: &[u8]) -> Option<Self> {
                    let n = bytes.len().checked_sub(P::EXTRA)?;
                    if !(1..64).contains(&n) {
                        return None;
                    }
                    let active = (1u64 << n) - 1;
                    let result = probe.candidates(|i| {
                        let slice = &bytes[i..][..n];
                        // SAFETY: only the first n lanes are enabled and
                        // the checked slice contains exactly those bytes.
                        Self(unsafe { $masked_load(active, slice.as_ptr().cast()) })
                    });
                    // SAFETY: this block is local to the detected ISA.
                    // Padding cannot contribute candidates outside the slice.
                    Some(Self(unsafe { $masked_move(active, result.0) }))
                }
                #[inline(always)]
                )?
                fn and(self, other: Self) -> Self {''')
s=s.replace('_mm512_setzero_si512())\n);','''_mm512_setzero_si512()),
    _mm512_maskz_loadu_epi8, _mm512_maskz_mov_epi8
);''')
p.write_text(s)
p=src/'window.rs'
p.write_text(orig(p).replace('&& bytes.len() >= 64','&& bytes.len() >= 16'))
p=src/'filter.rs'
p.write_text(orig(p).replace('text.len() < 64','text.len() < 16'))
