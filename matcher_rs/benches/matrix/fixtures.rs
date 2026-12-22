use matcher_rs::{Matcher, Transform};

pub struct Case {
    pub name: &'static str,
    pub rules: Vec<(Transform, u32, String)>,
    pub text: String,
    pub expected: usize,
}

pub fn cases() -> Vec<Case> {
    let dense_compound = "alpha beta ".repeat(1_489);
    let mut cases = vec![
        case("diacritic-hit", Transform::DIACRITIC, "éx", "e\u{301}x", 1),
        case("confusable-hit", Transform::CONFUSABLE, "a", "а", 1),
        case("digit-hit", Transform::DIGIT, "12", "壹二", 1),
        case("tiny-miss", Transform::NONE, "cat", "bus", 0),
        case("tiny-hit", Transform::NONE, "cat", "a cat", 1),
        case(
            "ascii-long-early",
            Transform::NONE,
            "needle",
            &format!("needle{}", " filler".repeat(4_096)),
            1,
        ),
        case(
            "ascii-long-late",
            Transform::NONE,
            "needle",
            &format!("{} needle", " filler".repeat(4_096)),
            1,
        ),
        case(
            "ascii-proof-edge-hit-64",
            Transform::NONE,
            "needle",
            &format!("{}needle", " ".repeat(58)),
            1,
        ),
        case(
            "ascii-proof-edge-hit-65",
            Transform::NONE,
            "needle",
            &format!("{}needle", " ".repeat(59)),
            1,
        ),
        case(
            "ascii-proof-edge-miss-64",
            Transform::NONE,
            "needle",
            &"x".repeat(64),
            0,
        ),
        case(
            "ascii-proof-edge-miss-65",
            Transform::NONE,
            "needle",
            &"x".repeat(65),
            0,
        ),
        case(
            "ascii-long-miss",
            Transform::NONE,
            "needle",
            &" filler".repeat(4_096),
            0,
        ),
        case(
            "normalize-short-hit",
            Transform::NORMALIZE,
            "needle",
            "a NEEDLE here",
            1,
        ),
        case(
            "normalize-short-miss",
            Transform::NORMALIZE,
            "needle",
            "a SAMPLE here",
            0,
        ),
        case(
            "normalize-long-uppercase-early",
            Transform::NORMALIZE,
            "needle",
            &format!("NEEDLE{}", " UPPERCASE FILLER".repeat(4_096)),
            1,
        ),
        case(
            "normalize-long-uppercase-late",
            Transform::NORMALIZE,
            "needle",
            &format!("{} NEEDLE", " UPPERCASE FILLER".repeat(4_096)),
            1,
        ),
        case(
            "normalize-unicode-expanded-early",
            Transform::NORMALIZE,
            "ffi",
            &format!("ﬃ{}", " UPPERCASE FILLER".repeat(4_096)),
            1,
        ),
        case(
            "normalize-unicode-expanded-late",
            Transform::NORMALIZE,
            "ffi",
            &format!("{} ﬃ", " UPPERCASE FILLER".repeat(4_096)),
            1,
        ),
        case(
            "normalize-ascii-prefix-unicode-hit",
            Transform::NORMALIZE,
            "needle",
            &format!("{}ＮＥＥＤＬＥ", "plain ASCII ".repeat(512)),
            1,
        ),
        case(
            "normalize-cross-64-hit",
            Transform::NORMALIZE,
            "needle",
            &format!("{}NEEDLE{}", "X".repeat(62), "X".repeat(128)),
            1,
        ),
        case(
            "normalize-long-ascii-miss",
            Transform::NORMALIZE,
            "needle",
            &" unchanged ASCII text".repeat(512),
            0,
        ),
        case(
            "normalize-long-ascii-lowercase-miss",
            Transform::NORMALIZE,
            "needle",
            &" unchanged ascii text".repeat(512),
            0,
        ),
        case("emoji-short", Transform::EMOJI, "grinning_face", "😀", 1),
        case(
            "late-veto",
            Transform::NONE,
            "needle~veto",
            &format!("needle{} veto", " filler".repeat(4_096)),
            0,
        ),
        case(
            "compound-dense",
            Transform::NONE,
            "alpha&beta",
            &dense_compound,
            1,
        ),
        case(
            "compound-dense-veto-absent",
            Transform::NONE,
            "alpha&beta~veto",
            &dense_compound,
            1,
        ),
        case(
            "compound-dense-veto-late",
            Transform::NONE,
            "alpha&beta~veto",
            &format!("{dense_compound}veto"),
            0,
        ),
        case(
            "boundary-repeats",
            Transform::NONE,
            r"\bcat\b{2,}",
            &" a cat concatenate ".repeat(512),
            1,
        ),
        case(
            "cjk-sparse",
            Transform::NONE,
            "命中",
            &format!("{}命中", "无关内容".repeat(2_048)),
            1,
        ),
        case(
            "romanize-early",
            Transform::ROMANIZE,
            "zhong",
            &format!("中{}", "無關輸入".repeat(4_096)),
            1,
        ),
        case(
            "romanize-late",
            Transform::ROMANIZE,
            "zhong",
            &format!("{}中", "無關輸入".repeat(4_096)),
            1,
        ),
        case(
            "romanize-middle",
            Transform::ROMANIZE,
            "zhong",
            &format!("{}中{}", "無關輸入".repeat(2_048), "無關輸入".repeat(2_048)),
            1,
        ),
        case(
            "emoji-cross-window",
            Transform::EMOJI,
            "fire q",
            &format!("{}🔥q{}", "😂".repeat(4_095), "😂".repeat(4_096)),
            1,
        ),
        case(
            "romanize-miss",
            Transform::ROMANIZE,
            "zhong",
            &"無關輸入".repeat(4_096),
            0,
        ),
        case(
            "delete-span",
            Transform::DELETE,
            "ab",
            &"a-b ".repeat(2_048),
            1,
        ),
        case(
            "delete-late-raw",
            Transform::DELETE,
            "abc",
            &format!("{}abc", "x".repeat(8_192)),
            1,
        ),
        case(
            "delete-miss",
            Transform::DELETE,
            "ab",
            &"unrelated text ".repeat(128),
            0,
        ),
        case(
            "mixed-expanded",
            Transform::ROMANIZE | Transform::EMOJI,
            "grinning_face",
            &"中😀 ".repeat(2_048),
            1,
        ),
        case(
            "mixed-expanded-late-hit",
            Transform::ROMANIZE | Transform::EMOJI,
            "grinning_face",
            &format!("{}😀", "😂".repeat(4_095)),
            1,
        ),
        case(
            "mixed-expanded-miss",
            Transform::ROMANIZE | Transform::EMOJI,
            "grinning_face",
            &"中文  ".repeat(2_048),
            0,
        ),
    ];
    for (name, text, expected) in [
        (
            "normalize-group-long-early",
            format!("NEEDLE{}", " filler".repeat(4_096)),
            1,
        ),
        (
            "normalize-group-long-late",
            format!("{}NEEDLE", " filler".repeat(4_096)),
            1,
        ),
        ("normalize-group-long-miss", " filler".repeat(4_096), 0),
    ] {
        cases.push(Case {
            name,
            rules: [(1, "needle"), (2, "ffi"), (3, "bridge")]
                .into_iter()
                .map(|(id, word)| (Transform::NORMALIZE, id, word.into()))
                .collect(),
            text,
            expected,
        });
    }
    // One rare condition must not force an exhaustive positional scan
    // when the first dictionary hit proves an unconditional rule.
    for (name, extra, tail, expected) in [
        ("mixed-rule-boundary", r"\babsent\b", "", 1),
        ("mixed-rule-conjunction", "absent&other", "", 1),
        ("mixed-rule-veto", "absent~other", "", 1),
        ("mixed-rule-late-fallback", "absent~other", " absent", 2),
    ] {
        let mut rules: Vec<_> = (0..1023)
            .map(|id| (Transform::NONE, id, format!("term{id:04}")))
            .collect();
        rules.push((Transform::NONE, 1023, extra.into()));
        cases.push(Case {
            name,
            rules,
            text: format!("term0021{}{tail}", " filler".repeat(2048)),
            expected,
        });
    }
    for (name, text, expected) in [
        ("shared-anchor-hit", "common tag127".to_owned(), 1),
        (
            "shared-anchor-late-veto",
            format!("common tag127{}blocked", " filler".repeat(4_096)),
            0,
        ),
        (
            "shared-anchor-dense",
            (0..128)
                .map(|id| format!("common tag{id:03} "))
                .collect::<String>()
                .repeat(64),
            128,
        ),
    ] {
        cases.push(Case {
            name,
            rules: (0..128)
                .map(|id| (Transform::NONE, id, format!("common&tag{id:03}~blocked")))
                .collect(),
            text,
            expected,
        });
    }
    cases.push(Case {
        name: "emoji-sparse-unicode",
        rules: vec![
            (Transform::EMOJI, 1, "grinning_face".into()),
            (Transform::EMOJI, 2, "other".into()),
        ],
        text: format!(
            "{}😀{}",
            "plain ASCII ".repeat(2_048),
            " plain ASCII".repeat(2_048)
        ),
        expected: 1,
    });
    cases.push(Case {
        name: "romanize-group-ascii-miss",
        rules: [(1, "Needle"), (2, "中国"), (3, "臺灣")]
            .into_iter()
            .map(|(id, word)| (Transform::ROMANIZE, id, word.into()))
            .collect(),
        text: "plain words ".repeat(512),
        expected: 0,
    });
    cases.push(Case {
        name: "multi-view-early-raw-dense-tail",
        rules: [
            (Transform::NONE, 1, "needle"),
            (Transform::NORMALIZE, 2, "normalizeprobe"),
            (Transform::ROMANIZE, 3, "romanprobe"),
            (Transform::EMOJI, 4, "emojiprobe"),
        ]
        .into_iter()
        .map(|(transform, id, word)| (transform, id, word.into()))
        .collect(),
        text: format!("xxxxxxxxneedle{}", "ﬀ中😀".repeat(4_096)),
        expected: 1,
    });
    cases.push(Case {
        name: "normalize-group-expanded-early-900",
        rules: [(1, "needle"), (2, "ffi"), (3, "bridge")]
            .into_iter()
            .map(|(id, word)| (Transform::NORMALIZE, id, word.into()))
            .collect(),
        text: format!("{}NEEDLE{}", "ﬀ".repeat(300), "ﬀ".repeat(8_192)),
        expected: 1,
    });
    for (name, count, text) in [
        ("fanout-sparse-1000", 1_000, " token ".to_owned()),
        ("fanout-dense-10000", 10_000, " token ".repeat(256)),
    ] {
        cases.push(Case {
            name,
            rules: (0..count)
                .map(|id| (Transform::NONE, id as u32, "token".into()))
                .collect(),
            text,
            expected: count,
        });
    }
    for (name, text, expected) in [
        ("fanout-specialized-hit-256", " token ".to_owned(), 256),
        ("fanout-specialized-empty-256", " unrelated ".to_owned(), 0),
    ] {
        cases.push(Case {
            name,
            rules: (0..256)
                .map(|id| {
                    (
                        Transform::NONE,
                        id,
                        if id % 2 == 0 { "token" } else { r"\btoken\b" }.into(),
                    )
                })
                .collect(),
            text,
            expected,
        });
    }
    for (name, count, needle, prefix) in [
        ("ascii-dict-1000", 1_000, "word-000900!", "filler "),
        ("ascii-dict-100000", 100_000, "word-090000!", "filler "),
        ("cjk-dict-10000", 10_000, "词-009000!", "无关 "),
    ] {
        let start = if name.starts_with("ascii") {
            "word"
        } else {
            "词"
        };
        cases.push(Case {
            name,
            rules: (0..count)
                .map(|id| (Transform::NONE, id, format!("{start}-{id:06}!")))
                .collect(),
            text: format!("{}{needle}", prefix.repeat(512)),
            expected: 1,
        });
    }
    for (name, size, start, filler) in [
        ("ascii-small-dict-miss", 8, "word", "ascii sample "),
        ("ascii-large-dict-miss", 10_000, "word", "ascii sample "),
        ("cjk-large-dict-miss", 10_000, "字", "中文无关内容 "),
    ] {
        cases.push(Case {
            name,
            rules: (0..size)
                .map(|id| (Transform::NONE, id, format!("{start}{id:06}!")))
                .collect(),
            text: filler.repeat(2_048),
            expected: 0,
        });
    }

    for (name, hits) in [
        ("state-dict-miss", 0),
        ("state-dict-sparse", 1),
        ("state-dict-dense", 8_192),
    ] {
        use std::fmt::Write;

        let mut text = "中文 Text ".repeat(1_024);
        for id in (32_768 - hits)..32_768 {
            write!(&mut text, " word-{id:06}!").unwrap();
        }
        cases.push(Case {
            name,
            rules: (0..32_768)
                .map(|id| {
                    (
                        if id % 2 == 0 {
                            Transform::NONE
                        } else {
                            Transform::NORMALIZE
                        },
                        id,
                        format!("word-{id:06}!"),
                    )
                })
                .collect(),
            text,
            expected: hits as usize,
        });
    }

    for (name, overlap, expected) in [
        ("views-overlap-low", false, 1),
        ("views-overlap-high", true, 3),
    ] {
        let mut rules = Vec::new();
        for (index, transform) in [Transform::NONE, Transform::NORMALIZE, Transform::EMOJI]
            .into_iter()
            .enumerate()
        {
            for id in 0..1_000 {
                let group = if overlap { 0 } else { index };
                rules.push((
                    transform,
                    index as u32 * 1_000 + id,
                    format!("group{group}-{id:06}!"),
                ));
            }
        }
        cases.push(Case {
            name,
            rules,
            text: format!("{} group0-000900!", "英文 ＦＵＬＬ 😀 plain ".repeat(512)),
            expected,
        });
    }
    cases.push(Case {
        name: "shared-prefix-mixed-long-late",
        rules: [
            Transform::VARIANT | Transform::NORMALIZE,
            Transform::VARIANT | Transform::ROMANIZE,
            Transform::VARIANT | Transform::EMOJI,
            Transform::VARIANT | Transform::DELETE | Transform::NORMALIZE,
            Transform::NORMALIZE | Transform::ROMANIZE,
        ]
        .into_iter()
        .enumerate()
        .map(|(id, transform)| (transform, id as u32, "alpha&omega~veto".into()))
        .collect(),
        text: format!("{} alpha omega", "國體龍臺 中abc ".repeat(512)),
        expected: 5,
    });
    cases.push(Case {
        name: "saturation-dict-dense",
        rules: (0..512)
            .map(|id| (Transform::NONE, id, format!("word-{id:06}!")))
            .collect(),
        text: (0..512)
            .map(|id| format!("word-{id:06}! "))
            .collect::<String>()
            .repeat(8),
        expected: 512,
    });
    for size in [64_u32, 65] {
        let rules = || {
            (0..size)
                .map(|id| (Transform::NONE, id, format!("word-{id:03}!")))
                .collect()
        };
        let dense = (0..size)
            .map(|id| format!("word-{id:03}! "))
            .collect::<String>()
            .repeat(8);
        let sparse = format!("word-{:03}! ", size - 1).repeat(512);
        cases.push(Case {
            name: if size == 64 {
                "raw-dense-64"
            } else {
                "raw-dense-65"
            },
            rules: rules(),
            text: dense,
            expected: size as usize,
        });
        cases.push(Case {
            name: if size == 64 {
                "raw-sparse-64"
            } else {
                "raw-sparse-65"
            },
            rules: rules(),
            text: sparse,
            expected: 1,
        });
    }
    cases.extend(cjk_small_dictionary_cases());
    cases.extend(cjk_dictionary_cases());
    cases.extend(cjk_disjoint_cases());
    cases
}

