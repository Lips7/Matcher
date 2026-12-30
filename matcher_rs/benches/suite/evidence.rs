//! Cross the same vocabulary and documents with four rule structures.
//! Also query fixed normalized dictionaries across all sources.
//! Only the documents change in the holdout partition.
use super::{Dictionary, RuleKind, Runner, corpus};
use matcher_rs::Transform;

const BANK: &str = "card payment account money transfer fee cash bank top change transaction atm refund delivery order exchange rate lost deposit online cancel PIN withdraw verification charge balance";
const COMMANDS: &str = "播放 音乐 明天 天气 查询 附近 导航 闹钟 设置 提醒 电话 时间 消息 搜索 今天 日历 取消 删除 会议 预订 现在 帮我 打开 关闭 一下 路线";
const TECHNICAL: &str = "创建 使用 配置 更新 服务 集群 用户 网络 应用 存储 节点 文件 资源 管理 访问 数据 系统 运行 指定 容器 空间 支持 默认 设置 请求 对象";
const PROSE: &str = "the and he you in of on not with she who have as his this but my her that at from one has be for it";

fn rules(words: &str, shape: &str) -> Vec<(Transform, u32, String)> {
    let compact = shape == "compact-direct";
    let normalized = shape.starts_with("normalized-");
    let shape = shape.strip_prefix("normalized-").unwrap_or(shape);
    let words: Vec<_> = words.split_whitespace().collect();
    words
        .iter()
        .enumerate()
        .map(|(i, a)| {
            // Fixed rotations supply distinct partners without consulting the text.
            let b = words[(i + 7) % words.len()];
            let c = words[(i + 13) % words.len()];
            let transform = if compact && i % 2 == 0 {
                Transform::NORMALIZE | Transform::DELETE
            } else if !normalized && i % 2 == 0 {
                Transform::NONE
            } else {
                Transform::NORMALIZE
            };
            let rule = match (shape, i % 4) {
                ("links", _) | ("mostly", 0) | ("mixed", 1) => format!("{a}&{b}~{c}"),
                ("mixed", 2) => format!("{a}~{b}"),
                ("mixed", 3) => format!("{a}{{2,}}"),
                _ => a.to_string(),
            };
            (transform, i as u32, rule)
        })
        .collect()
}

pub(super) fn run(runner: &Runner<'_>, suite: &str) {
    let data = corpus::Options::suite(suite == "evidence-holdout", false, Vec::new());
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
            "mostly",
            "commands",
            "bilingual",
            "compact-direct",
            "normalized-direct",
            "normalized-links",
            "normalized-mostly",
        ]
        .into_iter()
        .map(|shape| (shape, format!("{name}-{shape}")))
        .filter(|(_, case)| runner.selected(suite, case))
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
        for (shape, case) in cases {
            let rules = if matches!(shape, "commands" | "bilingual") {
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
            let proof = Runner::validate(&matcher, &docs, digest);
            runner.build_row(suite, &case, ns, proof);
            runner.serial(suite, &case, &matcher, &docs, proof);
            runner.batch(suite, &case, &matcher, &docs, proof);
        }
    }
}
