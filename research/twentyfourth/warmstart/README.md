# 第 24 轮内部切点热身试验

完整字节 DFA 并行扫描时，在内部切点附近取样，减少相邻路重复读取的字节。记录包括算法、历史、模型、反例、测试与独立补丁。时间收益需由配对试验判断。

## 恢复与核验

固定基线为 `0cdf6f4f42e97cc44fc64abcaa43e0d0e202515c`。各补丁单独应用，不能叠加。仅复制 SHA256SUMS 列出的文件和 SHA256SUMS 本身。没有语料正文或编译缓存依赖。

```sh
sha256sum -c SHA256SUMS
export MATCHER_REPO=/path/to/Matcher
export MATCHER_RESEARCH=/path/to/input-root
python3 -B patches.py > /tmp/warmstart-patches
head -3 patches.txt | cmp - /tmp/warmstart-patches
bash verify
```

patches.py 将基线源码读入临时目录，验证补丁能够应用。patches.txt 前三行每个名字后依次为变更后的 src/search/dense.rs、src/search/lanes.rs、tests/unit/search/lanes.rs 的 SHA-256。warm24 的三项与第 24 轮待测工作树一致，补丁索引行有 7 位和 8 位 Git 缩写差别。可选 `python3 -B patches.py --memchr /path/to/libmemchr-....rlib` 需要同版本 rustc 编译的宿主机 memchr。它从源码抽取 DFA、ordered 和 scan_block，合并三条新增测试，另用 thin24 的深度算法再检验一次。两次各通过三条。汇编计数限定 patches.txt 所示 x86-64 编译器的独立函数布局，换工具链时可跳过。隔离测试没有覆盖整个引擎。

verify 重建输入指纹，随后逐字节复核 screen、thin、overflow、compare 和 compare.tsv，结果在 verify.log。可选 `bash verify /absolute/path/to/twentysecond/paths/symbols.tsv` 还核对 symbols.digest 并从原始文件提取 calls.tsv。后者已经冻结。使用开启断言的 Python。

inputs.sha256 按 MATCHER_RESEARCH 相对路径记录 7 份 index.tsv 和 186 对短句、段落词典与文档。另需 MATCHER_REPO 中的 matcher_rs/process_map/NORMALIZE.txt，哈希在 inputs.py 中。可直接按相对路径放置或链接已生成的数据。若需从原文重建，可用 `archive/matcher-ongoing-11` 的独立检出。此标签含完整的 validation/latin/prepare.py、books/kit 和 vocabulary/kit。UD 目录放入其 validation/latin/kit 下三份生成器要求的 18 个 r2.16 文件及 validation/kit/input.sha256 所列的 .conllu 文件。书籍目录按 validation/books/kit/source-pins.tsv 准备。下例要求空的 MATCHER_RESEARCH 目录和两套原文，本次复算使用已生成且指纹匹配的数据。

```sh
export ARCHIVE11=/path/to/matcher-ongoing-11-checkout
export UD=/path/to/all-pinned-conllu
export BOOKS=/path/to/three-pinned-books
python3 -B - <<'PY'
import os, runpy
from pathlib import Path
prepare = runpy.run_path(os.environ["ARCHIVE11"]+"/validation/replay.py")["prepare"]
root = Path(os.environ["MATCHER_RESEARCH"]).resolve()
root.mkdir(parents=True,exist_ok=True)
novel = prepare("novel-s", root, Path(os.environ["UD"]))
prose = root/"prose"
prose.mkdir()
vocab = prepare("vocab-de", prose, Path(os.environ["BOOKS"]))
for rel,source in [("continuum/unstable/novel", novel),
                   ("ongoing/eleventh/books/fixed/data", prose/"books/prepared/data"),
                   ("ongoing/twelfth/vocabulary/prepared/data", vocab)]:
    target = root/rel
    target.parent.mkdir(parents=True,exist_ok=True)
    target.symlink_to(source,target_is_directory=True)
PY
bash verify
```

## 历史相似性

