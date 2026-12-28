//! Cross scripts, rule families and dictionary sizes without relying on a corpus.
//! Each cell interleaves misses, early, late and dense hits at three lengths.

use std::collections::HashSet;

use matcher_rs::Transform as T;

use super::{Dictionary, RuleKind, Runner, proof};

struct Stream(u64);

impl Stream {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 32) as usize % n
    }

    fn word(&mut self, alphabet: &[char], min: usize) -> String {
        (0..min + self.pick(6))
            .map(|_| alphabet[self.pick(alphabet.len())])
            .collect()
    }
}

pub(super) fn run(runner: &Runner, suite: &str) {
    for (script, letters) in [
        ("ascii", "abcdefghijklmnopqrstuvwxyz"),
        ("cyrillic", "абвгдеёжзийклмнопрстуфхцчшщъыьэюя"),
        (
            "han",
            "山水木石月日天空花草秋夏春冬雨风雪云星海河林湖江树沙竹青蓝红绿黄白黑金土火东西南北左右上下明夜光晨夕松柏梅兰鱼鸟",
        ),
        ("mixed", "abcdefgáéüλβγδεжзиклمنعكل深圳山河海空🌎🌱🍋🚲"),
    ] {
        let alphabet: Vec<_> = letters.chars().collect();
        for family in ["literal", "fold", "compound"] {
            for size in [32, 2048] {
                let case = format!("{script}-{family}-{size}");
                if runner.selected(suite, &case) {
                    measure(runner, suite, &case, &alphabet, family, size);
                }
            }
        }
    }
}

fn measure(runner: &Runner, suite: &str, case: &str, alphabet: &[char], family: &str, size: usize) {
    // Name-based seeds keep filters and execution order from changing the inputs.
    let mut seed = 0xcbf29ce484222325;
    proof::hash(&mut seed, suite.as_bytes());
    proof::hash(&mut seed, case.as_bytes());
    let (mut dict, mut text) = (Stream(seed), Stream(!seed));
    let mut rules = Vec::with_capacity(size);
    let mut examples = Vec::with_capacity(size);
    for id in 0..size {
        let word = dict.word(alphabet, 4);
        let (transform, rule, hit) = match family {
            "literal" => (T::NONE, word.clone(), word),
            "fold" => {
                let mut hit = word.to_uppercase();
                let mut transform = T::NORMALIZE;
                if id % 2 == 0 && word.chars().all(char::is_alphanumeric) {
                    transform |= T::DELETE;
                    hit.insert(hit.chars().next().unwrap().len_utf8(), '-');
                }
                (transform, word, hit)
            }
            "compound" => match id % 4 {
                0 => (T::NONE, format!(r"\b{word}\b"), word),
                1 => (T::NONE, format!("{word}~{}", dict.word(alphabet, 4)), word),
                2 => {
                    let other = dict.word(alphabet, 4);
                    (
                        T::NORMALIZE,
                        format!("{word}&{other}"),
                        format!("{word} {other}").to_uppercase(),
                    )
                }
                _ => (
                    T::NORMALIZE,
                    format!("{word}{{2,}}"),
                    format!("{word} {word}").to_uppercase(),
                ),
            },
            _ => unreachable!(),
        };
        rules.push((transform, id as u32, rule));
        examples.push(hit);
    }
    let kind = if family == "compound" {
        RuleKind::Expression
    } else {
        RuleKind::Literal
    };
    let (matcher, ns, digest) = runner.build_timed(Dictionary {
        kind,
        rules: &rules,
    });

    let mut documents = Vec::new();
    for row in 0..24 {
        let len = [3, 20, 180][row % 3] + text.pick(3);
        let mut words = Vec::new();
        for i in 0..len {
            let inject = match row % 4 {
                0 => false,
                1 => i == 0,
                2 => i + 1 == len,
                _ => i % 3 == 0,
            };
            words.push(if inject {
                examples[text.pick(size)].clone()
            } else {
                text.word(alphabet, 1)
            });
        }
        documents.push(words.join(" "));
    }
    let docs: Vec<_> = documents.iter().map(String::as_str).collect();
    assert_eq!(docs.iter().collect::<HashSet<_>>().len(), docs.len());
    // Chance substrings are valid. Check the mix as well as all query proofs.
    let stats = proof::validate(&matcher, &docs);
    assert!(
        stats.matching_docs < docs.len() && stats.hits > docs.len(),
        "{case}"
    );
    assert!(
        docs.iter()
            .any(|doc| matcher.find(doc).is_some_and(|m| m.start > doc.len() / 2)),
        "{case}"
    );
    let fingerprint = stats.comparison(digest);
    runner.build_row(suite, case, ns, fingerprint);
    runner.serial(suite, case, &matcher, &docs, fingerprint);
    runner.batch(suite, case, &matcher, &docs, fingerprint);
}
