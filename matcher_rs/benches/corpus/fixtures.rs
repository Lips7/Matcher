use std::{env, fs, path::PathBuf};

use matcher_rs::ProcessType;

pub struct Options {
    root: PathBuf,
    pub partition: &'static str,
    pub verify_only: bool,
    pub allow_custom_data: bool,
    large: bool,
    filters: Vec<String>,
}

impl Options {
    pub fn parse() -> Self {
        let mut holdout = false;
        let mut verify_only = false;
        let mut allow_custom_data = false;
        let mut large = false;
        let mut filters = Vec::new();
        for arg in env::args().skip(1) {
            match arg.as_str() {
                "--bench" => (),
                "--holdout" => holdout = true,
                "--verify-only" => verify_only = true,
                "--allow-custom-data" => allow_custom_data = true,
                "--large" => large = true,
                "--help" => {
                    println!(
                        "corpus [--holdout] [--large] [--verify-only] [--allow-custom-data] [case substring ...]"
                    );
                    std::process::exit(0);
                }
                _ if arg.starts_with('-') => panic!("unknown option: {arg}"),
                _ => filters.push(arg),
            }
        }
        Self::new(holdout, verify_only, allow_custom_data, large, filters)
    }

    /// Use the standard corpus location and include the large comparison cases.
    #[allow(dead_code)]
    pub fn comparison(holdout: bool) -> Self {
        Self::new(holdout, false, false, true, Vec::new())
    }

    #[allow(dead_code)]
    pub fn suite(holdout: bool, large: bool, filters: Vec<String>) -> Self {
        Self::new(holdout, false, false, large, filters)
    }

    fn new(
        holdout: bool,
        verify_only: bool,
        allow_custom_data: bool,
        large: bool,
        filters: Vec<String>,
    ) -> Self {
        let root = env::var_os("MATCHER_BENCH_DATA").map_or_else(
            || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/bench-data"),
            PathBuf::from,
        );
        Self {
            root,
            partition: if holdout { "holdout" } else { "dev" },
            verify_only,
            allow_custom_data,
            large,
            filters,
        }
    }

    fn selected(&self, name: &str) -> bool {
        self.filters.is_empty() || self.filters.iter().any(|filter| name.contains(filter))
    }

    fn read(&self, path: &str) -> String {
        let path = self.root.join(path);
        fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }
}

pub struct Case {
    pub name: &'static str,
    pub documents: String,
    pub rules: Vec<(ProcessType, u32, String)>,
}

fn literal_rules<'a>(terms: impl Iterator<Item = &'a str>) -> Vec<(ProcessType, u32, String)> {
    terms
        .enumerate()
        .map(|(id, term)| {
            assert!(
                !term.is_empty()
                    && !term.contains(['&', '~', '|'])
                    && !term.starts_with(r"\b")
                    && !term.ends_with(r"\b"),
                "invalid literal: {term:?}"
            );
            (ProcessType::None, id as u32, term.to_owned())
        })
        .collect()
}

