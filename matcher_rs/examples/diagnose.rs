//! Measure one verified query pass without collecting timings.
#[path = "../benches/suite/runner.rs"]
mod runner;

use matcher_rs::{Matcher, instrumentation};
use serde_json::json;
use std::cell::RefCell;

#[derive(Default)]
struct Report {
    plans: RefCell<Vec<instrumentation::Plan>>,
    workload: RefCell<Option<serde_json::Value>>,
    counters: RefCell<Option<serde_json::Value>>,
}

impl runner::Profiler for Report {
    fn dictionary(&self, m: &Matcher) {
        self.plans.borrow_mut().push(instrumentation::plan(m));
    }
    fn workload(&self, suite: &str, case: &str, docs: usize, proof: u64) {
        self.workload.replace(Some(
            json!({"suite":suite,"case":case,"docs":docs,"proof":format!("{proof:016x}")}),
        ));
    }
    fn query(&self, run: &mut dyn FnMut() -> usize) {
        instrumentation::clear_scratch();
        rayon::broadcast(|_| instrumentation::clear_scratch());
        let mut pass = || {
            instrumentation::reset();
            let output = std::hint::black_box(run());
            (output, instrumentation::snapshot())
        };
        let (first_count, first) = pass();
        let (reuse_count, reuse) = pass();
        assert_eq!(first_count, reuse_count, "inconsistent result counts");
        self.counters
            .replace(Some(json!({"first":first,"reuse":reuse})));
    }
    fn build(&self, build: &dyn Fn() -> Matcher) -> Matcher {
        instrumentation::reset();
        build()
    }
}
fn main() {
    let mut args = std::env::args().skip(1);
    let case = args.next().expect("expected [suite/]case");
    let query = args.next().unwrap_or_else(|| "match_ids_into".to_string());
    assert!(
        args.next().is_none(),
        "usage: diagnose [suite/]case [query]"
    );
    let report = Report::default();
    runner::run(
        runner::Tier::Full,
        Some(case.clone()),
        Some((query.clone(), &report)),
        Default::default(),
    );
    let counters = report.counters.into_inner();
    let json = json!({"case":case,"query":query,"workload":report.workload.into_inner(),"plans":report.plans.into_inner(),"counters":counters});
    println!("{}", serde_json::to_string_pretty(&json).unwrap());
}