fn cjk_small_dictionary_cases() -> Vec<Case> {
    const WORDS: [&str; 32] = [
        "城市交通",
        "公共卫生",
        "信息技术",
        "海洋生态",
        "农业生产",
        "教育资源",
        "文化交流",
        "能源供应",
        "森林保护",
        "气象预报",
        "医疗保险",
        "劳动就业",
        "科学研究",
        "产品设计",
        "市场监管",
        "数字经济",
        "水利工程",
        "历史遗迹",
        "航空航天",
        "环境治理",
        "食品安全",
        "社区服务",
        "金融投资",
        "道路施工",
        "职业培训",
        "艺术展览",
        "体育赛事",
        "国际贸易",
        "通信网络",
        "养老服务",
        "应急管理",
        "乡村振兴",
    ];
    let rules = || {
        WORDS
            .iter()
            .enumerate()
            .map(|(id, word)| (Transform::NONE, id as u32, (*word).into()))
            .collect()
    };
    let ascii = "ordinary ASCII text without a match ".repeat(1_024);
    vec![
        Case {
            name: "cjk-diverse-32-ascii-miss",
            rules: rules(),
            text: ascii.clone(),
            expected: 0,
        },
        Case {
            name: "cjk-diverse-32-ascii-late",
            rules: rules(),
            text: format!("{ascii}{}", WORDS[31]),
            expected: 1,
        },
    ]
}