`nice -n 15 python3 -B history.py >/tmp/history.tsv 2>/tmp/history-lines` 只读 Git 对象。对照 history.tsv 核验 21 个标签与提交。范围为 validation 与 experiments 下扩展名 .patch、.diff、.md、.rs、.py 的 2,969 个路径，去重为 1,703 个 Git 内容对象，含 642 份补丁，其中 108 份触及 search/lanes.rs。warm、seam、scan 分列是出现相应线索的对象数，可重叠，补丁只筛新增行。结合检索线索与切分公式，在此范围内未找到根据每个内部切点的局部四字节及其词内最大偏移修改共同步幅的先前实验。

- archive/matcher-validation 的 validation/witness-log/README.md 用已扫描进度、长度和最长词决定是否拆分剩余行。7.patch 每个窗口仍按最长词减一重读。
- archive/matcher-horizon 的 validation/continuations-log/README.md 是最接近的游标复用。c1、c2 将已读前 16 字节的精确游标带入第零路，溢出时也可以用旧游标。c2 增加状态溢出到栈的开销。c4 在已读前缀末端回根时跳过前缀热身。三者都已有一个真实前缀状态，未估算内部新切点。c4 的 126 个语料格 CPU +0.23%，120 个脚本格 +1.96%。
- archive/matcher-rethink 的 validation/lanes/ordered.patch 处理原文试探结束后的跨窗证据。archive/matcher-axiom 的 validation/review/further.md 量化四路缓冲溢出并建议中段改用六路。两者沿用最长宽度。
- archive/matcher-ongoing-06 的 validation/analysis/literal.md 把热身和第九个后路接受列导致的串行重放单独计费。other-first.patch 及第 7 轮 race7、best7 仍按最长词减一切分，调整首个命中后哪些路继续。
- 第 11 轮 validation/analysis/stream-next/stream-review.md 已量化新状态日志中中段 13.51%、长文 2.93% 的写入属于热身，讨论了拆循环少写状态。stream11 与 adaptive11 保留重叠转移。第 12 轮 columns12、gap12 分别改接受列记录和接受条件。
- archive/matcher-candidates-16-23 的 experiments 中 early17 改证据扫描和缓冲预算，duo19 改每步吞吐，direct21、ordered21 改归属与交付次序。这几项在补丁中仍用固定 m−1 或 self.overlap。第 23 轮 tails23b 处理多行 SIMD 残块。

## 正确性与成本边界

n 为输入字节数，m 为最长拼写字节数，N 为路数，f=m−1。原步幅为 max(0,n−f) 整除 N，单路宽度为 n−(N−1)×步幅。第零路拥有其全部端点，后续路各拥有最后一个步幅内的端点。

1. 构建时对每个词的所有四字节片段记下最大零基起始偏移加一，无条目为零。每字节置位 0x20 后乘固定奇数，散列到 16,384 个字节槽。ASCII 折叠等价的四字节一定同槽，其他碰撞只能增大上界。仅完整、无预筛、最长 8 至 255 字节的 DFA 建表，其他表只多一个空指针。短于 64 字节时沿用原布局。
2. 假设重叠只需两个字节。q=⌊(n−2)/N⌋，第 i 路候选起点 p=i×q，查 [p−1,p+3) 得 hᵢ。候选第一个自有端点至少为 p+3。凡活跃前缀的起点早于 p，其路径必包含所查片段，起点必不早于 p−hᵢ。这包括尚未接受的前缀，支持 earliest 的后续扩展。
3. 令 d=maxᵢ⌈hᵢ/i⌉。选重叠 min(f,2+N×d)。若取 f 则沿用原布局。否则每路起点向左移动 i×d，足以覆盖所需历史。第 i 路第一个自有端点同时向右移动 (N−i)×d，因此先前上界仍有效。每个自有端点的最长活跃前缀与串行 DFA 相同，故状态和整个输出链相同。
4. warm24 只改 ordered。溢出恢复位置可能在任意列，仍按 f 恢复。warmblock24 只改六路 scan_block 的内部切点，块首仍保留上一个块的完整历史。thin24 只改 ordered，将 d 放宽为 maxᵢ hᵢ。它使用独立的四字节指针读取，编译期固定 N 为 4 或 6，n≥64 故 q≥10，最早下标 q−1≥0，最晚排他端点 (N−1)q+3≤n，字节数组对齐为 1。该变体需要单独审查。
5. 每个激活扫描新增 N−1 次输入片段和表字节读取。独立 x86-64 函数计数含一次返回，四路精确上界 65 条，保守上界 34 条。内联、分支预测、缓存、寄存器竞争及指令地址会改变成本。六路 104 条和 55 条仅代表同一函数的六路实例。

