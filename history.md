# 分支定位记录

提交号来自先前可见的记录，当前 GitHub 仓库只能核对到 f8c1a49。以下分段之间有缺口。它们不能充当 git log，也不能由短提交号推导源码。

## 第一个区间

f8c1a4945bdd88ece737ed17e7e0270f09f6e210 是目前的远端基线。旧文档中 29d10ab28e95297059fc4a269644fbefa09a33fd 为合并后下一轮研究的起点。这里缺少两者之间的累计补丁。完整的旧 Matcher-next 包若仍能取得，可查 Matcher.bundle、Matcher.patch 或 baseline.patch 和 research.patch。

## 29d10ab 后的前八次提交

早期审查记录保留了下列顺序与标题。当时的临时 proof-main.patch 除这八次提交外还包含未提交的改动，因此不能直接当作第八次提交。

```text
47176aa perf: stop expanding previously delivered suffixes in batch queries
2cab5f9 perf: select a single sufficient view for short exhaustive queries
b1dbb2f perf: retain only the live trie frontier during XOR placement
a36ef3d perf: remove padding from DFA rows without switching search backends
a821ea3 perf: elide the rule permutation when scanner order is already public ID order
c774090 perf: stop complete literal suffix chains at the first repeated pattern
8c78c86 perf: share per-view counters and stop dispatching saturated expression terms
3c11771 perf: borrow rule text through parsing and construct grouped plans together
```

## 终点前八次提交

此前的中间各轮未能完整串起。按最后一轮保留的记录，下面列出本地末段的起点和后续提交。5edc5a9 与 a038dc9 仅保留短编号，两者实际顺序以找回的 Git 历史为准。

```text
e848b2e6cae07fa554fd6f69ebd7964e3f45d33b
45e7cf59789d2bcfb21af5991da1c1f60f79a07d
55da2e33cd92ba0804c87b7ba72195b55749ffb2
b2941f29ef5bb749b2c9a83601e40b6629a61ee9
5edc5a9
a038dc9
66fcc10741302c2f51f6fa4a8e5676c74d285981
e05aedf21732b6351c6680f2622173155fcb0aba
7426256e7af80b244331bd4d7c136df382a01705
```
