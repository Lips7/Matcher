#![no_main]

mod check;

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use matcher_rs::{Matcher, Transform};

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    transform_bits: u16,
    text: String,
}

fuzz_target!(|input: FuzzInput| {
    let transform = Transform::from_bits_truncate(input.transform_bits);
    let builder = Matcher::builder()
        .add_rule(0, transform, "hello")
        .add_rule(1, transform, "你好")
        .add_rule(2, transform, "cafe")
        .add_rule(3, transform, "👍test");
    let Ok(matcher) = builder.build() else {
        return;
    };

    check::queries(&matcher, &input.text);
});
