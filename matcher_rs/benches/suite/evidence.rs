//! Cross the same vocabulary and documents with different rule structures.
//! Also query fixed normalized dictionaries across all sources.
//! Only the documents change in the holdout partition.
use super::{Dictionary, RuleKind, Runner, corpus};
use matcher_rs::Transform;

const BANK: &str = "card payment account money transfer fee cash bank top change transaction atm refund delivery order exchange rate lost deposit online cancel PIN withdraw verification charge balance";
const COMMANDS: &str = "播放 音乐 明天 天气 查询 附近 导航 闹钟 设置 提醒 电话 时间 消息 搜索 今天 日历 取消 删除 会议 预订 现在 帮我 打开 关闭 一下 路线";
const TECHNICAL: &str = "创建 使用 配置 更新 服务 集群 用户 网络 应用 存储 节点 文件 资源 管理 访问 数据 系统 运行 指定 容器 空间 支持 默认 设置 请求 对象";
const PROSE: &str = "the and he you in of on not with she who have as his this but my her that at from one has be for it";

fn rules(words: &str, shape: &str) -> Vec<(Transform, u32, String)> {
    let small = matches!(shape, "small-pair" | "reverse-pair");
    let reverse = matches!(shape, "reverse-mostly" | "reverse-pair");
    let disjoint = shape == "disjoint-mostly";
    let shape = if reverse || disjoint || small {
        "mostly"
    } else {
        shape
    };
    let compact = shape == "compact-direct";
    let raw = shape.starts_with("raw-only-");
    let shape = shape.strip_prefix("raw-only-").unwrap_or(shape);
    let normalized = shape.starts_with("normalized-");
    let shape = shape.strip_prefix("normalized-").unwrap_or(shape);
    let words: Vec<_> = words.split_whitespace().collect();
    if matches!(shape, "disjoint-or" | "shuffled-or" | "descending-or") {
        let (pairs, tail) = words.as_chunks::<2>();
        assert!(tail.is_empty());
        return pairs
            .iter()
            .enumerate()
            .map(|(i, pair)| {
                // Hold every pair fixed while moving common rules out of the low word.
                let id = match shape {
                    "shuffled-or" => (i as u32).wrapping_mul(0x9e37_79b9),
                    "descending-or" => (pairs.len() - 1 - i) as u32,
                    _ => i as u32,
                };
                (Transform::NORMALIZE, id, pair.join("|"))
            })
            .collect();
    }
    // Overlapping pairs keep two subscribers per spelling as the
    // vocabulary grows. Neither the pairings nor fanout depend on hits.
    if matches!(shape, "shared-or" | "reversed-or" | "scattered-or") {
        return words
            .iter()
            .enumerate()
            .map(|(i, word)| {
                let next = words[(i + 1) % words.len()];
                // Reversal preserves adjacency. Multiplication by an odd
                // number permutes u32 IDs while dispersing neighbors.
                let id = match shape {
                    "reversed-or" => (words.len() - 1 - i) as u32,
                    "scattered-or" => (i as u32).wrapping_mul(0x9e37_79b9),
                    _ => i as u32,
                };
                (Transform::NORMALIZE, id, format!("{word}|{next}"))
            })
            .collect();
    }
    // Grow spelling count independently of the 64-rule proof width.
    // Each block repeats the same ring as shared-or-64 with fresh words.
    if shape == "ring64" {
        let (blocks, tail) = words.as_chunks::<64>();
        assert!(tail.is_empty());
        return (0..64)
            .map(|i| {
                let expr = blocks
                    .iter()
                    .flat_map(|block| [block[i], block[(i + 1) % 64]])
                    .collect::<Vec<_>>()
                    .join("|");
                (Transform::NORMALIZE, i as u32, expr)
            })
            .collect();
    }
    // Keep the vocabulary fixed while varying how soon all rule IDs
    // can be settled. Distribute alternatives without inspecting the input.
    if let Some(count) = shape.strip_prefix("or-") {
        let count = count.parse::<usize>().unwrap();
        let transform = if raw {
            Transform::NONE
        } else {
            Transform::NORMALIZE
        };
        return (0..count)
            .map(|i| {
                let rule = words
                    .iter()
                    .copied()
                    .skip(i)
                    .step_by(count)
                    .collect::<Vec<_>>()
                    .join("|");
                (transform, i as u32, rule)
            })
            .collect();
    }
    // Change subscriber fanout without adding spellings. Each full turn
    // keeps the same primary terms and varies the two partners.
    let (shape, size) = match shape {
        "range-33" => ("tail-range", 33),
        "range-129" => ("tail-range", 129),
        "links-64" => ("links", 64),
        "links-65" => ("links", 65),
        "links-128" => ("links", 128),
        "links-256" => ("links", 256),
        _ => (shape, if small { 2 } else { words.len() }),
    };
    (0..size)
        .map(|i| {
            let a = words[i % words.len()];
            let turn = i / words.len();
            // Fixed rotations supply distinct partners without consulting the text.
            // Even rotations keep each expression's terms in its own scope.
            let b = words[(i + if disjoint { 6 } else { 7 } + turn) % words.len()];
            let c = words[(i + if disjoint { 12 } else { 13 } + turn) % words.len()];
            let transform = if compact && i % 2 == 0 {
                Transform::NORMALIZE | Transform::DELETE
            } else if raw || (!normalized && i % 2 == usize::from(reverse)) {
                Transform::NONE
            } else {
                Transform::NORMALIZE
            };
            let veto = words[3 + i % (words.len() - 3)];
            let rule = match (shape, i % 4) {
                // Keep most terms private and one shared across both scopes.
                ("tail-range", _) => format!("{}{{2,4}}&{}~skip{i:03}", words[i + 1], words[0]),
                ("alternatives", 0) => format!("{}|{}~{veto}", words[0], words[1]),
                ("alternatives", 2) => format!("{}|{}~{veto}", words[0], words[2]),
                ("alternatives", _) => format!("{}~{veto}", words[0]),
                ("bounded", _) => format!("{a}{{1,2}}~{c}"),
                ("one-count", _) if i == 1 => format!("{a}{{2,}}&{b}~{c}"),
                ("raw-triple", _) if i == 0 => format!("{a}{{3,}}&{b}~{c}"),
                ("last-triple", _) if i + 1 == size => format!("{a}{{3,}}&{b}~{c}"),
                ("one-upper", _) if i == 1 => format!("{a}{{1,2}}&{b}~{c}"),
                ("some-range", _) if i % 5 == 0 => format!("{a}{{2,4}}&{b}~{c}"),
                ("requires", _) => format!("{a}&{b}"),
                ("all-range", _) => format!("{a}{{2,4}}&{b}~{c}"),
                ("one-triple", _) if i == 1 => format!("{a}{{3,}}&{b}~{c}"),
                ("one-counted-edge", _) if i == 1 => format!(r"\b{a}\b{{2,}}&{b}~{c}"),
                ("one-counted-edge", _) => format!("{a}&{b}~{c}"),
                ("counted-edges", _) => format!(r"\b{a}\b{{2,4}}~{c}"),
                ("mixed-edges", 0) => format!(r"\b{a}\b{{2,}}~{c}"),
                ("mixed-edges", 1) => format!(r"{a}&\b{b}\b{{0,1}}"),
                ("mixed-edges", 2) => format!("{a}&{b}"),
                ("boundary", _) => format!(r"\b{a}\b&{b}~{c}"),
                ("mixed-boundary", 0) => format!(r"\b{a}\b&{b}~{c}"),
                ("mixed-boundary", 1) => format!(r"{a}~\b{b}\b"),
                ("mixed-boundary", 2) => format!("{a}&{b}"),
                ("one-guard", _) if i == 1 => format!(r"\b{a}\b&{b}~{c}"),
                (
                    "one-count" | "one-triple" | "one-guard" | "links" | "raw-triple"
                    | "last-triple" | "one-upper" | "some-range",
                    _,
                )
                | ("mostly", 0)
                | ("mixed", 1) => format!("{a}&{b}~{c}"),
                ("mixed-range", 0) => format!("{a}{{2,4}}&{b}~{c}"),
                ("mixed-range", 1) => format!("{a}~{b}"),
                ("mixed-range", 2) => format!("{a}{{3,}}"),
                ("mixed", 2) => format!("{a}~{b}"),
                ("mixed", 3) => format!("{a}{{2,}}"),
                _ => a.to_string(),
            };
            (transform, i as u32, rule)
        })
        .collect()
}