fn cjk_disjoint_cases() -> Vec<Case> {
    // Each group uses a different UTF-8 lead byte and disjoint continuation
    // byte ranges, so any four patterns from different groups share no bytes.
    let pools: Vec<Vec<char>> = [0x5000u32, 0x6400, 0x7800, 0x4e00]
        .into_iter()
        .enumerate()
        .map(|(group, base)| {
            let width = if group == 3 { 8 } else { 16 };
            let low = group as u32 * 16;
            (0..width)
                .flat_map(|hi| {
                    (0..16).map(move |lo| char::from_u32(base + hi * 64 + low + lo).unwrap())
                })
                .collect()
        })
        .collect();
    let patterns: Vec<String> = (0..4_096usize)
        .map(|id| {
            let pool = &pools[id / 1_024];
            let local = id % 1_024;
            let mut pattern = String::new();
            pattern.push(pool[64 + local / 16]);
            pattern.push(pool[local % 16]);
            for j in 0..(1 + local % 4) {
                pattern.push(pool[16 + (local * 7 + j * 11) % 48]);
            }
            pattern
        })
        .collect();
    let near = patterns
        .iter()
        .map(|p| {
            let mut miss = p.clone();
            miss.pop();
            miss.push_str("# ");
            miss
        })
        .collect::<String>();
    let dense = patterns.iter().map(|p| format!("{p} ")).collect::<String>();
    let rules = || {
        patterns
            .iter()
            .enumerate()
            .map(|(id, p)| (Transform::NONE, id as u32, p.clone()))
            .collect()
    };
    vec![
        Case {
            name: "cjk-disjoint-near",
            rules: rules(),
            text: near,
            expected: 0,
        },
        Case {
            name: "cjk-disjoint-dense",
            rules: rules(),
            text: dense,
            expected: 4_096,
        },
    ]
}

