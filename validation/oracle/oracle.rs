//! Independent Unicode scalar scanning oracle. Expected matches come only from str::find.
use matcher_rs::{Match, Matcher, Transform};

fn key(h: Match) -> (usize, usize, u32) {
    (h.start, h.end, h.id)
}

const ALPHABETS: [&str; 6] = [
    "abcdefghijkmnpqrstuvwxyz", // ASCII
    "éñüßøçåêîô",               // two-byte UTF-8
    "界北京語学生山川雨空花草", // three-byte UTF-8
    "🙂🚀🐈🍁🦊🌈",             // four-byte UTF-8
    "aé界🙂βЖאم",               // all lead widths, mixed scripts
    "αβγδεζηθικλμνοπ",          // Greek BMP
];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }
    fn pick(&mut self, n: usize) -> usize {
        ((self.next() >> 32) as usize) % n
    }
}

fn docs(words: &[String], alphabet: &[char], seed: u64) -> Vec<String> {
    let mut rng = Rng(seed);
    let mut mixed = String::new();
    for i in 0..800 {
        if i % 317 == 0 {
            mixed.push_str("ASCII-reset-");
        }
        if i % 83 == 0 {
            mixed.push_str(&words[(i * 7 + 3) % words.len()]);
        }
        mixed.push(alphabet[rng.pick(alphabet.len())]);
    }
    mixed.push_str(&"🚀".repeat(800));
    // Controlled intersections and overlapping suffixes, including duplicate literals.
    for w in words.iter().take(24) {
        mixed.push_str(w);
        if w.chars().count() > 1 {
            mixed.push_str(&w.chars().skip(1).collect::<String>());
        }
        mixed.push('🚀');
    }
    vec![String::new(), mixed]
}

fn verify(matcher: &Matcher, words: &[(u32, String)], texts: &[String]) -> (usize, usize) {
    let borrowed: Vec<&str> = texts.iter().map(String::as_str).collect();
    let b_any = matcher.batch_find_any(&borrowed);
    let b_is = matcher.batch_is_match(&borrowed);
    let b_find = matcher.batch_find(&borrowed);
    let b_ids = matcher.batch_match_ids(&borrowed);
    let b_all = matcher.batch_find_all(&borrowed);
    assert_eq!(borrowed.len(), b_any.len());
    let mut bytes = 0;
    for (i, text) in texts.iter().enumerate() {
        let mut expected: Vec<(usize, usize, u32)> = words
            .iter()
            .filter_map(|(id, w)| text.find(w).map(|s| (s, s + w.len(), *id)))
            .collect();
        expected.sort_unstable();
        let mut ids: Vec<u32> = expected.iter().map(|x| x.2).collect();
        ids.sort_unstable();
        ids.dedup();
        let single_find = matcher.find(text).map(key);
        assert_eq!(
            single_find,
            expected.first().copied(),
            "single find text={i}"
        );
        assert_eq!(
            b_find[i].map(key),
            expected.first().copied(),
            "batch find text={i}"
        );
        assert_eq!(
            matcher.is_match(text),
            !expected.is_empty(),
            "single is_match text={i}"
        );
        assert_eq!(b_is[i], !expected.is_empty(), "batch is_match text={i}");
        let single_any = matcher.find_any(text);
        let batch_any = b_any[i];
        for got in [single_any, batch_any] {
            assert_eq!(got.is_some(), !ids.is_empty(), "find_any presence text={i}");
            if let Some(id) = got {
                assert!(ids.contains(&id), "find_any id text={i}");
            }
        }
        let mut got_ids = matcher.match_ids(text);
        got_ids.sort_unstable();
        assert_eq!(got_ids, ids, "single match_ids text={i}");
        let mut got_batch_ids = b_ids[i].clone();
        got_batch_ids.sort_unstable();
        assert_eq!(got_batch_ids, ids, "batch match_ids text={i}");
        let mut got: Vec<_> = matcher.find_all(text).iter().copied().map(key).collect();
        got.sort_unstable();
        assert_eq!(got, expected, "single find_all text={i}");
        let mut got_batch: Vec<_> = b_all[i].iter().copied().map(key).collect();
        got_batch.sort_unstable();
        assert_eq!(got_batch, expected, "batch find_all text={i}");
        bytes += text.len();
    }
    (texts.len(), bytes)
}

fn main() {
    let sizes = [100usize, 101, 127, 128, 192, 256, 1024, 2048];
    let mut checked = 0usize;
    let mut bytes = 0usize;
    let mut dictionaries = 0usize;
    for alphabet in ALPHABETS {
        for size in sizes {
            let alphabet: Vec<char> = alphabet.chars().collect();
            let mut rng =
                Rng(0x6a09e667f3bcc909u64 ^ (size as u64).wrapping_mul(0x9e3779b97f4a7c15));
            let mut literals: Vec<String> = Vec::with_capacity(size);
            // Seed controlled suffix/prefix intersections, then fill with unique heterogeneous words.
            literals.push(format!("{}{}{}", alphabet[0], alphabet[1], alphabet[2]));
            literals.push(format!("{}{}", alphabet[1], alphabet[2]));
            literals.push(format!(
                "{}{}{}{}",
                alphabet[3], alphabet[0], alphabet[1], alphabet[2]
            ));
            for _ in 0..size * 100 {
                if literals.len() == size {
                    break;
                }
                let n = 2 + rng.pick(7);
                let w: String = (0..n).map(|_| alphabet[rng.pick(alphabet.len())]).collect();
                if !literals.contains(&w) {
                    literals.push(w);
                }
            }
            assert_eq!(literals.len(), size);
            // Equal literals with distinct ids test terminal sharing without changing requested size.
            literals[size - 1] = literals[0].clone();
            let entries: Vec<(u32, String)> = literals
                .into_iter()
                .enumerate()
                .map(|(i, w)| ((i as u32) * 7 + 5, w))
                .collect();
            let matcher = entries
                .iter()
                .fold(Matcher::builder(), |b, (id, w)| {
                    b.add_literal(*id, Transform::NONE, w)
                })
                .build()
                .expect("build oracle dictionary");
            let docs = docs(
                &entries.iter().map(|(_, w)| w.clone()).collect::<Vec<_>>(),
                &alphabet,
                size as u64 + 1,
            );
            let (n, b) = verify(&matcher, &entries, &docs);
            checked += n;
            bytes += b;
            dictionaries += 1;
        }
    }
    println!(
        "Passed {checked} documents ({bytes} UTF-8 bytes) over {dictionaries} dictionaries; single and batch find/is_match/find_any/match_ids/find_all agree with str::find."
    );
}