const MIXES: [&str; 6] = [
    "woven",
    "alternating",
    "mostly-ascii",
    "expanded",
    "en-first",
    "zh-first",
];

// Use the same partition and vocabulary for every layout. The two
// clustered batches contain exactly the same rows as the alternating one.
fn mix(shape: &str, en: &str, zh: &str, chunk: usize) -> Vec<String> {
    assert_eq!(en.lines().count(), zh.lines().count());
    let pairs = en.lines().zip(zh.lines());
    let rows: Vec<_> = match shape {
        "en-first" => en.lines().chain(zh.lines()).map(str::to_owned).collect(),
        "zh-first" => zh.lines().chain(en.lines()).map(str::to_owned).collect(),
        "alternating" => pairs
            .flat_map(|(a, b)| [a.to_owned(), b.to_owned()])
            .collect(),
        _ => pairs
            .enumerate()
            .map(|(i, (a, b))| match shape {
                "mostly-ascii" => if i % 8 == 7 { b } else { a }.to_owned(),
                "expanded" if i % 2 == 0 => format!("{b} ﬃ {a}"),
                "expanded" => format!("{a} ㍿ ＣＡＲＤ {b}"),
                "woven" if i % 2 == 0 => format!("{b} {a}"),
                "woven" => format!("{a} {b}"),
                _ => unreachable!(),
            })
            .collect(),
    };
    if chunk == 1 {
        rows
    } else {
        rows.chunks(chunk).map(|c| c.join(" ")).collect()
    }
}

