#![no_main]

mod check;

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use matcher_rs::Matcher;

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    transform_bits: u16,
    text: String,
}

fuzz_target!(|input: FuzzInput| {
    let Ok(transform) = matcher_rs::Transform::checked(input.transform_bits & 0x1ff) else {
        return;
    };
    let builder = Matcher::builder()
        .add_expression(0, transform, "hello")
        .add_expression(1, transform, "你好")
        .add_expression(2, transform, "cafe")
        .add_expression(3, transform, "👍test");
    let Ok(matcher) = builder.build() else {
        return;
    };

    check::queries(&matcher, &input.text);
});
