#![no_main]

#[path = "../../tests/fixtures/count_oracle.rs"]
mod count_oracle;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let Some((header, body)) = input.split_first_chunk::<5>() else {
        return;
    };
    let caps = std::array::from_fn(|i| usize::from(header[i] % 5) + 1);
    let text: String = body
        .iter()
        .take(64)
        .map(|b| char::from(b'a' + b % 5))
        .collect();
    count_oracle::check(usize::from(header[4] % 11) + 1, caps, &text);
});
