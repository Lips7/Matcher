# evidence15 退休路径复核及 links15 对照

## 先区分行寻址和字段读取

此前 plan.py 第 156、160、164、198–201 行把一次拼写报告记为一次新表寻址。这个单位属于一个逻辑行，无法据此认定读取了 40 字节。源代码语义下，已退休报告不访问任何订阅者字段。新表的代价之一是元数据跨行距更大。把整行大小乘报告次数会夸大必要载荷，把一次寻址当作一次缓存命中也会低估实际成本。

|步骤|0cdf6f4f|evidence15|links15|
|---|---|---|---|
|每个接受末端|取 state_index，读 heads[head].id|取 state_index，直接定位第一行|同 evidence15|
|每个拼写|patterns[id] 给出长和后缀编号|同一报告行给出 pattern、width、count、next|同一报告行给出 pattern、width、next|
|已退休|查现有位图，直接返回，仍需遍历后缀|同左，构造内嵌切片不读取其元素|同左，无切片构造|
|未退休且属当前窗口|读 targets[id]，多订阅者另取堆切片|一或两项用报告的 inline，三项以上按原表读取|沿用原 targets[id]|
|回调提前结束|停止|停止|停止|

实际顺序可查 evidence15/matcher_rs/src 的 search/dense.rs 第 444–453 行、compiler/reports.rs 第 81–94 行和 query/position.rs 第 431–452 行。只考虑已成功交付且未中断的一个退休报告，必要状态为模式编号 pattern、当前世代的退休位和判断是否还有输出所需的 next。原路径还要从状态头取得首个编号，后续编号来自前一个后缀指针。原路径和两个候选都在进入闭包前计算 start = end − width，优化器可能把运算延后，但不能假定如此。evidence15 还需用 count 做长度至多二的切片构造，除非编译器能证明上限，否则有边界检查。inline 的地址和切片长度不是两个 Evidence 值。退休直接返回后，view.original、原文字节、守卫、事实计数和订阅者均不会被语义要求读取。宽行也一样。

在常见 64 位布局下，新报告含四个 u16 和两个 16 字节的 Evidence。即使只读其中的元数据，也可能把同行内嵌条件所在的缓存行一并带入。旧 Head 含 id 和 terminal_len，后者在此处无用。旧 Pattern 含 len 和 suffix。两张表各项都是 8 字节。新表逻辑上省一次依赖读取，却用 40 字节行距存放退休后仍需的字段。现有静态模型不模拟缓存、指令合并、寄存器复用、投机读取和 Rust 字段物理次序。README.md 中的 new_distinct 还是早期模型的行号集合，不应用来估计共享尾部之后的实际缓存行。

## 可消除的工作上限

令 H 为接受末端数，R 为含继承后缀和别名在内的所有拼写报告数，Z 为已退休报告数，A、B、W 分别为未退休的一项、两项和更多项报告。对这里的完整 DFA 查询统计 R = Z + A + B + W。每条活动报告只计一次目标表，一次额外切片寻址可包含任意多个订阅者。头与报告以外的过渡、状态缓冲、退休位图、原文字节、投影、守卫、位置及最终结果都排除在本模型之外。

- 旧逻辑寻址 O = H + R + A + 2B + 2W。
- 现有 evidence15 的逻辑寻址 N = R + 2W。合并后行内每项仍需读出并处理。相比旧表最多省 H + A + 2B 次逻辑寻址。按工作来源拆开是状态头 H、目标表 A+B、双目标堆切片 B。单独只改变双目标布局最多去掉 B。
- 仅预编译紧凑链接的 links15 保留原订阅表，需 R + A + 2B + 2W 次，节省 H。宽行即使在 evidence15 中也完整保留了原目标寻址。两候选都不删任何终端、后缀、退休检查或已通过的条件。没有从尚未运行这些候选的历史 CPU 数据中推导速度上限的依据。