## 结果与反例

compare.tsv 给出逐词典词法模型，compare.txt 汇总。模拟对象是假设联合折叠引擎选择无预筛字节 DFA，按完整 group 块扫描条件切分的调用。保留 m 的建表门槛。显式失败链逐个检查原布局和调整布局每个归属端点的状态与串行状态一致，共短句 404,233、中段 2,032,208 个端点。重复别名共用词法路径与接受状态。此处没有重跑完整语义或估算用户流量。

|组别|词典与文档配对|激活|完整转移变化|假定在首个词法命中即结束|
|---|---:|---:|---:|---:|
|case 短句四路|1,830|1,300|−10.77%|−0.40%|
|other 短句四路|2,789|2,789|−18.55%|−13.92%|
|books 短句四路|60|60|−20.96%|−5.87%|
|case 中段六路|2,025|1,425|−3.32%|−0.11%|
|other 中段六路|3,150|3,150|−6.58%|−3.03%|
|books 中段六路|60|60|−6.73%|0.00%|
|vocab 中段六路|108|108|−10.75%|−10.68%|

- 第 22 轮 symbols.tsv 中，9 个有四路 ordered 的短句 find_all_into 调用频率与长度模型逐项吻合。原生 VBMI 对许多 other 字典会走 Quads，Callgrind 可能启用不同 SIMD 后端。独立预筛、标量路径、提前证明、回退、起始偏移均可能改变暴露范围。上表是条件工作量。中段六路首个词法命中列只模拟提前停止机会，原六路缓冲扫描通常完成整个块。
- old 和 new 统计所有路的转移次数，extra 是原转移超出正文的次数。positive 是任一路接受的列数，later 是后续路拥有接受状态的列数。early 使用 N×min(首个词法命中的排他端点, 单路宽度)。probes 是额外片段查询次数，lines 是每文档触及的不同逻辑 64 字节表块数，忽略地址对齐和跨文档复用。
- case 短句后路拥有的接受列从 14,535 增至 15,478。1,300 个激活组合中 1,289 个在新第一路宽度内已有词法命中。对这类早退机会，新增查询成本无法靠减少转移偿还。真实 is_match 还受条件、否决和词界约束。
- overflow.txt 给出容量反例。四路 n=1600、m=64、[410,752) 连续接受，旧后路 304 列，新 342 列。六路 n=4096、[700,1042) 连续接受，旧最大后路 306，新 342。两者均能让 341 容量首次溢出。overflow.py 的 limited 仅验证数学边界，n≤341N 时每个后路至多 341 个端点且第零路不扩宽。三个补丁都保留原有溢出处理。
- screen.txt 是首轮未加建表门槛的灵敏度分析。列名末位 b 表示任一查询非零即退回原布局，d 表示按路数折算偏移。倒数第二位 1 表示在候选起点前一字节取样，0 表示从起点取样。其余数字是哈希位数，零表示精确字节。thin.txt 分母只含 m 门槛已通过的扫描。在这些 case 短句上，二字节精确表省 3.21%，四字节散列表精确上界省 14.53%，保守最大偏移省 13.45%。group 将除数向下取二次幂，or 按位或合并各路预计算重叠，member 只保留是否命中。优先比较完整调用和早退合同，再看汇编开销是否足以解释反例。

