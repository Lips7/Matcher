#[target_feature(enable = "sve")]
pub(super) unsafe fn has_uppercase(bytes: &[u8]) -> bool {
    use std::arch::aarch64::*;

    let lanes = svcntb() as usize;
    let mut offset = 0;
    while offset < bytes.len() {
        let active = svwhilelt_b8_u64(offset as u64, bytes.len() as u64);
        // SAFETY: active lanes are within the remaining initialized bytes.
        let v = unsafe { svld1_u8(active, bytes.as_ptr().add(offset)) };
        let delta = svsub_n_u8_x(active, v, b'A');
        if svptest_any(active, svcmple_n_u8(active, delta, b'Z' - b'A')) {
            return true;
        }
        offset += lanes;
    }
    false
}
