//! Measure requested heap bytes in an isolated process, outside all CPU benchmarks.
#[path = "suite/runner.rs"]
mod runner;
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

struct Profile {
    fresh: bool,
}

impl runner::Profiler for Profile {
    fn query(&self, run: &mut runner::Query<'_>) {
        // Validation has queried the matcher on the current thread. Move only
        // the measured passes to isolate their scratch from that earlier use.
        let mut passes = || {
            let first = measure(if self.fresh { "fresh" } else { "first" }, &mut *run);
            assert_eq!(first, measure("reuse", &mut *run));
        };
        if self.fresh {
            std::thread::scope(|scope| scope.spawn(passes).join().unwrap());
        } else {
            passes();
        }
    }
    fn build(&self, build: &dyn Fn() -> Matcher) -> Matcher {
        measure("build", build)
    }
}
fn main() {
    let mut args = std::env::args().skip(1).filter(|arg| arg != "--bench");
    let case = args.next().expect("expected [suite/]case");
    let query = args.next().expect("expected query");
    let fresh = match args.next().as_deref() {
        None => false,
        Some("--fresh-thread") if query != "build" && args.next().is_none() => true,
        _ => panic!("usage: memory [suite/]case query [--fresh-thread]"),
    };
    println!("phase\talloc_or_realloc\tpeak_extra_bytes\tnet_bytes");
    runner::run(
        runner::Tier::Full,
        Some(case),
        Some((query, &Profile { fresh })),
        Default::default(),
    );
}
