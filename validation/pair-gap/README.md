# 同程序批量差分

先看各程序内部批量和逐行的差额，再在同一计时块中减去参照程序的差额。短文上，旧版 preview.txt 的 batch13 完整查询 gCPU 为 −4.68%，同期未改动的批量接口为 −8.78%。这使整体代码布局、CPU 状态和时间顺序成为可竞争的解释。旧版中篇完整查询为 +4.57%，软件组为 −1.52%，后者按单文档成本加权为 +8.62%。这些旧数据只用于提出问题，以下样本同时测两个模式。

## 重放

在 /workspace/scratch/ongoing/fifteenth/pair-gap 执行。离线核验不调用任何性能程序。

    sha256sum -c SHA256SUMS
    python3 -B plan.py
    python3 -B kit.py check --cpus 0,2
    python3 -B selftest.py

主实验优先跑全量。以下 run 命令才会启动现有二进制。report 仅使用脚本、冻结清单、配置和原始读数，可脱离工作树和程序重放。

    python3 -B kit.py run --cpus 0,2 --scope all --apis complete --out full
    python3 -B report.py --out full

强反证可在新目录补齐未改动接口。若尚未开始，也可直接使用单独的 --apis all --out combined 在相同 fixture 中混排完整与控制接口。两类接口在报告中始终分开。

    python3 -B kit.py run --cpus 0,2 --scope all --apis controls --out negative
    python3 -B report.py --out negative

单 CPU 用 --cpus 2。独立的快速筛选用 --scope screen --out pilot。默认 --pairs 2 --blocks 4 --ms 3 适用于每个版本、模式和进程副本。全量完整接口有 186 个 fixture × API 单元、35,712 组进程 CPU 和墙钟读数，筛选有 58 个单元、11,136 组读数，均另存校准。每个单元各有两组独立进程，每组 12 个进程驻留，串行发请求，单 CPU 同时最多一个工作请求。两条 lane 可并行。每份 fixture 调度命令均套用 flock /workspace/scratch/ongoing/verified/cpu-$cpu.lock，进程在校准前和结束后检查单 CPU 亲和性。短文和中篇的同规则组分到同一 CPU。两条 lane 的顺序由 --cpus 确定。

重复原命令可从已完成的 fixture 继续。脚本按目录原子提交 raw/<fixture>/samples.tsv 和 digest，保留每一条测量及校准。更换脚本、参数、CPU 顺序、计划、输入或程序后校验会停止。使用新目录做独立复现。不要把同一份 screen 与 all 叠加计权。

## 冻结样本与所有权

plan.py 交叉核对 thirteenth/batch13-count.tsv、batch13-census.txt、packets/plans 和 packets/runs 的 views11 A/A、原始索引、规则及文档。指纹须在历史每个接口与 A/A 两侧一致。inputs.sha256 固定所有输入和 /workspace/scratch/batchlab/profile-on-{views11,batch13,batchbudget13} 的 SHA-256。plan.tsv 的 SHA-256 为 e9c6bdae7ce1d094aa7d59ecbf5964a72942ece4b5537e16f851885965897e67。选样只依据 census 中实际纳入过批探测的词典。每 pass 仍处理全部文档，包括未纳入的行和最后一块。软件组每个程序来源有三种词典规模，短文和中篇共用 42 份规则字节，不能把这些单元当作独立随机样本。

| 子组 | fixture | 文档 | 纳入探测 | 尾块行数 | 按行 / 拼接的估计向量块 | 按行 / 拼接 / 按行补预算的估计回退字节 |
|---|---:|---:|---:|---:|---:|---:|
| short | 42 | 5,334 | 4,806 | 7 | 7,124 / 4,929 | 9 / 5,357 / 0 |
| medium | 42 | 3,150 | 1,624 | 3 | 9,199 / 8,485 | 3,159 / 17,669 / 0 |
| software | 9 | 2,304 | 2,124 | 16 | 4,032 / 3,024 | 0 / 0 / 0 |

静态模型来自第十三轮 VBMI 四字节探测估计。screen 在每个来源面板和规则形状内按最小规则 SHA-256 取一组短文，匹配同规则中篇，加全部软件组，共 10 + 10 + 9。只覆盖 0/4 个有非零 tileSuffix 的短文组和 1/4 个中篇组，估算回退字节分别为 0 和 1,816。对 batchbudget13 的预算假说优先全量。软件组没有估计回退，可用来检查预算改动在不触发回退时的代价。模型估算不保证当前处理器的实际调度。

