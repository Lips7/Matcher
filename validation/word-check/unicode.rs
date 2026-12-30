use std::io::{self, Write};
fn main() {
    eprintln!("Rust Unicode {:?}",char::UNICODE_VERSION);
    let word: Vec<u8>=(0..=0x10ffff).map(|cp| u8::from(char::from_u32(cp)
        .is_some_and(|c| c=='_' || c.is_alphanumeric()))).collect();
    io::stdout().lock().write_all(&word).unwrap();
}
