use super::{Bitmap, Seen};

#[test]
fn promotion_and_lane_reuse_preserve_distinct_ids() {
    let mut bitmap = Bitmap::default();
    let mut seen = Seen::new(100_000, &mut bitmap);
    for generation in 0..3 {
        seen.restart(0);
        assert!(!seen.insert(0));
        for id in [31, 32, 63] {
            assert!(seen.insert(id));
            assert!(!seen.insert(id));
        }
        assert_eq!(
            seen.bitmap.generation,
            if generation == 0 { 0 } else { generation + 1 }
        );
        assert!(seen.insert(99_999));
        for id in [32, 0, 63, 99_999, 31] {
            assert!(!seen.insert(id));
        }
        assert!(seen.insert(33));
    }
}

#[test]
fn generation_wrap_clears_words_outside_the_current_dictionary() {
    let mut bitmap = Bitmap::default();
    let fill = |bitmap: &mut Bitmap, len| {
        let mut seen = Seen::new(len, bitmap);
        for id in [0, 1, 2, 3, len - 1] {
            assert!(seen.insert(id));
        }
    };
    fill(&mut bitmap, 1024);
    bitmap.generation = u32::MAX;
    fill(&mut bitmap, 5);
    assert_eq!(bitmap.generation, 1);
    assert_eq!(bitmap.words[31], (0, 0));
    fill(&mut bitmap, 1024);
}
