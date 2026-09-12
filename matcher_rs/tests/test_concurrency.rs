use std::{sync::Arc, thread};

use matcher_rs::{ProcessType, SimpleMatcherBuilder};

const _: () = {
    #[allow(dead_code)]
    fn assert_send_sync<T: Send + Sync>() {}
    #[allow(dead_code)]
    fn check() {
        assert_send_sync::<matcher_rs::SimpleMatcher>();
    }
};

#[test]
fn test_multithreaded_matching() {
    let matcher = Arc::new(
        SimpleMatcherBuilder::new()
            .add_word(ProcessType::None, 1, "apple")
            .add_word(ProcessType::None, 2, "banana")
            .add_word(ProcessType::VariantNorm, 3, "测试")
            .build()
            .unwrap(),
    );

    let mut handles = Vec::new();

    for i in 0..10 {
        let matcher_clone = Arc::clone(&matcher);
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                if i % 2 == 0 {
                    assert!(matcher_clone.is_match("I have an apple"));
                    assert!(matcher_clone.is_match("測試")); // Traditional triggers VariantNorm
                } else {
                    assert!(matcher_clone.is_match("banana split"));
                    let results = matcher_clone.process("apple banana 测试");
                    assert_eq!(results.len(), 3);
                }
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}

#[test]
fn test_concurrent_same_state_matrix() {
    // Each thread should have its own state and not interfere with others.
    let matcher = Arc::new(
        SimpleMatcherBuilder::new()
            .add_word(ProcessType::None, 1, "a&b")
            .build()
            .unwrap(),
    );

    let h1 = thread::spawn({
        let matcher = Arc::clone(&matcher);
        move || {
            // This thread only sees "a", so it shouldn't match "a&b"
            for _ in 0..1000 {
                assert!(!matcher.is_match("a"));
            }
        }
    });

    let h2 = thread::spawn({
        let matcher = Arc::clone(&matcher);
        move || {
            // This thread sees both "a" and "b", so it SHOULD match "a&b"
            for _ in 0..1000 {
                assert!(matcher.is_match("a b"));
            }
        }
    });

    h1.join().unwrap();
    h2.join().unwrap();
}

#[test]
fn test_reentrant_scan_panics() {
    // Calling any matcher method from within a for_each_match callback on the
    // same thread must panic with a clear message — not produce aliased-&mut
    // UB.
    let matcher = Arc::new(
        SimpleMatcherBuilder::new()
            .add_word(ProcessType::None, 1, "hello")
            .build()
            .unwrap(),
    );

    let m = Arc::clone(&matcher);
    let result = thread::spawn(move || {
        m.for_each_match("hello world", |_r| {
            // Nested scan on the same thread — process always uses
            // walk_and_scan_with and must trigger the ScanGuard
            // panic.
            let _ = m.process("hello");
            false
        });
    })
    .join();

    assert!(result.is_err(), "nested scan on the same thread must panic");
    if let Err(payload) = result {
        let msg = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("");
        assert!(
            msg.contains("re-entrant") || msg.contains("reentrant"),
            "panic message should describe re-entrancy: {msg:?}"
        );
    }
}

#[test]
fn test_concurrent_different_matchers() {
    // Two matchers of very different sizes on different threads.
    let small = Arc::new(
        SimpleMatcherBuilder::new()
            .add_word(ProcessType::None, 1, "alpha")
            .add_word(ProcessType::None, 2, "beta")
            .build()
            .unwrap(),
    );

    let mut large_builder = SimpleMatcherBuilder::new();
    let mut large_words = Vec::new();
    for i in 0..500u32 {
        large_words.push(format!("pattern{i}"));
    }
    for (i, w) in large_words.iter().enumerate() {
        large_builder = large_builder.add_word(ProcessType::None, i as u32, w);
    }
    let large = Arc::new(large_builder.build().unwrap());

    let h1 = thread::spawn({
        let m = Arc::clone(&small);
        move || {
            for _ in 0..500 {
                assert!(m.is_match("alpha"));
                assert!(!m.is_match("gamma"));
                assert_eq!(m.process("alpha beta").len(), 2);
            }
        }
    });

    let h2 = thread::spawn({
        let m = Arc::clone(&large);
        move || {
            for _ in 0..500 {
                assert!(m.is_match("pattern0"));
                assert!(m.is_match("pattern499"));
                assert!(!m.is_match("patternXXX"));
            }
        }
    });

    h1.join().unwrap();
    h2.join().unwrap();
}
