from pathlib import Path
from subprocess import check_output
src=Path('matcher_rs/src/search')
def orig(p):return check_output(['git','show',f'HEAD:{p}']).decode()
p=src/'window.rs'
s=orig(p).replace('&& bytes.len() >= 64','&& self.use_vector(pairs.backend, bytes)')
s=s.replace('    // Only complete SIMD blocks are probed. A scalar tail may still match.', '''    // Keep the scalar scan for small inputs with an immediate candidate.
    // The first probe only chooses a scanner. Both start at byte zero.
    #[inline]
    fn use_vector(&self, backend: super::simd::Backend, bytes: &[u8]) -> bool {
        bytes.len() >= 64
            || (bytes.len() >= 32 && backend.masked_loads() && !self.candidate(load(bytes)))
    }

    // A scalar tail may still match after the vector probes.''')
p.write_text(s)
p=src/'filter.rs'; p.write_text(orig(p).replace('Only complete SIMD blocks are probed. A scalar tail may still match.', 'A scalar tail may still match after the vector probes.').replace('Process only complete vectors. Return the first untested start for','Return the first untested start for'))
p=src/'simd/mod.rs'
s=p.read_text().replace('//! The scanner owns complete blocks only. Callers verify candidates','//! Each vector covers complete starts. Callers verify candidates')
s=s.replace('        pub(in crate::search) fn multiplier(self) -> u8 {','''        pub(in crate::search) fn masked_loads(self) -> bool {
            false
        }

        pub(in crate::search) fn multiplier(self) -> u8 {''')
s=s.replace('    fn candidates<V: Block>(&self, load: impl Fn(usize) -> V) -> V;', '''    // Every offset is at most EXTRA. The caller supplies the same
    // number of valid starts in each load, even in a partial block.
    fn candidates<V: Block>(&self, load: impl Fn(usize) -> V) -> V;''')
s=s.replace('        let [a, b, c, d] = [load(0), load(1), load(2), load(3)];', '''        // Keep all four loads in the backend's target-feature scope.
        let [a, b, c, d] = [load(0), load(1), load(2), load(3)];''')
s=s.replace('    if pos != 0 && pos + P::EXTRA < bytes.len()', '    if pos + P::EXTRA < bytes.len()')
p.write_text(s)
p=src/'simd/x86.rs'
s=p.read_text().replace('    pub(in crate::search) fn multiplier(self) -> u8 {','''    #[inline]
    pub(in crate::search) fn masked_loads(self) -> bool {
        matches!(self.0, Width::Vbmi)
    }

    pub(in crate::search) fn multiplier(self) -> u8 {''')
s=s.replace('                #[inline(always)]\n                $(\n                fn partial','                $(\n                #[inline(always)]\n                fn partial')
s=s.replace('                #[inline(always)]\n                )?\n                fn and','                )?\n                #[inline(always)]\n                fn and')
s=s.replace('$bits:expr $(, $masked_load:ident, $masked_move:ident)?) => {','$bits:expr\n     $(, $masked_load:ident, $masked_move:ident)?) => {')
s=s.replace('    _mm512_maskz_loadu_epi8, _mm512_maskz_mov_epi8','    _mm512_maskz_loadu_epi8,\n    _mm512_maskz_mov_epi8')
p.write_text(s)
p=Path('matcher_rs/tests/unit/search/simd.rs')
s=orig(p).replace('    if tail != 0 {','''    if backend.masked_loads() {
        assert_eq!(tail, bytes.len().saturating_sub(P::EXTRA));
    }
    if tail != 0 {''')
s+=Path('../partial-log/equal.rs').read_text()
p.write_text(s)