|集合|H|R|Z|A|B|W|旧 O|links15|evidence15 N|最大寻址缩减 (O−N)/O|其中链接占比 H/(O−N)|仅去双项堆间接层 B/O|
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|短|37869|42362|0|32871|9491|0|132084|94215|42362|67.93%|42.21%|7.19%|
|中|131352|147000|27896|92248|26856|0|424312|292960|147000|65.36%|47.37%|6.33%|
|长|377021|422674|322113|76129|24432|0|924688|547667|422674|54.29%|75.10%|2.64%|
|长词稀疏长文|68521|70401|29606|28456|8546|3793|192056|123535|77987|59.39%|60.07%|4.45%|

前三行是 27 套折叠 case，最后一行为另外 27 套较长且在 4096 字节以上离开 VBMI Quads 的普通词典。短、中篇的另一批长词输入由 Quads 接手，不能计入收益。以段落为例，424312→147000 只涉及其中几张元数据表。即使相关访存完全免费，131352 个接受末端的扫描与 145960 个目标的实际核验仍然存在。历史 pt-medium-case24 的接受链占 13.29% Ir，scan_folded 及其内联回调占 34.54% Ir。二者相加是一个过宽的功能范围，其中大部分逻辑必须保留，不能用其乘寻址比例估算 CPU。

## 与两组旧实验核对

从归档的两个 novel 单条面板，按 plan.tsv 的完全相同 27 个折叠词典筛选，每档只保留两个完整结果 API，共 54 格。按照各自原始 summary.py 重新汇总，并核对同侧 A/A。下表的 CPU 为几何变化，unit 以每格一篇、原侧成本加权，负值表示耗时下降。

|候选相对各自基线|长度|ID CPU|全部位置 CPU|合并 CPU|合并 unit CPU|合并 wall|双时钟有利/不利格|
|---|---|---:|---:|---:|---:|---:|---:|
|adjacent9 对 proof8|短|−0.54%|−0.66%|−0.60%|−0.93%|+0.50%|0/0|
|adjacent9 对 proof8|中|−1.27%|−4.08%|−2.69%|−2.49%|−3.59%|2/0|
|adjacent9 对 proof8|长|−1.99%|−1.51%|−1.75%|−1.56%|−5.57%|0/0|
|state10 对 joint9|短|−2.47%|+0.72%|−0.89%|−0.95%|−3.53%|0/0|
|state10 对 joint9|中|+0.84%|−0.16%|+0.34%|−0.52%|+1.60%|0/0|
|state10 对 joint9|长|−11.54%|−10.37%|−10.96%|−8.10%|−22.17%|3/0|

adjacent9 在所有目标表内直接放两项，保留 heads→patterns 和查目标表本身。每个单项也要检查第二项哨兵。参见 ../../ninth/adjacent/adjacent-review.md。原表 64 位每行 24 字节，双项方案 32 字节。实际保留的普通订阅表合计载荷多 2.32%，case 子组多 21.95%，Wasm32 普通载荷多 37.15%。其单条原始与留出混合组四 API 分别 −0.14%、−1.50%。其基线尚未采用 joint9 的新退休行为。反证是双项占比高并不带来同等降幅，单纯在每行保留更多订阅很难说明收益。evidence15 的另两部分 H 和 A+B 才是直接合并接受行后增加的机会。

state10 在至少 4096 个投影字节、进入有序退休路径且没有独立起点时才查 2048 位的状态缓存。历史短、中行是未启动对照。有效命中直接跳过整个接受状态的拼写列表，连每个拼写的退休位和回调都可跳过。两份第十五轮候选都做不到这一点。依据 ../../ninth/joint-review.md，不改写的 252 个长文组合中 184515 个接受末端可命中状态缓存 133994 次，避免 144578 次拼写回调。如果取消拼写位图而只保留状态位，又会多 26041 次活动访问。当前完整长文模型含改写行，377021 个末端中有 283671 个在进入时全部拼写已退休，这是理想判定机会的上限。多个状态可以共享拼写，已有的状态缓存要先看到该状态才能记录，故这 75.24% 不等于真实缓存命中率。state10 原有四接口全 case 长文几何 CPU −6.73%，语言和自然非中日韩长文分别 +2.79%、+1.40%。只改元数据组织不能声称继承其整条列表跳过的收益，也不能把两组变化率相加。

## 可隔离的替代组织

