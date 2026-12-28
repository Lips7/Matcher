from pathlib import Path
p=Path('matcher_rs/src/search/window.rs')
s=p.read_text().replace('    max_offset: usize,','    max_offset: usize,\n    gather: bool,')
s=s.replace('            pairs,','''            gather: pairs.is_none() && gather_supported(),
            pairs,''')
s=s.replace('        while pos <= limit && pos + LANES', '''        #[cfg(target_arch="x86_64")]
        if self.gather && bytes.len() >= 67 {
            // SAFETY: only enabled after gather_supported
            pos = unsafe {
                self.gather(bytes, |at| {
                    verify(at, load(&bytes[at..]), &mut limit)?;
                    Ok(limit)
                })?
            };
        }
        while pos <= limit && pos + LANES''')
s=s.replace('fn load_three(bytes:', '''fn gather_supported() -> bool {
    #[cfg(target_arch="x86_64")]
    return is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("bmi2");
    #[cfg(not(target_arch="x86_64"))]
    false
}

#[cfg(target_arch="x86_64")]
impl Windows {
    #[target_feature(enable="avx512f,bmi2")]
    unsafe fn gather(&self, bytes:&[u8], mut visit: impl FnMut(usize)->Result<usize,usize>) -> Result<usize, usize> {
        use std::arch::x86_64::*;
        let mut pos = 0;
        while pos + 67 <= bytes.len() {
            let group = &bytes[pos..pos+67];
            let lane = |i| {
                // SAFETY: a complete group has four 64-byte loads.
                let x = unsafe { _mm512_loadu_si512(group[i..][..64].as_ptr().cast()) };
                let k = _mm512_srli_epi32::<19>(_mm512_mullo_epi32(x,_mm512_set1_epi32((0x9e37_79b9_u32<<8) as i32)));
                // SAFETY: each index is a valid row number and mask is the first element of each 8-byte row.
                let mask = unsafe { _mm512_i32gather_epi32::<8>(k, self.rows.as_ptr().cast()) };
                let bit = _mm512_rolv_epi32(_mm512_set1_epi32(1),_mm512_srli_epi32::<24>(x));
                _mm512_test_epi32_mask(mask,bit)
            };
            let mut bits = _pdep_u64(lane(0) as u64,0x1111111111111111) |
                            _pdep_u64(lane(1) as u64,0x2222222222222222) |
                            _pdep_u64(lane(2) as u64,0x4444444444444444) |
                            _pdep_u64(lane(3) as u64,0x8888888888888888);
            while bits != 0 {
                let at = pos + bits.trailing_zeros() as usize;
                if visit(at)? != usize::MAX {return Ok(at+1);}
                bits &= bits-1;
            }
            pos += 64;
        }
        Ok(pos)
    }
}

fn load_three(bytes:''')
s=s.replace('#[derive(Clone, Copy, Default)]\nstruct Row','#[derive(Clone, Copy, Default)]\n#[repr(C)]\nstruct Row')
p.write_text(s)
