use matcher_rs::Matcher;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

#[global_allocator]
static ALLOCATOR: Memory = Memory;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);

struct Memory;
fn allocated(n: usize) {
    CALLS.fetch_add(1, Relaxed);
    PEAK.fetch_max(LIVE.fetch_add(n, Relaxed) + n, Relaxed);
}

// SAFETY: All operations delegate unchanged layouts and pointers to System.
// Bookkeeping uses only non-allocating atomic operations.
unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The caller provides a valid allocation layout.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            allocated(layout.size());
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        // SAFETY: ptr was allocated by System with this layout.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: System owns ptr and the caller guarantees the new size is valid.
        let result = unsafe { System.realloc(ptr, layout, size) };
        if !result.is_null() {
            LIVE.fetch_sub(layout.size(), Relaxed);
            allocated(size);
        }
        result
    }
}

fn measure<T>(phase: &str, run: impl FnOnce() -> T) -> T {
    let initial = LIVE.load(Relaxed);
    PEAK.store(initial, Relaxed);
    CALLS.store(0, Relaxed);
    let result = black_box(run());
    let calls = CALLS.load(Relaxed);
    let peak = PEAK.load(Relaxed).saturating_sub(initial);
    let retained = LIVE.load(Relaxed) as i128 - initial as i128;
    println!("{phase}\t{calls}\t{peak}\t{retained}");
    result
}

use matcher_rs::Transform as T;
use std::path::Path;

// The compiler simplifies an unconditional ASCII VARIANT literal to NONE.
// Both arms retain the same parsed terms, pipelines and ordinary indexes.
// FoldedLiterals::build rejects the VARIANT arm by the public transform.
fn mixed(panel: &str, dir: &str) {
    let dir = Path::new(dir);
    let index = std::fs::read_to_string(dir.join("index.tsv")).unwrap();
    for line in index.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let name = fields[0];
        if fields[1] != "mixed" || !name.contains("-short-") {
            continue;
        }
        let words = std::fs::read_to_string(dir.join(format!("{name}.rules"))).unwrap();
        let raw = words
            .lines()
            .enumerate()
            .find(|(i, w)| i % 2 == 0 && w.is_ascii())
            .map(|(i, _)| i);
        let added = usize::from(raw.is_none());
        for (mode, transform) in [("variant", T::VARIANT), ("ordinary", T::NONE)] {
            let label = format!("{panel}\t{name}\t{}\t{added}\t{mode}", fields[3]);
            measure(&label, || {
                let mut b = Matcher::builder();
                for (i, w) in words.lines().enumerate() {
                    let t = if raw == Some(i) {
                        transform
                    } else if i % 2 == 0 {
                        T::NONE
                    } else {
                        T::NORMALIZE
                    };
                    b = b.add_expression(i as u32, t, w);
                }
                if added != 0 {
                    b = b.add_literal(u32::MAX, transform, "sparse");
                }
                b.build().unwrap()
            });
        }
    }
}
fn main() {
    println!("group\tname\trules\tadded\tmode\talloc_or_realloc\tpeak_extra_bytes\tnet_bytes");
    mixed("scope", "../../twentyfifth/scope/prepared/data/external");
    mixed("hold", "../../twentyfifth/hold/data/external");
    for (mode, t) in [("variant", T::VARIANT), ("ordinary", T::NONE)] {
        let m = Matcher::builder()
            .add_literal(1, t, "STRASSE")
            .add_literal(2, T::NORMALIZE, "straße")
            .add_literal(3, T::NORMALIZE, "straße 2")
            .build()
            .unwrap();
        let mut ids = Vec::with_capacity(3);
        for n in [40, 4000] {
            let doc = "Straße ".repeat(n);
            for pass in ["first", "again"] {
                let label = format!("ids\t{n}-{pass}\t3\t0\t{mode}");
                measure(&label, || m.match_ids_into(&doc, &mut ids));
                assert_eq!(ids, &[2]);
            }
        }
    }
}
