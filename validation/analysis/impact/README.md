# 静态验证资料

结论见相邻的 `impact13.md`。在本目录中使用 Python 3 依次运行下列脚本。所有输入来自归档或基线，没有调用待测扫描器或计时。

- `python3 -B impact.py >impact.txt` 根据既有交替作用域的自然规则估计严格影响集合。脚本只解析这一套受约束表达式。原文规则位置和规范化规则位置按 `eleventh/package/validation/kit/oracle.rs` 复原，词边界表读取共享构建目标中的 `word_edges.bin`。
- `python3 -B masks.py` 写出 `dicts.tsv` 和 `masks.tsv`，比较当前、按首字节、八类次字节、精确次字节和三字节条件。此处的 `tail` 与 `blocks` 统一模拟旧式逐块前进加标量尾部，供分解机会使用。实际补丁改用重叠尾部。
- `python3 -B actual.py >actual.txt` 按真实补丁的稀疏分组、AVX2 两级查表以及重叠尾部复核中长篇。每个可能键对应的位均断言保留。
- `python3 -B weights.py >weights.txt` 用第十一轮历史表估计各组触达成本。分母是选定九个面板的完整 ID 与完整位置，分子只认自然面板中已确认的词典。
- `static.py` 和 `nibble.py` 为筛选阶段的合并与低位冲突模型。用于否决过宽的全局分组及未复核的低四位筛选。实际实现以 `actual.py` 复核为准。

输入包括 `ongoing/diagnosis/notes/final-activation.txt`、`rethink/mine/compounds/external`、十一轮 probe 和 exposure 保存的 views11 日志及 `transform-review/source` 的固定规范化映射。短、中、长三档规则逐字节复核，仍假设历史编译路由未改变。
