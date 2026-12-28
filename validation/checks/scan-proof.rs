#[test]
fn exhaustive_binary_first_proof() {
    fn strings(max: usize) -> Vec<String> {
        (1..=max)
            .flat_map(|len| {
                (0..1usize << len).map(move |n| {
                    (0..len)
                        .map(|i| if n >> i & 1 == 0 { 'a' } else { 'b' })
                        .collect()
                })
            })
            .collect()
    }
    let alphabet = strings(4);
    let docs = strings(6);
    let (mut pairs, mut matches, mut proved, mut wrong) = (0, 0, 0, 0);
    for i in 0..alphabet.len() {
        for j in 0..i {
            for k in 0..j {
                let words = [&*alphabet[i], &*alphabet[j], &*alphabet[k]];
                let dfa = Dfa::build(&words, false).unwrap();
                for text in &docs {
                    pairs += 1;
                    let reference = words
                        .iter()
                        .enumerate()
                        .filter_map(|(id, w)| {
                            text.find(w).map(|start| (start, start + w.len(), id))
                        })
                        .min()
                        .map(|(start, end, id)| Hit::new(start, end, id));
                    assert_eq!(dfa.earliest(text.as_bytes(), 0), reference);
                    let first = dfa.find(text.as_bytes(), 0);
                    assert_eq!(first.is_some(), reference.is_some());
                    let Some(hit) = first else { continue };
                    matches += 1;
                    wrong += usize::from(first != reference);
                    if dfa.first_starts_earliest(hit.pattern) {
                        assert_eq!(first, reference);
                        proved += 1;
                    }
                }
            }
        }
    }
    println!("pairs {pairs}, matches {matches}, proved {proved}, wrong if unchecked {wrong}");
    assert_eq!(
        (pairs, matches, proved, wrong),
        (511560, 342190, 243182, 9508)
    );
}
