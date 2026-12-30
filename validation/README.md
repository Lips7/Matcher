# 第十六轮发布证据

归档父提交为 2eb0cb37，包含 7859a5c6 的查询实现及更新后的设计文档。决策见 adopted.md，实测的比较基准为 59edcdab。这里只收发布相关证据，其他候选和从 c85ef090 开始的累计结果将独立记录。额外的第十七轮开关实验沿用自身的计划及校验。

|目录|独立原生表|用途|
|---|---:|---|
|fusion|62|主面板 31 对，含同程序对照及额外保留组|
|crossrun|12|固定文字、拼写与守卫，只换条件结构的第十二轮复查|
|repeats|8|选定的长文，三对进程，含换序复测与已带标签的另一构建|
|crossover|18|在同一程序中分别调节两项路径，见 measure/crossover.tsv|

这里的 100 张表来自不同实验，不可合并算平均值。每种模式的主面板有 1,548 个查询配置。对照的 CPU 成本见 costs/weights.tsv。analysis/attribution 分开报告可进入改动路径的配置。analysis/release-review 记录低频回退、否定性证据和历史复查，跨轮引用需要相应归档。qa/compose 保存实际测试结果。

在包含父提交的仓库中切换到归档，在项目根目录离线执行以下命令。核验使用现有数据，无需联网。

```sh
export PYTHONPATH="$PWD/scripts/perf"
python3 -B validation/workers.py
python3 -B validation/verify.py
```

重跑一小组需 Rust 工具链和原始公开输入。首次准备输入可能需要网络，已有文件可用 --inputs 指定。

```sh
python3 -B validation/replay.py natural-other /tmp/matcher-16 --fusion solid16 --limit 2
```

归档不包含原文、编译产物或认证信息。变更证据为源文件指纹、补丁、原生表和可复算脚本。绝对路径用于标明实验机的产物位置，并非离线复核的前提。
