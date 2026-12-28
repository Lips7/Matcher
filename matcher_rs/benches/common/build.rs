use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use matcher_rs::Matcher;

// Accumulate at least the quick query window per sample. Time only construction,
// dropping the previous matcher outside the clock to keep peak memory bounded.
pub fn measure(build: impl Fn() -> Matcher) -> (Matcher, [u128; 5]) {
    let mut matcher = build();
    let mut samples = [0; 5];
    for ns in &mut samples {
        let mut elapsed = Duration::ZERO;
        let mut count = 0;
        while elapsed < Duration::from_millis(1) {
            drop(matcher);
            let start = Instant::now();
            matcher = black_box(build());
            elapsed += start.elapsed();
            count += 1;
        }
        *ns = (elapsed.as_nanos() + count / 2) / count;
    }
    (matcher, samples)
}
