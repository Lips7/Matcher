use matcher_rs::Transform;
use std::{collections::HashSet, env, fs, path::PathBuf};

// Each route has a Chinese alternative so simplification cannot split off
// an ASCII-only VARIANT group. All terms survive normalization and VARIANT.
// A majority of direct rules plus vetoes keeps the single-view mask eligible.
const ROUTE: &str = "
餐厅|restaurant 外卖|takeaway 配送|delivery 退款|refund 支付|payment 订单|order
酒店|hotel 客房|room 早餐|breakfast 预订|booking 前台|reception 咖啡|cafe
天气|weather 音乐|music 新闻|news 日历|calendar 会议|meeting 交通|traffic
闹钟|alarm 提醒|reminder 电话|phone 搜索|search 航班|flight 路线|route
银行卡|card 转账|transfer 账户|account 取款|withdrawal 余额|balance 汇率|exchange
服务|service 网络|network 节点|node 日志|log 资源|resource 存储|storage
送到&门口~不要 修改&地址|时间 联系&骑手~不用
房间&安静~不够 退房&延迟|推迟 入住&发票
设置&闹钟~取消 查询&天气|时间~明天
信用卡|card&消费|charged~退款|refund 付款|payment&失败|failed
";

const ALARM: &str = "
闹钟|alarm 提醒|reminder 叫醒|wakeup 通知|notification 定时|timer 日期|date
延迟|delay 超时|timeout 取消|cancel 错误|error 警告|warning 失败|fail
遗失|lost 被盗|stolen 欺诈|fraud 安全|security 拒绝|declined 冻结|freeze
设置|添加&日历|会议~取消 播放&音乐~停止 联系&电话~不要
订单&未送达~退款 外卖&漏送|少送 预订&取消~确认 退房&时间~延迟
支付|payment&重复|twice 转账|transfer&处理中|pending~取消|cancel
账户|account&验证|verification~完成|verified
节点|node&状态|status~正常|ready 服务|service&不可用|unavailable
";

pub fn rules(group: &str) -> Vec<(Transform, u32, String)> {
    let mut rules = Vec::new();
    let mut add = |base, transform, terms: &str| {
        for (i, expression) in terms.split_whitespace().enumerate() {
            rules.push((transform, base + i as u32, expression.to_owned()));
        }
    };
    let normal = Transform::NORMALIZE;
    let compact = normal | Transform::DELETE;
    match group {
        "route" => add(1, normal | Transform::VARIANT, ROUTE),
        "route-t7" => add(1, Transform::checked(7).unwrap(), ROUTE),
        "route-t15" => add(1, Transform::checked(15).unwrap(), ROUTE),
        "alarm" => add(1001, compact, ALARM),
        "both" => {
            add(1, normal, ROUTE);
            add(1001, compact, ALARM);
        }
        _ => unreachable!(),
    }
    rules
}

// Controlled service conversations. Include every pair exactly once, cycling
// through both dimensions instead of repeating sixteen identical prefixes.
fn conversations(requests: &str, notes: &str) -> Vec<String> {
    let starts: Vec<_> = requests.trim().lines().collect();
    let ends: Vec<_> = notes.trim().lines().collect();
    assert_eq!((starts.len(), ends.len()), (16, 16));
    (0..256)
        .map(|i| format!("{}{}", starts[i % 16], ends[(i + i / 16) % 16]))
        .collect()
}