1. 相邻 links15-all.patch 即 8 字节对照。在完整字节 DFA 的已存在头序号处保留原 u32 模式编号、u16 宽度和 u16 后缀行号。沿用 evidence15 的触发与扫描逻辑，全部订阅仍留在原表。宽度超过 65535、头数或补齐别名后的总行数超过 65535 时回退，65535 为链结束标记。无需指定 MiB 常量。27 套 case 的 11854 行合计 94832 字节，单个最大 9032 字节，原型为 474160 与 45160。直接头只节省 H，预期更适合高退休率。若只有长文受益，应保留段落和低命中样本的反证。
2. 若仍要缩短活动目标访问，保留 8 字节头，另加按 pattern 索引的两项紧凑数组。对联合查询只存 fact、threshold、四位 guard 集合和 raw 标志。每项 16+11+4+1 位，零阈值作未占用标记，首项为零则改用原表，第二项为零表示单订阅者。不能表示的事实号、阈值、第三种 scope 和宽行完整回退。只在退休及窗口归属通过后读该数组，独立于接受状态的多份副本。按这 27 套数据的 9081 个拼写，额外载荷约 167480 字节，包含 8 字节头。若宽行由头上的标志直接回退或字典全部可表示，逻辑寻址最多省 H+B，即首版缩减量的短 52.79%、中 57.05%、长 79.97%。若通过读取首项零来回退，每条不支持的行还会多一次访问。解码和入口分支可能抵消保存的间接层，故第二步只作反证设计，未实现。
3. 更直接的区分办法是把状态链接与活动列表分开验收。若 8 字节头和原型都改善且接近，优先保留小表。若原型仅在活动单项和双项占比高的段落继续改善，再验证按模式存放的紧凑数组。若真正改善只与整串重复相关，另行比较原有状态缓存。绝不能因一个头已退休而忽略同一末端尚未通过守卫、原文或计数的后缀。

links15 复用原有针对稳定与重映射的长度差分、直接字节扫描与有序扫描、跨块命中、密集溢出、短尾和中途停止测试，覆盖单项、双项和更宽订阅。新增同键多别名 65535 行、继承头使总行数超限和拼写数超限检查。两份补丁均针对 0cdf6f4f 分别构建。此前方案的运行结果不应当作新对照的测试结论。

## 复核历史表

在当前目录直接读取现有结果，无需新计时。Python 导入仓库既有 scripts/perf/native_report.py。读取的运行目录为 ../../ninth/integration/runs 和 ../../tenth/statebench/runs。

```sh
PYTHONPATH=/workspace/Matcher/scripts/perf python3 -B - <<'PY'
import csv,sys
from pathlib import Path
from collections import Counter
from importlib.util import spec_from_file_location,module_from_spec
rows=list(csv.DictReader(open('plan.tsv'),delimiter='\t'))
for group in ['folded_case','folded_long']:
    for length in ['short','medium','long']:
        rs=[r for r in rows if r['group']==group and r['width']==length and r['quads']=='0']
        if not rs:continue
        C=Counter()
        for r in rs:C.update({k:int(v) for k,v in r.items() if k not in ('name','width','group','family')})
        H,R,Z,A,B,W,U,O,N=(C[k] for k in ('heads_seen','reports','retired','live1','live2','live_more','full_chain','old','new'))
        assert R==Z+A+B+W and O==H+R+A+2*(B+W) and N==R+2*W
        print(group,length,H,R,Z,A,B,W,U,O,N,O-N,H,A+B,B,*(f'{x:.2%}' for x in ((O-N)/O,H/(O-N),B/O,B/R,U/H,Z/R)))
for path,name in [('ninth/integration','adjacent9'),('tenth/statebench','state10')]:
    sp=spec_from_file_location(name,Path('../..')/path/'summary.py')
    mod=module_from_spec(sp);sp.loader.exec_module(mod)
    for length in ('short','medium','long'):
        fixtures={r['name'] for r in rows if r['group']=='folded_case' and r['width']==length}
        assert len(fixtures)==27
        for contract in ('complete','match_ids_into','find_all_into'):
            allowed={'match_ids_into','find_all_into'} if contract=='complete' else {contract}
            mod.report(name+' '+length+' '+contract,'novel-s novel-hold-s',name,select=lambda k:k.split('/')[1] in fixtures and k.split('/')[2] in allowed)
PY
```