pub fn cases(options: &Options) -> Vec<Case> {
    let mut cases = Vec::new();
    for (name, docs, size) in [
        ("zh-short-literal-128", "zh-short", 128),
        ("zh-long-literal-1024", "zh-long", 1024),
        ("zh-short-literal-4096", "zh-short", 4096),
        ("zh-short-literal-32768", "zh-short", 32768),
        ("zh-long-literal-4096", "zh-long", 4096),
        ("zh-long-literal-32768", "zh-long", 32768),
        ("en-long-literal-128", "en-long", 128),
        ("en-long-literal-1024", "en-long", 1024),
        ("en-long-literal-4096", "en-long", 4096),
        ("en-long-literal-16384", "en-long", 16384),
        ("en-long-literal-32768", "en-long", 32768),
        ("zh-short-literal-131072", "zh-short", 131072),
        ("zh-long-literal-131072", "zh-long", 131072),
    ] {
        if size == 131072 && !options.large {
            continue;
        }
        if !options.selected(name) {
            continue;
        }
        let language = if docs.starts_with("en-") { "en" } else { "zh" };
        let terms = options.read(&format!("{language}-{size}.txt"));
        let rules = literal_rules(terms.lines());
        assert_eq!(rules.len(), size, "wrong dictionary size");
        cases.push(Case {
            name,
            documents: options.read(&format!("{}/{}.txt", options.partition, docs)),
            rules,
        });
    }

    for (name, english, chinese, pairs, terms_per_language) in [
        ("mixed-short-literal-2048", "bank", "zh-short", 1, 1024),
        ("mixed-medium-literal-2048", "bank", "zh-short", 4, 1024),
        ("mixed-long-literal-2048", "en-long", "zh-long", 1, 1024),
        ("mixed-long-literal-8192", "en-long", "zh-long", 1, 4096),
    ] {
        if !options.selected(name) {
            continue;
        }
        let en = options.read(&format!("en-{terms_per_language}.txt"));
        let zh = options.read(&format!("zh-{terms_per_language}.txt"));
        assert_eq!(en.lines().count(), terms_per_language);
        assert_eq!(zh.lines().count(), terms_per_language);
        let rules = literal_rules(en.lines().chain(zh.lines()));
        let en_docs = options.read(&format!("{}/{english}.txt", options.partition));
        let zh_docs = options.read(&format!("{}/{chinese}.txt", options.partition));
        let en_docs: Vec<_> = en_docs.lines().collect();
        let zh_docs: Vec<_> = zh_docs.lines().collect();
        assert!(!en_docs.is_empty());
        assert_eq!(en_docs.len(), zh_docs.len());
        let passages = en_docs
            .iter()
            .zip(&zh_docs)
            .enumerate()
            .map(|(i, (en, zh))| {
                if i % 2 == 0 {
                    format!("{en} {zh}")
                } else {
                    format!("{zh} {en}")
                }
            })
            .collect::<Vec<_>>();
        let documents = passages
            .chunks(pairs)
            .map(|group| group.join(" "))
            .collect::<Vec<_>>()
            .join("\n");
        cases.push(Case {
            name,
            documents,
            rules,
        });
    }

    if options.selected("en-long-normalize-1024") {
        let terms = options.read("en-1024.txt");
        assert_eq!(terms.lines().count(), 1024);
        let rules = terms
            .lines()
            .enumerate()
            .map(|(id, word)| (ProcessType::Normalize, id as u32, word.to_owned()))
            .collect();
        cases.push(Case {
            name: "en-long-normalize-1024",
            documents: options.read(&format!("{}/en-long.txt", options.partition)),
            rules,
        });
    }

    for (name, docs, words) in [
        ("bank-normalize", "bank", BANK_WORDS),
        ("bank-compound", "bank", BANK_COMPOUND),
        ("en-long-normalize", "en-long", EN_WORDS),
        ("zh-short-normalize", "zh-short", ZH_WORDS),
    ] {
        if !options.selected(name) {
            continue;
        }
        let rules = words
            .iter()
            .enumerate()
            .map(|(id, word)| (ProcessType::Normalize, id as u32, (*word).to_owned()))
            .collect();
        cases.push(Case {
            name,
            documents: options.read(&format!("{}/{}.txt", options.partition, docs)),
            rules,
        });
    }
    if options.selected("zh-short-mixed") {
        let normalize = ProcessType::VariantNorm | ProcessType::Normalize;
        let compact = normalize | ProcessType::Delete;
        let romanize = ProcessType::RomanizeChar;
        let rules = [
            (normalize, "播放"),
            (normalize, "播放音乐|放音乐"),
            (normalize, r"\bcalendar\b|日历"),
            (normalize, r"\bweather\b|天气"),
            (compact, "设置&闹钟~取消"),
            (compact, "播放&音乐~停止"),
            (compact, "查询&天气~取消"),
            (compact, "打电话|拨打电话"),
            (compact, "设置&提醒~取消"),
            (compact, "搜索|查询&附近~取消"),
            (romanize, "天气|tianqi"),
            (romanize, "音乐|yinyue"),
            (romanize, "闹钟|naozhong"),
            (romanize, "电话|dianhua"),
            (romanize, "日历|rili"),
        ]
        .into_iter()
        .enumerate()
        .map(|(id, (process, word))| (process, id as u32, word.to_owned()))
        .collect();
        cases.push(Case {
            name: "zh-short-mixed",
            documents: options.read(&format!("{}/zh-short.txt", options.partition)),
            rules,
        });
    }
    cases
}

const BANK_WORDS: &[&str] = &[
    "card payment",
    "cash withdrawal",
    "cash deposit",
    "bank transfer",
    "exchange rate",
    "credit card",
    "debit card",
    "virtual card",
    "disposable card",
    "physical card",
    "lost card",
    "stolen card",
    "replacement card",
    "card delivery",
    "card payment fee",
    "transfer fee",
    "ATM fee",
    "charged twice",
    "pending payment",
    "declined payment",
    "refund",
    "reverted payment",
    "cash withdrawal fee",
    "identity verification",
    "account verification",
    "source of funds",
    "direct debit",
    "top up",
    "balance",
    "PIN",
    "foreign currency",
    "payment not recognised",
];

const BANK_COMPOUND: &[&str] = &[
    "card&payment~declined",
    "card&payment~pending",
    "card&payment&declined",
    "cash&withdrawal~fee",
    "cash&withdrawal&fee",
    "cash&deposit~pending",
    "transfer&fee~refund",
    "transfer&pending~cancel",
    "transfer&cancel~fee",
    "card&lost~found",
    "card&stolen~found",
    "card&delivery~fee",
    "exchange&rate~fee",
    "exchange&rate&fee",
    "payment&charged~twice",
    "payment&charged&twice",
    "payment&refund~pending",
    "account&verification~failed",
    "identity&verification~failed",
    "top up&declined~pending",
    "direct debit&cancel~fee",
    "card&PIN~change",
    "cash&ATM~fee",
    "payment&recognised~not",
];

const EN_WORDS: &[&str] = &[
    "the",
    "people",
    "time",
    "world",
    "work",
    "government",
    "history",
    "science",
    "music",
    "family",
    "children",
    "school",
    "city",
    "country",
    "water",
    "food",
    "health",
    "money",
    "business",
    "technology",
    "information",
    "research",
    "education",
    "community",
    "environment",
    "society",
    "public",
    "system",
    "security",
    "language",
    "energy",
    "culture",
];

const ZH_WORDS: &[&str] = &[
    "天气",
    "明天",
    "今天",
    "音乐",
    "播放",
    "暂停",
    "停止",
    "闹钟",
    "设置",
    "提醒",
    "电话",
    "打电话",
    "短信",
    "消息",
    "日历",
    "会议",
    "取消",
    "搜索",
    "查询",
    "附近",
    "新闻",
    "温度",
    "时间",
    "日期",
    "导航",
    "路线",
    "公交",
    "航班",
    "预订",
    "音乐播放",
    "购物",
    "餐厅",
];