fn cjk_dictionary_cases() -> Vec<Case> {
    const WORDS: [&str; 8] = [
        "服务",
        "交通服务",
        "城市交通服务",
        "健康管理",
        "信息技术服务",
        "公共文化",
        "医疗",
        "生活服务",
    ];
    let patterns: Vec<String> = (0..4_096)
        .map(|id| {
            let first = char::from_u32(0x4e00 + id * (0x9fff - 0x4e00) / 4_095).unwrap();
            format!("{first}域{}站", WORDS[(id as usize * 5) % WORDS.len()])
        })
        .collect();
    let near = patterns
        .iter()
        .map(|pattern| format!("{}龘 ", pattern.strip_suffix('站').unwrap()))
        .collect::<String>();
    let late = format!(
        "{}{}",
        "今天城市公共交通服务 ".repeat(2_048),
        patterns[4_095]
    );
    let dense = patterns.iter().map(|p| format!("{p} ")).collect::<String>();
    let rules = || {
        patterns
            .iter()
            .enumerate()
            .map(|(id, p)| (Transform::NONE, id as u32, p.clone()))
            .collect()
    };
    vec![
        Case {
            name: "cjk-diverse-near",
            rules: rules(),
            text: near,
            expected: 0,
        },
        Case {
            name: "cjk-diverse-late",
            rules: rules(),
            text: late,
            expected: 1,
        },
        Case {
            name: "cjk-diverse-dense",
            rules: rules(),
            text: dense,
            expected: 4_096,
        },
        Case {
            name: "cjk-shared-prefix-control",
            rules: (0..4_096)
                .map(|id| (Transform::NONE, id, format!("共享前缀{id:04}站")))
                .collect(),
            text: format!("{}共享前缀4095站", "今天城市公共交通服务 ".repeat(2_048)),
            expected: 1,
        },
    ]
}

fn case(
    name: &'static str,
    transform: Transform,
    pattern: &str,
    text: &str,
    expected: usize,
) -> Case {
    Case {
        name,
        rules: vec![(transform, 0, pattern.into())],
        text: text.into(),
        expected,
    }
}

pub fn verify(name: &str, expected: usize, matcher: &Matcher, text: &str) {
    assert_eq!(matcher.is_match(text), expected != 0, "{name}");
    assert_eq!(matcher.match_ids(text).len(), expected, "{name}");
}
