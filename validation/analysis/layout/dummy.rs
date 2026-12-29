#[inline(never)]
#[unsafe(no_mangle)]
pub fn tiny_walk(s: &str) -> (u32,usize) {
    let mut state = 0u32;
    for (i, c) in s.char_indices() {
        state = state.wrapping_mul(3) ^ (c as u32);
        if state == 31 {return (state,i)}
    }
    (state,s.len())
}
fn main(){assert_eq!(tiny_walk(std::hint::black_box("a")).0, 97)}
