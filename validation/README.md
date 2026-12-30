# 扫描和批量接口的历史对照

在仓库根运行 `python3 -B validation/workers.py` 复核五份计时程序来源，执行 `python3 -B validation/verify.py` 重算 173 张原始表。历史基线和各参与程序见 workers.tsv，代码和测试补丁见 analysis。未附外部语料。

按固定每文档成本加权，early17 的单条和批量 CPU 下降 1.02% 和 0.92%，bitmap17 下降 0.85% 和 1.01%，strip17 下降 0.88% 和 0.69%。多个只触及批量查询的候选在单条对照中出现同量级波动。不能把这些全组差值直接解释成算法收益。独立核对同二进制开关对照见 crossover/analyze.txt 和 measure/crossover.tsv。此标签只归档实验，不改变工程分支。
