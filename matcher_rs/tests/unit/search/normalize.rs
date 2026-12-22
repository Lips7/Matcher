use super::*;
use crate::views::Transform;

fn check(needle: &str, text: &str) {
    let index = Index::build(&[needle], true).unwrap();
    let view = Transform::NORMALIZE.projected(text);
    let expected = index
        .first_literal(&view.text)
        .map(|span| view.original(span));
    let actual = match index.normalize_scan(text) {
        NormalizeScan::Found(range) => Some(range),
        NormalizeScan::Miss => None,
        NormalizeScan::Resume(start) => {
            assert!(text.is_char_boundary(start));
            let suffix = Transform::NORMALIZE.projected(&text[start..]);
            index.first_literal(&suffix.text).map(|span| {
                let range = suffix.original(span);
                start + range.start..start + range.end
            })
        }
    };
    assert_eq!(actual, expected, "needle={needle:?}, text={text:?}");
}

#[test]
fn windows_preserve_boundaries_and_source_coordinates() {
    for needle in [
        "a".to_owned(),
        format!("{}b", "a".repeat(63)),
        format!("{}b", "a".repeat(64)),
    ] {
        for offset in [
            0, 1, 62, 63, 64, 65, 510, 511, 512, 513, 1023, 2046, 2047, 2048, 2049, 2111, 2112,
            2113, 4096,
        ] {
            let text = format!(
                "{}{}{}",
                "x".repeat(offset),
                needle.to_ascii_uppercase(),
                "X".repeat(600)
            );
            check(&needle, &text);
            check(&needle, &"X".repeat(offset + 100));
        }
    }
    for offset in [
        0, 62, 63, 64, 510, 511, 512, 513, 1023, 2046, 2047, 2048, 2049, 2105, 2106, 2107, 2111,
        2112, 2113, 4096,
    ] {
        let prefix = "x".repeat(offset);
        check("affi", &format!("{prefix}Aﬃ trailing"));
        check("ffi", &format!("{prefix}ﬃ trailing"));
        check("needle", &format!("{prefix}ＮＥＥＤＬＥ trailing"));
        check("needle", &format!("{prefix}😀 nothing"));
        check("needle", &format!("NEEDLE{prefix}😀"));
    }
    check("needle", &format!("{}NEEＤＬＥ", "x".repeat(2106)));
    check("needle", &format!("{}NEEDLE😀", "x".repeat(2106)));
}
