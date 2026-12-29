# columns12 栈帧检查

本目录由第十一轮的离线脚本生成。额外的候选名称为 columns12，程序还会列出默认的 views11、combined11、adaptive11 对照。重新提取时在 twelfth 下使用独立输出目录。

```sh
python3 -B ../eleventh/stack-only/audit.py --binary columns12=/workspace/scratch/batchlab/profile-on-columns12 --out columns-review/recheck
```

`inputs.tsv` 记录现有二进制的哈希和构建标识。`symbol-groups.tsv` 是分族汇总，`stack-frames.tsv` 给出逐符号的入口帧大小估计。依据每个函数入口最多 112 字节的 push 和 sub rsp 常量判断。栈页探测计数依据页大小的地址调整与栈写入组合。这个估计没有计入调用链的其他部分、回调重入或动态栈调整。columns12 直接完整证据扫描的源代码路径为 stream_ends → collect_columns → scan_lanes。访问原始字面量或 Progressive ID 的 visit_ends 走另一条路径。静态结论和适用范围见上级 twelfth/columns-review.md。
