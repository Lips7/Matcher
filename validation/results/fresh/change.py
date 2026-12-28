from pathlib import Path
d=Path('matcher_rs/benches')
p=d/'corpus/timing.rs'
s=p.read_text().replace('pub type Measure', "pub type Query<'a> = dyn FnMut() -> usize + Send + 'a;\npub type Measure").replace('&mut dyn FnMut() -> usize', "&mut Query<'_>")
p.write_text(s)
p=d/'suite/runner.rs'
s=p.read_text().replace('use dictionary::Dictionary;', 'use dictionary::Dictionary;\npub use timing::Query;')
i=s.index('pub trait Profiler')
s=s[:i]+s[i:].replace('&mut dyn FnMut() -> usize', "&mut Query<'_>")
p.write_text(s)
p=d/'suite/stream.rs'
s=p.read_text().replace('mut query: impl FnMut(&[&str]) -> Vec<T>,','mut query: impl FnMut(&[&str]) -> Vec<T> + Send,').replace('count: impl Fn(&T) -> usize,','count: impl Fn(&T) -> usize + Sync,').replace('single: impl Fn(&str) -> T,','single: impl Fn(&str) -> T + Sync,').replace('batch: impl Fn(&[&str]) -> Vec<T>,','batch: impl Fn(&[&str]) -> Vec<T> + Send,').replace('reuse<T: Eq + std::fmt::Debug>', 'reuse<T: Eq + std::fmt::Debug + Send>').replace('batch: impl Fn(&[&str], &mut Vec<Vec<T>>),','batch: impl Fn(&[&str], &mut Vec<Vec<T>>) + Sync,')
p.write_text(s)
p=d/'profile.rs'
p.write_text(p.read_text().replace('&mut dyn FnMut() -> usize',"&mut runner::Query<'_>"))
p=d/'memory.rs'
s=p.read_text().replace('static ALLOCATOR: Memory = Memory;', 'static ALLOCATOR: Memory = Memory;')
s=s.replace('impl runner::Profiler for Memory {','struct Profile { fresh: bool }\n\nimpl runner::Profiler for Profile {').replace('''    fn query(&self, run: &mut dyn FnMut() -> usize) {
        measure("first", &mut *run);
        measure("reuse", run);
    }''','''    fn query(&self, run: &mut runner::Query<'_>) {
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
    }''')
s=s.replace('    assert!(args.next().is_none(), "usage: memory [suite/]case query");','''    let fresh = match args.next().as_deref() {
        None => false,
        Some("--fresh-thread") if query != "build" && args.next().is_none() => true,
        _ => panic!("usage: memory [suite/]case query [--fresh-thread]"),
    };''').replace('Some((query, &ALLOCATOR))','Some((query, &Profile { fresh }))')
p.write_text(s)
