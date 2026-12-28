//! Keep query plans that ordinary literal and high-fanout matrices miss observable.
use super::{Dictionary, RuleKind, Runner, Tier};
use matcher_rs::Transform as T;

pub(super) fn run(runner: &Runner) {
    if runner.coverage() == Tier::Quick {
        return;
    }
    let case = |name: &str, rules: Vec<(T, String)>, docs: &[&str]| {
        if !runner.selected("decisions", name) {
            return;
        }
        let rules: Vec<_> = rules
            .into_iter()
            .enumerate()
            .map(|(i, (t, word))| (t, i as u32, word))
            .collect();
        let (matcher, ns, digest) = runner.build_timed(Dictionary {
            kind: RuleKind::Expression,
            rules: &rules,
        });
        let proof = Runner::validate(&matcher, docs, digest);
        runner.build_row("decisions", name, ns, proof);
        runner.serial("decisions", name, &matcher, docs, proof);
        runner.batch("decisions", name, &matcher, docs, proof);
    };
    let raw = T::NONE;
    let norm = T::NORMALIZE;
    let del = T::DELETE;
    let pad = "ordinary account activity remains unchanged. ".repeat(200);
    let late = format!("{pad}card payment card");
    let short = [
        "card payment",
        "no update",
        "card card",
        "payment declined",
        "CARD",
        "card payment declined",
        "card",
        "transfer",
    ];
    let mut main = vec![
        (raw, "card".into()),
        (raw, "payment".into()),
        (raw, "declined".into()),
    ];
    main.extend((0..508).map(|i| (raw, format!("token{i:04}"))));
    // Lower-ID normalization can beat a raw match. The compound rule is derived.
    let mut mixed = main.clone();
    mixed.insert(0, (norm, "card".into()));
    mixed.push((raw, "card&payment~declined".into()));
    case("derived-normalize", mixed, &short);
    // Same proof on either side of the extra scanner budget.
    for (name, n) in [("covered", 511), ("covered-small", 255)] {
        let mut rules = main[..n].to_vec();
        rules.push((raw, "card{2,}".into()));
        case(name, rules, &short);
    }
    main.push((del, "transfer".into()));
    case(
        "independent-delete",
        main,
        &[&pad, &late, &format!("{pad}trans-fer")],
    );

    let mut majority: Vec<_> = (0..1024).map(|i| (raw, format!("key{i:04}"))).collect();
    majority.push((raw, "card&payment~declined".into()));
    case(
        "late-condition",
        majority,
        &[&late, &pad, &format!("{pad}key0001")],
    );

    // The raw group exceeds a 64-bit mask. Smaller groups can still use masks.
    let local = [raw, norm, del, del | norm]
        .into_iter()
        .enumerate()
        .flat_map(|(group, t)| {
            let size = if group == 0 { 80 } else { 16 };
            (0..size).map(move |i| (t, format!("the&key{group}{i:02}~blocked")))
        })
        .collect();
    case(
        "local-evidence",
        local,
        &[
            "thekey207",
            "t-hekey207",
            &format!("{pad}t-hekey207"),
            &format!("{pad}thekey107 blocked"),
        ],
    );

    let views = [
        (raw, "ab"),
        (T::VARIANT, "國&ab"),
        (norm | T::DIACRITIC, "國|ab~bad"),
        (norm | del, "a-b&ab~stop"),
        (del | T::VARIANT, r"\bab\b{2,}"),
        (T::DIGIT, "壹"),
        (norm | T::EMOJI, "ABC"),
    ];
    case(
        "reduced-views",
        views.map(|(t, s)| (t, s.into())).into(),
        &[
            "ab",
            "a-b AB",
            "猫 ab AB",
            "國 ab",
            "壹 abc",
            "ab ab",
            "stop",
            "a-b bad",
        ],
    );
    let shared = [norm | T::VARIANT, norm | T::ROMANIZE_COMPACT]
        .into_iter()
        .flat_map(|t| ["alpha", "臺灣", "beta"].map(|s| (t, s.into())))
        .collect();
    case(
        "shared-views",
        shared,
        &["臺灣", "台湾", "ALPHA", "另外一段文字", &pad],
    );

    // Non-ASCII selects paired exhaustive streaming. ASCII can scan separate lanes.
    let pair = [del, norm]
        .into_iter()
        .flat_map(|t| (0..12).map(move |i| (t, format!("marker{i:02}"))))
        .collect();
    case(
        "stream-pair",
        pair,
        &[
            &pad,
            &format!("{pad}mark-er01"),
            &format!("{pad}中文 MARKER02"),
        ],
    );
    case(
        "shift-pair",
        vec![(del, "ab|a-b".into()), (norm, "ff|ss".into())],
        &["ﬀ a-b", "猫ß", "ab", "其它"],
    );
}
