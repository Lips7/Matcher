#![no_main]

mod check;

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use matcher_rs::Matcher;

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    transform_bits: u16,
    rule_id: u32,
    pattern: String,
    haystack: String,
}

fuzz_target!(|input: FuzzInput| {
    let Ok(transform) = matcher_rs::Transform::checked(input.transform_bits & 0x1ff) else {
        return;
    };
    let Ok(matcher) = Matcher::builder()
        .add_expression(input.rule_id, transform, input.pattern)
        .build()
    else {
        return;
    };

    check::queries(&matcher, &input.haystack);
});