const MEAL: &str = "
今天的午餐可以少放辣椒吗？
外卖到了请放在门卫那边。
麻烦把配送时间改到十二点半。
这份订单怎么还没出餐？
请联系骑手，送到小区南门。
地址填错了，能帮忙修改一下吗？
刚才支付失败，重新下单会重复扣钱吗？
两份牛肉面只有一份到了。
汤洒出来了，请问怎么申请退款？
餐厅电话打不通，今天还营业吗？
说好送到门口，一直没人来。
这单能取消吗？
请帮我查一下，外 賣现在到哪了？
两杯冰美式要分开放，谢谢。
早餐可以提前一点送来吗？
請問訂單裡能再加一份米飯嗎？
";
const MEAL_NOTES: &str = "
不用打电话。
我会在楼下等。
订单号是Ａ１７３。
谢谢！
一会儿要开会，请发短信。
不用联系骑手了。
麻烦给个准确时间。
店里一直没回复。
请尽快确认。
请在应用内通 知我。
我这边网络不太好。
一直显示处理中。
可以帮忙问一下餐厅吗？
今天是第一次用这个服务。
如果不行我再想想别的办法。
我人在附近，有需要的话可以去店里一趟，只是现在不太方便接电话。
";
const HOTEL: &str = "
这周六想预订一间双床房，住两个晚上，大概晚上九点才到。
房间靠近电梯，晚上一直有声音，小孩子醒了好几次。
飞机晚点，今天可能要半夜才能到酒店，麻烦保留到凌晨两点。
打算延迟退房到下午两点，多收多少钱，能不能用积分抵扣？
明天要赶早班车，能安排叫醒服务吗？最好是早上五点半。
上周入住的发票还没收到，邮箱已经检查过了，垃圾箱里也没有。
能不能帮我留一间安静些的房间，离电梯远一些就行？
我们带小朋友过来，想提前问问有婴儿床吗？
房卡好像没法开门了，刚换了一张还是这样。
我已經在網上預訂，還要去前台登記嗎？
刚到大堂，看到一楼的 Café 关门了，附近还有别的地方可以吃饭吗？
公司临时调整了行程，原来的日期去不了，想换到下周。
麻烦把我这边的行李送到门口，一个黑色的拉杆箱和一个小包。
那间客房的空调不太好用，温度降不下来，已经开了快两个小时。
请问会员的早餐券能给同行的人用吗？我们是分开订的。
我刚刚看到一条扣款提-醒，上面写的是 HOTEL，想核对一下金额。
";
const HOTEL_NOTES: &str = "
谢谢。
等您的回复。
不用打电话。
我再等一会儿。
能帮忙确认一下吗？
我问过前台了。
已经发了邮件。
麻烦看一下预订记录，我现在没法登录。
下午三点前有时间，可以到大厅找我。
手机信号不好，麻烦通过短信告诉我处理结果。
刚才打电话没联系上，看到这条消息麻烦您回一下。
订单上写的是另外一个人的名字，是同事替我订的。
这个问题上次入住的时候我也问过，当时说可以处理。
如果需要补交费用，请先告诉我金额和支付方式，我确认一下。
我刚发的那条消息里有确认号码，请不要取消原来的订单。
我们一共三个人，明天一早就要出发了，最好今天晚上能给个答复。
";

pub fn documents(source: &str) -> Vec<String> {
    let root = env::var_os("MATCHER_BENCH_DATA").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/bench-data"),
        PathBuf::from,
    );
    let read = |name: &str| {
        fs::read_to_string(root.join("dev").join(name))
            .expect("run python3 scripts/perf/prepare_bench.py from the repository root")
    };
    let docs = match source {
        "meal" => conversations(MEAL, MEAL_NOTES),
        "hotel" => conversations(HOTEL, HOTEL_NOTES),
        "request" => read("zh-short.txt").lines().map(str::to_owned).collect(),
        "banking77" => read("bank.txt").lines().map(str::to_owned).collect(),
        "paragraph" => {
            // Keep whole sentences and use each of the eight Kubernetes
            // development articles once, in the original order.
            let mut docs = Vec::new();
            for article in read("zh-long.txt").lines() {
                let sentences: Vec<_> = article.split_inclusive('。').collect();
                for i in 0..32 {
                    let start = i * sentences.len() / 32;
                    let end = (i + 1) * sentences.len() / 32;
                    docs.push(sentences[start..end].concat());
                }
            }
            docs
        }
        _ => unreachable!(),
    };
    assert_eq!(docs.len(), 256);
    assert_eq!(docs.iter().collect::<HashSet<_>>().len(), docs.len());
    assert!(docs.iter().all(|d| !d.trim().is_empty()));
    docs
}
