use std::{
    hash::{DefaultHasher, Hash, Hasher},
    hint::black_box,
};

use matcher_rs::{ProcessType, reduce_text_process, reduce_text_process_emit, text_process};

pub fn proof(process: ProcessType, input: &str, query: &str) -> u64 {
    let mut proof = DefaultHasher::new();
    match query {
        "text" => text_process(process, input).hash(&mut proof),
        "reduce" => reduce_text_process(process, input).hash(&mut proof),
        "emit" => reduce_text_process_emit(process, input).hash(&mut proof),
        _ => unreachable!(),
    }
    proof.finish()
}

pub fn steps() -> [(&'static str, ProcessType); 15] {
    [
        ("variant", ProcessType::VariantNorm),
        ("delete", ProcessType::Delete),
        ("normalize", ProcessType::Normalize),
        ("romanize", ProcessType::Romanize),
        ("romanize-char", ProcessType::RomanizeChar),
        ("emoji", ProcessType::EmojiNorm),
        (
            "variant-delete-normalize",
            ProcessType::VariantNorm | ProcessType::Delete | ProcessType::Normalize,
        ),
        (
            "normalize-emoji",
            ProcessType::Normalize | ProcessType::EmojiNorm,
        ),
        (
            "variant-romanize-char",
            ProcessType::VariantNorm | ProcessType::RomanizeChar,
        ),
        (
            "delete-romanize",
            ProcessType::Delete | ProcessType::Romanize,
        ),
        (
            "normalize-romanize-char",
            ProcessType::Normalize | ProcessType::RomanizeChar,
        ),
        (
            "romanize-emoji",
            ProcessType::Romanize | ProcessType::EmojiNorm,
        ),
        (
            "variant-normalize",
            ProcessType::VariantNorm | ProcessType::Normalize,
        ),
        ("delete-emoji", ProcessType::Delete | ProcessType::EmojiNorm),
        (
            "romanize-romanize-char",
            ProcessType::Romanize | ProcessType::RomanizeChar,
        ),
    ]
}

pub fn inputs() -> [(&'static str, String); 3] {
    [
        ("dense", "國體 ＡＢＣ 中😀 ~ ".repeat(256)),
        (
            "sparse",
            format!(
                "{}國體 ＡＢＣ 中😀{}",
                "plain text ".repeat(128),
                " plain text".repeat(128)
            ),
        ),
        (
            "ascii-punctuation",
            "ABC-123! text_45 / TEST@domain.com #[]() ~ ".repeat(256),
        ),
    ]
}

#[inline]
pub fn query(process: ProcessType, input: &str, query: &str) -> usize {
    match query {
        "text" => black_box(text_process(process, black_box(input))).len(),
        "reduce" => black_box(reduce_text_process(process, black_box(input))).len(),
        "emit" => black_box(reduce_text_process_emit(process, black_box(input))).len(),
        _ => unreachable!(),
    }
}

#[allow(dead_code)]
pub fn load_case(name: &str) -> Option<(ProcessType, String)> {
    let inputs = inputs();
    for (step, process) in steps() {
        for (density, input) in &inputs {
            if name == format!("{step}-{density}") {
                return Some((process, input.clone()));
            }
        }
    }
    None
}