每个程序跑同一 external/<fixture>，完整接口为 batch_match_ids、batch_find_all，控制接口为 batch_is_match、batch_find。选择器分别加 @rows:24 与 @batch:24。matcher_rs/benches/suite/stream.rs 的 owned 在每块为逐行调用收集外层向量，或调用对应的公开批量接口。两者均消费同样的结果并按块释放。无 reuse 或调用方提供缓存。程序在计时外调用 proof::validate 校验实际分块，包括末尾短块，按约定排序结果并与行查询比较。每个进程返回的单位数和整份语义指纹也必须匹配冻结的 views11 记录。任一失败则不采纳该 fixture。

## 配对估计

每个程序的 rows0、rows1、batch0、batch1 是四个独立工作进程。三份程序共享一个校准次数，使用 native_pair.py 的最短 CPU 时长校准。每个块先遍历 12 个进程，再完全反序。任意两条路径投影为 ABBA 或 BAAB，平均槽位一致。连续块和成对新进程组反转首序，每两个块轮换首个程序。程序组起点与遍历方向由固定哈希控制。负块号是校准，按 −1、−2 等出现，不参与报告。正负方向按成本定义，负值有利。

- 每个进程的两次访问用时之和除以 2 × passes × 文档数得到每文档纳秒。令 R、B 分别为一份程序的两个 rows、batch 副本的算术均值。同程序差额 G = B − R。每个块先算 diff_ns = G候选 − G参照。unit_pct 取单元等权的 diff_ns 总和除以参照 B 总和再乘 100。docs_pct 先将分子分母各乘对应文档数，等价于每份 fixture 每种 API 回放一次。分别对单元取中位数可能使分列差额不严格相加。
- 相对指标取 g = [ln(B0/R0) + ln(B1/R1)] / 2，先在同一块计算 d = g候选 − g参照，再按进程组取块中位数，按单元取组中位数。relative_pct = 100 × expm1(单元平均 d)。base_gap_pct 和 candidate_gap_pct 给出各程序 g 的同样换算。row_pct、batch_pct 分别直接比较同一块内两程序的 R 和 B。若两者接近且 relative_pct 接近 0，旧的跨程序批量变化可能源自共同移动。统一等比变化保留已有纳秒差额的缩放，因此同时读绝对和相对指标。
- A/A 在每份程序分别算 ln(R1/R0)、ln(B1/B0)，同一块跨程序相减，采用相同中位层级。对每一程序对、宽度、合同类别和时钟，取两种对照的单元绝对对数变化的第 90 百分位中的较大值。每个新进程组都须让 d 越过该阈值且 diff_ns 同号，才计入 lower 或 higher。both 还要求 CPU、墙钟同向。summary 中 aa_* 是该行子集的描述值，具体判别阈值见 details。不同于显著性检验，阈值仅用于噪声排查。
- programs.tsv 记录各程序原始差额、纳秒和 A/A。pairs.tsv 记录每一组进程的差分。details.tsv 汇总到单元。summary.tsv 按宽度、普通宽度合计、子组与 API 汇总，包含两个候选相对 views11 及 batchbudget13 相对 batch13。CPU 来自调用进程读取工作进程 CPU 时钟，含管道开销。墙钟来自 Rust 循环。主看 CPU，单列墙钟检查调度影响。旧版 preview 的跨程序批量成本对应直接 batch_pct 的问题，当前 24 行分块与旧版整份调用存在差别。

最强的反证是同程序的差额没有同步改善，或未改动接口也出现相近变化，或完整接口的收益只见于个别高权重词典且新进程组方向不一致。若预算恢复是主要原因，batchbudget13 相对 batch13 应主要改善 tileSuffix 非零处。应同时看相同规则在短文和中篇上的差异。程序专属代码布局、初始化、缓存状态、周期性调度仍可能影响两种模式，单一块大小和入选组也不能外推到任意批量查询。

编写脚本时只做离线校验和合成时钟回放。合成验收包括线性槽位漂移、批量独立降本、整份程序等比变动、A/A 扰动、时钟或单位错误、顺序错乱、结果及文件损坏。
