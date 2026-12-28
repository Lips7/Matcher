use matcher_rs::{Matcher, Transform as T};
use std::{hint::black_box, time::Instant};
#[inline(never)]
fn run_search(m: &Matcher, docs: &[String], repeat: usize) -> usize {
    let mut v = vec![];
    let mut n = 0;
    for _ in 0..repeat {
        for doc in docs {
            m.find_all_into(black_box(doc), &mut v);
            n += black_box(v.len());
        }
    }
    n
}
fn main() {
    let mut args = std::env::args().skip(1);
    let repeats = args.next().unwrap().parse::<usize>().unwrap();
    let mut state = 713542u32;
    let mut word = |len| {
        (0..len)
            .map(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (b'a' + ((state >> 19) % 26) as u8) as char
            })
            .collect::<String>()
    };
    let mut b = Matcher::builder();
    for i in 0..64 {
        b = b.add_expression(i, T::NONE, format!("{}&{}", word(5), word(6)));
    }
    let m = b.build().unwrap();
    for width in [48, 64, 128, 256, 383, 512] {
        let d = (0..16).map(|_| word(width)).collect::<Vec<_>>();
        let r = (repeats / width).max(1);
        assert_eq!(run_search(&m, &d, 1), 0);
        let start = Instant::now();
        let n = run_search(&m, &d, r);
        println!("{width}\t{}\t{}", r * d.len(), start.elapsed().as_nanos());
        assert_eq!(n, 0);
    }
}
