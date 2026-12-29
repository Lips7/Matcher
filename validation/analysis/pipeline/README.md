# 第十四轮独立管线研究

## 优先级与已有证据

查看上层 mask14.md、raw14.md。建议把位置列首版作为机制对照。优先验证长词核验能否重用已加载的端点字节。它不需要额外扫描，适用于更多词典与接口。两份代码分别以 0cdf6f4f 为基线，各自的完整补丁包含测试，不能用其中一个的结果推算组合成本。

本地归档 archive/matcher-validation 的 single-log/duo.patch 是 65536 项字节对映射加扩展转移矩阵，目标为早停。archive/matcher-ongoing-01 下 main/links.patch、triple.patch 对标量后缀做一个或三个哈希查询。第七轮 roadmap-review 指出大量短词，但当时建议缩短每次接受时的元数据路径。第九轮已引入计数退休，第十轮 Quads 用两个打包端点核验 4–8 字节，另有 live10 和 state10 的缓存路线。第十一轮 mask11 仍先执行六路 DFA 推进，stream11 记录全量状态。在第十二轮的签名状态变体和第十三轮的词典变换预检之外，此目录研究直接按拼写聚合起点，或在现有完整字节比较中产生可跨结果契约复用的事实。检索过本机现有归档的文档、候选名称和相关 Rust 补丁，没有发现这两个同构实现。不能保证其他未在本地的分支从未出现相关思想。

profiles.txt 的历史 Callgrind 自身开销按 30 次和 10 次完整重放之差除以 20。先验证每份数据的 self 分项严格等于文件末尾 totals，再按函数名归类。self 分类受内联影响，不能把回调内部指令全算作搜索循环。模拟器和原生运行可能选择不同 ISA。pt-medium-case24 的 find_all_into 合计约 1116637 条 Ir，六路推进占 30.96%，接受链 13.29%，scan_folded 及其回调 34.54%，投影 5.42%，源区间查找 1.70%。三个主要环节合计 78.79%，支持先研究减少状态推进和回调的可能性。ro-long-case512、de-long-case128 的推进分别占 Ir 的 24.19%、27.14%，占 Bcm 的 43.33%、49.46%。JNI 全量对照主要路径不同。该估算不等同于 CPU 耗时占比。

## 离线复现

在本目录使用 Python 3。所有输入为固定源码、既有静态文档和已完成的历史表。解析器只理解这些归档的交替原文与 NORMALIZE 语法。脚本不调用 Matcher、不编译、不生成新计时。

```sh
python3 -B profiles.py | diff -u profiles.txt -
python3 -B proof.py | diff -u proof.txt -
python3 -B census.py | diff -u census.txt -
python3 -B screen.py | diff -u screen.txt -
python3 -B exposure.py | diff -u exposure.txt -
python3 -B packed.py | diff -u packed.txt -
python3 -B paths.py | diff -u paths.txt -
```

- profiles.py 使用 ongoing/eleventh/work 中保存的 views11 日志。它只读 Callgrind 已有文件。proof.py 枚举 65536 种单字节输入与词典组合，并检查四至八字节的 496 种位置布局和一个九字节反例。
- census.py 同时写 counts.tsv，完整枚举小型词典的窗口词法结果，用独立的全串查找检查起点集合。whole 为最多 64 个拼写行的整表模型，le3 只统计至多三字节的子表，不是实际路由。eq 是每窗给每个相关字节建一列的假想 SIMD 比较数。present 是知道该块实际字节集合的理想下界。native_visits 为考虑旧退休门槛后预计进入回调主体的拼写次数。native_targets 为对应订阅者数。needed、row_required 分别表示单个订阅者只保留到达标的合格次数、拼写在独立退休时的必要访问。非 case24 控制组的调度只作机会模型，不是实际调用次数。
- screen.py 写 screen.tsv。逐行校验 387 个普通词典键与第十二轮既有计划一致。每项列出第一个静态排除原因，多个限制可同时生效。
- exposure.py 写 exposure.tsv。按 mask14 的实际订阅者而非不同拼写模拟每窗活跃位，提前在首次空掩码时停止该订阅者的剩余标签相交。历史 CPU 使用 ongoing/twelfth/contracts/runs 下九个核心面板的 source12.tsv，取 side 0 即 views11，校验 1548 个非批量单元各有 16 行。每格的 cpu_ns / passes / units_per_pass 取中位数。完整契约只含 find_all_into 和 match_ids_into。全体契约把 9 个词典的 find 一并视作潜在触达，实际早停会使其偏大。
- packed.py 写 packed.tsv。它以完整词法扫描估计 42 套长词词典的理论上限，不含密度切换和退休。paths.py 写 paths.tsv，在同组上按候选表、宽度与稀疏门槛分别模拟 4 种 SIMD 后端及退休。在被证明借用且无原文别名时才计入可用的原文核验缩减。详见 raw14.md。任意来源的文档可能被多套规则重复使用，不能据此估计真实生产流量。

这些脚本需要保留本地 scratch 目录结构。相对本目录向上两层为 ongoing，另上一层为 scratch。词典和文档目录在 census.py、screen.py、packed.py、paths.py 的路径表中列出。对应源于 continuum、rethink、horizon、flow 的 UD 派生文件以及第十轮软件和第十一、十二轮书籍与词汇面板。没有在此处复制文档原文。规范化表使用第十一轮 proof 的 NORMALIZE.txt。字符词边界使用第九轮已生成的 word_edges.bin 并严格校验 SHA-256。已装入另一构建目录时可把 census.py 的路径指向散列完全相同的已有文件。

## 补丁核对

两个相邻工作树位于 0cdf6f4f。已检查 git diff --check 和正反向应用。raw14-all.patch 也可在 45386b1f 直接应用。mask14 在同一位置增加独立方法，与 45386b1f 的 source_witness 插入位置重合。只在 45386b1f 上用 git apply -C2 --check 可匹配该方法后的两行上下文。本次比较不要求组合这些实验。
