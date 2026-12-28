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

fn main() {
 let mode=std::env::args().nth(1).unwrap();
 let repeat=if mode=="shared"{8}else{1};
 let n=8192u32;
 let mut builder=Matcher::builder();
 let mut text=String::new();
 if mode!="veto" {text.push_str("gate ");}
 for i in 0..n {
   let k=i/repeat;
   builder=builder.add_expression(i,matcher_rs::Transform::NONE, format!("gate&key{k:05}~bad{i:05}"));
   if mode!="veto" && i%repeat==0 {text.push_str(&format!("key{k:05} "));}
   if mode=="veto" || mode=="both" {text.push_str(&format!("bad{i:05} "));}
 }
 let m=builder.build().unwrap();
 let mut ids=Vec::with_capacity(n as usize);
 measure("cold", || m.match_ids_into(&text,&mut ids));
 assert_eq!(ids.len(),if matches!(mode.as_str(),"both"|"veto"){0}else{n as usize});
 measure("warm", || m.match_ids_into(&text,&mut ids));
}
