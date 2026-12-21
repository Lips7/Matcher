#![no_main]

mod check;

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use matcher_rs::{Matcher, Transform};

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    transform_bits: u16,
    rule_id: u32,
    pattern: String,
    haystack: String,
}

fuzz_target!(|input: FuzzInput| {
    let transform = Transform::from_bits_truncate(input.transform_bits);
    let Ok(matcher) = Matcher::builder()
        .add_rule(input.rule_id, transform, input.pattern)
        .build()
    else {
        return;
    };

    check::queries(&matcher, &input.haystack);
});