pub(super) fn run(runner: &Runner<'_>, suite: &str) {
    let data = corpus::Options::suite(suite == "evidence-holdout", false, Vec::new());
    // Keep every adjacent pair, including dictionaries with no hits.
    let commands = COMMANDS.split_whitespace().collect::<Vec<_>>();
    assert_eq!(commands.len(), 26);
    for (name, file, words, chunk) in [
        ("bank-short", "bank", BANK, 1),
        ("zh-short", "zh-short", COMMANDS, 1),
        ("bank-medium", "bank", BANK, 5),
        ("zh-medium", "zh-short", COMMANDS, 10),
        ("en-medium", "en-long", PROSE, 64),
        ("en-long", "en-long", PROSE, 1),
        // Same articles, different likelihood of proving a rule on the source.
        ("zh-long", "zh-long", TECHNICAL, 1),
        ("zh-sparse", "zh-long", COMMANDS, 1),
    ] {
        let mut cases = [
            "direct",
            "links",
            "mixed",
            "one-count",
            "one-triple",
            "raw-triple",
            "last-triple",
            "one-upper",
            "some-range",
            "all-range",
            "one-guard",
            "range-33",
            "range-129",
            "alternatives",
            "bounded",
            "links-64",
            "links-65",
            "links-128",
            "links-256",
            "wide-63",
            "wide-64",
            "wide-65",
            "wide-127",
            "wide-128",
            "wide-129",
            "wide-256",
            "mostly",
            "reverse-mostly",
            "small-pair",
            "reverse-pair",
            "disjoint-mostly",
            "commands",
            "bilingual",
            "compact-direct",
            "paired-bank",
            "paired-prose",
            "normalized-requires",
            "raw-only-requires",
            "normalized-direct",
            "normalized-or-2",
            "normalized-or-4",
            // Only the first rule has two spellings. This dictionary
            // rarely retires early even with many matching words.
            "normalized-or-25",
            "raw-only-or-4",
            "raw-only-or-25",
            "normalized-shared-or-16",
            "normalized-shared-or-64",
            "normalized-shared-or-65",
            "normalized-disjoint-or-256",
            "normalized-disjoint-or-1024",
            "normalized-shuffled-or-256",
            "normalized-shuffled-or-1024",
            "normalized-descending-or-256",
            "normalized-descending-or-1024",
            "normalized-scattered-or-256",
            "normalized-scattered-or-1024",
            "normalized-ring64-256",
            "normalized-ring64-1024",
            "normalized-shared-or-256",
            "normalized-reversed-or-256",
            "normalized-shared-or-1024",
            "normalized-reversed-or-1024",
            "normalized-links-8",
            "normalized-links-16",
            "normalized-links-32",
            "normalized-links-64",
            "normalized-links-96",
            "normalized-links-128",
            "normalized-links-256",
            "raw-only-all-range-8",
            "raw-only-all-range-16",
            "raw-only-all-range-32",
            "raw-only-all-range-64",
            "raw-only-all-range-96",
            "raw-only-all-range-128",
            "raw-only-all-range-256",
            "normalized-direct-4",
            "normalized-direct-8",
            "normalized-direct-16",
            "normalized-direct-64",
            "normalized-direct-256",
            "normalized-links",
            "normalized-one-triple",
            "normalized-all-range",
            "normalized-bounded",
            "normalized-one-guard",
            "normalized-mixed",
            "normalized-mixed-range",
            "raw-only-mixed-range",
            "raw-only-mixed",
            "normalized-one-counted-edge",
            "normalized-counted-edges",
            "normalized-mixed-edges",
            "raw-only-one-counted-edge",
            "raw-only-counted-edges",
            "raw-only-mixed-edges",
            "normalized-boundary",
            "raw-only-boundary",
            "normalized-mixed-boundary",
            "raw-only-mixed-boundary",
            "raw-only-one-triple",
            "raw-only-all-range",
            "raw-only-bounded",
            "raw-only-one-guard",
            "normalized-mostly",
        ]
        .into_iter()
        .map(|shape| (shape, format!("{name}-{shape}"), None))
        .chain(
            commands
                .as_chunks::<2>()
                .0
                .iter()
                .enumerate()
                .map(|(i, pair)| {
                    (
                        "normalized-direct",
                        format!("{name}-normalized-direct-pair-{i:02}"),
                        Some(pair),
                    )
                }),
        )
        .chain(
            MIXES
                .into_iter()
                .filter(|shape| file == "bank" && (chunk == 1 || *shape == "woven"))
                .map(|shape| (shape, format!("{name}-{shape}"), None)),
        )
        .filter(|(_, case, _)| runner.selected(suite, case))
        .peekable();
        // A focused run may supply only the selected document source.
        if cases.peek().is_none() {
            continue;
        }
        let input = data.read(&format!("{}/{file}.txt", data.partition));
        let grouped;
        let docs: Vec<&str> = if chunk == 1 {
            input.lines().collect()
        } else {
            let parts: Vec<_> = if file == "en-long" {
                input.split_whitespace().collect()
            } else {
                input.lines().collect()
            };
            grouped = parts.chunks(chunk).map(|c| c.join(" ")).collect::<Vec<_>>();
            grouped.iter().map(String::as_str).collect()
        };
        for (shape, case, pair) in cases {
            let synthetic;
            let refs;
            let (shape, docs) = if MIXES.contains(&shape) {
                let zh = data.read(&format!("{}/zh-short.txt", data.partition));
                synthetic = mix(shape, &input, &zh, chunk);
                refs = synthetic.iter().map(String::as_str).collect::<Vec<_>>();
                ("bilingual", refs.as_slice())
            } else {
                (shape, docs.as_slice())
            };
            let rules = if let Some(pair) = pair {
                pair.iter()
                    .enumerate()
                    .map(|(i, &word)| (Transform::NORMALIZE, i as u32, word.to_owned()))
                    .collect()
            } else if let Some(size) = shape
                .strip_prefix("wide-")
                .or_else(|| shape.strip_prefix("range-"))
                .or_else(|| shape.strip_prefix("normalized-direct-"))
                .or_else(|| shape.strip_prefix("normalized-shared-or-"))
                .or_else(|| shape.strip_prefix("normalized-reversed-or-"))
                .or_else(|| shape.strip_prefix("normalized-disjoint-or-"))
                .or_else(|| shape.strip_prefix("normalized-shuffled-or-"))
                .or_else(|| shape.strip_prefix("normalized-descending-or-"))
                .or_else(|| shape.strip_prefix("normalized-scattered-or-"))
                .or_else(|| shape.strip_prefix("normalized-ring64-"))
                .or_else(|| shape.strip_prefix("normalized-links-"))
                .or_else(|| shape.strip_prefix("raw-only-all-range-"))
            {
                // Range dictionaries reserve the first word as a shared condition.
                // Keep the frequent core and grow a distinct dictionary tail.
                let size =
                    size.parse::<usize>().unwrap() + usize::from(shape.starts_with("range-"));
                let lang = if file.starts_with("zh-") { "zh" } else { "en" };
                let tail = data.read(&format!("{lang}-1024.txt"));
                let mut seen = std::collections::BTreeSet::new();
                let vocabulary: Vec<_> = words
                    .split_whitespace()
                    .chain(tail.split_whitespace())
                    .filter(|word| seen.insert(*word))
                    .take(size)
                    .collect();
                assert_eq!(vocabulary.len(), size);
                rules(
                    &vocabulary.join(" "),
                    if shape.starts_with("normalized-") || shape.starts_with("raw-only-") {
                        shape.rsplit_once('-').unwrap().0
                    } else if shape.starts_with("wide-") {
                        "links"
                    } else {
                        shape
                    },
                )
            } else if matches!(shape, "paired-bank" | "paired-prose") {
                // Hold the two ASCII dictionaries fixed across sources. Include
                // common prose terms in one panel to vary early retirement.
                BANK.split_whitespace()
                    .chain(PROSE.split_whitespace().filter(|_| shape == "paired-prose"))
                    .enumerate()
                    .map(|(i, word)| {
                        let transform = if i % 2 == 0 {
                            Transform::DELETE
                        } else {
                            Transform::NORMALIZE
                        };
                        (transform, i as u32, word.to_owned())
                    })
                    .collect()
            } else if matches!(shape, "commands" | "bilingual") {
                COMMANDS
                    .split_whitespace()
                    .chain(BANK.split_whitespace().filter(|_| shape == "bilingual"))
                    .enumerate()
                    .map(|(i, word)| (Transform::NORMALIZE, i as u32, word.to_owned()))
                    .collect()
            } else {
                rules(words, shape)
            };
            let (matcher, ns, digest) = runner.build_timed(Dictionary {
                kind: RuleKind::Expression,
                rules: &rules,
            });
            let proof = Runner::validate(&matcher, docs, digest);
            runner.build_row(suite, &case, ns, proof);
            runner.serial(suite, &case, &matcher, docs, proof);
            runner.batch(suite, &case, &matcher, docs, proof);
        }
    }
}
