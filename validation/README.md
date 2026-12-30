# 查询成本的来源与独立反证

第十五轮。工程父提交 59edcdab，计量工具沿用 3d72a227。这个快照用独立目录保存实验。所有计时比较都应按各自的 results/labels 认定参照版本。父提交提供重放工具，并不代表测试的旧程序全部编自此提交。

## 复查

在签出标签的项目根目录运行以下命令。离线步骤仅需 Python 标准库、Git 和项目代码，执行时保留 Python 断言。

    (cd validation && sha256sum --quiet -c ARCHIVE.sha256)
    PYTHONPATH="$PWD/scripts/perf" python3 -B validation/workers.py
    PYTHONPATH="$PWD/scripts/perf" python3 -B validation/verify.py
    python3 -B validation/replay.py --help

前两份脚本校验 7 个主程序版本的来源、183 张主计时表和模拟工作量。另有同程序批量对照的独立清单及回放步骤。原始输入文本没有随报告分发。replay.py 配合已固定的输入包支持重新生成查询。历史 scratch 路径记录了实际构建和调度环境。程序指纹、查询证明和时钟变化分别记录，不把模拟指令数等同于时间。

## 实验结论

- 表 heads 和 subscribers 共 155 张，以 views11 为参照。在预先冻结的 1,548 个单条和 1,548 个批量格上，links15 的 CPU 成本分别变化 −1.59% 和 −1.68%，evidence15 为 −0.96% 和 −0.97%，rows15 为 +0.58% 和 +0.96%。相同程序的未触发路径也有大幅变化。links15 在低命中布尔查询上有一致的回退风险。三种改法都暂缓合入。更窄的直接终止记录和等布局对照留给下一轮。
- 表 lean-pair 共 4 张，直接比较 full13 和去掉已满足拼写跳过逻辑的 lean15。预期触发组每种模式 54 格，删除该逻辑后单条及批量等权 CPU 增加 4.60% 和 5.14%。未触发组分别为 +0.07% 和 −0.12%。结合 analysis/label-work 的八项 Callgrind 复核，保留跳过逻辑作为后续组合验证的候选。
- 表 held-labels 共 6 张，两个词典来源，构建和测试文本分开。以 validated.txt 为准。首次参考计算的九个配置与 Rust 字符边界定义不符。原始参照、失败记录和独立的修订方法见 word-check。计时输入、程序和计时数据均未随参考修订而改动。
- 表 counted 共 18 张。在同一套文本上更换规则的计数要求，并调换两个程序的运行顺序。两个方向均有下降的组也包括没有执行候选逻辑的输入。保留全部对照，推迟对具体扫描器的归因。

更细的留组、时钟、布局和分层分析见 analysis/after/README.md。其中 review.py 可从本快照的 heads 和 subscribers 直接重算，给 --root 传入 validation 的绝对路径即可。固定成本表为跨轮 A/A 观测的单位 CPU 权重。每种工作量在各自格中只计一次，这套权重描述试验的输入组合，不能推断线上流量。

## 同程序区分逐行与跨行成本

pair-gap 含 93 份独立输入组合，每份测两个完整接口，各自同时运行参照和两份候选的逐行及批量版本。块大小为 24，包含尾块，计时前逐行核对分块结果。用两份逐行、两份批量副本，顺序加逆序，形成同一时段内的差分。分析方法见 pair-gap/README.md。实际 CPU 为 1、3。调度尾段由 analysis/catchup-gap 使用原始脚本的同一面板入口，在相同 CPU 独占锁内依次完成原调度中尚未执行的面板，保留原顺序和数据摘要。原调度器在同一锁下重新校验，已完成的读数未覆盖。

以 views11 为参照，batchbudget13 对短文 84 格的 CPU 批量相对逐行差距缩小 4.60%，按基线批量成本加权的净差为 −3.35%。ID 和位置的净差分别为 −5.38% 和 −1.31%。段落 84 格反向增加 6.65%，其中位置增加 8.74%。普通文档合计 168 格净增加 4.84%。batch13 在短文与段落上分别为 −1.61% 和 +8.36%。因此保留原实现。后续可按实际节省的向量块数检验跨行是否有足够余量承担复制和输出分发，不能依据文种或样本身份选路。

单独重算三项位置研究及同程序差分的命令如下。前者已在归档目录执行并与保存的结果逐字节相同，后者在副本中运行，避免触碰快照清单。

    root="$PWD/validation"
    work=$(mktemp -d)
    (cd "$root/analysis/after" && python3 -B review.py --root "$root" --out "$work/restored.tsv" >"$work/checks.txt")
    cmp "$work/restored.tsv" "$root/analysis/after/summary.tsv"
    cmp "$work/checks.txt" "$root/analysis/after/checks.txt"
    cp -R "$root/pair-gap/full" "$work/"
    python3 -B "$root/pair-gap/offline.py" --out "$work/full" >"$work/batch.txt"
    cmp "$work/batch.txt" "$root/pair-gap/full-report.txt"

### 对旧控制组定义的修订

pair-gap/README.md 保存了冻结时的推理。后续复核发现 batch_find 在第一条路径未获准时也会尝试 proof_rows 和 batch_proofs，因而可能进入新的跨行扫描。不能把它和 batch_is_match 合在一起当作未变化的控制。旧报告中的合并控制只保留作历史背景。这里的 full 在冻结时只包含两个完整接口，使用各自的逐行调用和重复副本作对照，这项修订不改变主表中的计算。

冻结脚本把程序路径当作摘要表的键。移动归档后请通过 offline.py 重放，它从冻结清单中唯一解析同名程序原有的绝对路径，仅用于读取对应摘要。初次复放的路径错误见 analysis/relocation.log。此步骤保留原程序摘要、计时脚本、验证和数据不变。
