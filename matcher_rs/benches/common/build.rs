use std::{hint::black_box, time::Instant};

use matcher_rs::Matcher;

// Drop each dictionary outside the measured interval and before the next build.
pub fn measure(build: impl Fn() -> Matcher) -> (Matcher, [u128; 5]) {
    let mut matcher = build();
    let mut samples = [0; 5];
    for ns in &mut samples {
        drop(matcher);
        let start = Instant::now();
        matcher = black_box(build());
        *ns = start.elapsed().as_nanos();
    }
    samples.sort_unstable();
    (matcher, samples)
}
