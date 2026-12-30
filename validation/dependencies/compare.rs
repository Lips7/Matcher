use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static CHECKED: AtomicUsize = AtomicUsize::new(0);
static CUT: AtomicUsize = AtomicUsize::new(0);
static EMPTY: AtomicUsize = AtomicUsize::new(0);
fn main() {
    use crate::compiler::{Compiled, RuleSpec};
    use std::fs::read_to_string;
    let read = |path: &str| read_to_string(format!("data/external/{path}")).unwrap();
    println!("fixture\trows\thits\ttable\tentered\tcut\tempty");
    for line in read("index.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[0];
        let list = read(&format!("{name}.rules"))
            .lines()
            .enumerate()
            .map(|(i, s)| RuleSpec {
                id: i as u32,
                kind: RuleKind::Expression,
                transform: if i % 2 == 0 {
                    Transform::NONE
                } else {
                    Transform::NORMALIZE
                },
                text: s.to_owned().into(),
            })
            .collect();
        let engine = Compiled::build(list).unwrap();
        let mut hits = 0;
        let mut n = 0;
        for row in read(&format!("{name}.docs")).lines() {
            let first = engine.find(row);
            let mut all = Vec::new();
            engine.append_find_all(row, &mut all);
            assert_eq!(
                first,
                all.into_iter().min_by_key(|m| (m.start, m.end, m.id)),
                "{name} {n}"
            );
            hits += usize::from(first.is_some());
            n += 1;
        }
        assert_eq!(n, fields[2].parse::<usize>().unwrap());
        println!(
            "{name}\t{n}\t{hits}\t{}\t{}\t{}\t{}",
            usize::from(!engine.facts.pending.is_empty()),
            CHECKED.swap(0, Relaxed),
            CUT.swap(0, Relaxed),
            EMPTY.swap(0, Relaxed)
        );
    }
}
