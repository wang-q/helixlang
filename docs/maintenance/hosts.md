# 外部树与点列的核对

[Rust 接口](../INTEGRATIONS.md)可以直接读取调用方持有的树和点列。下面记录输入规模、测量条件和各次结果。

## 外部树与 Newick

necom（`af229fe`）的 `phylo/parser.rs` 先构造递归中间树，再写入按 NodeId 索引的节点表，使用 64 MiB 线程栈，嵌套上限为 4096。HelixLang 的 `src/data/newick.rs` 用显式栈读取单棵树，跳过方括号注释。两种输入的区别见[树布局](../DESIGN.md#树布局)。

本机 release 构建下，每种树各一万叶，不写枝长。各进程读入字符串后单次计时，峰值为整个进程的 RSS，单位 KiB。两者保存的字段不同，数值只供定位瓶颈。

| 树形 | necom 解析 / 峰值 | HelixLang 解析 / 峰值 |
| --- | --- | --- |
| 平衡 | 7.01 ms / 9272 | 1.60 ms / 5552 |
| 星状 | 2.61 ms / 5040 | 0.70 ms / 3760 |
| 梳状 | 超出嵌套限制 | 1.37 ms / 5556 |

以 necom 的 NodeId [直接绘制](../INTEGRATIONS.md#直接绘制外部树)前两组，分别有 39997 和 20001 个图元，逐项对照 HelixLang 从同一字符串生成的图元，调试输出一致。仓库内用 `cargo test --test tree indexed_tree_matches_newick` 核对三种布局与错误输入，无需安装 necom。

## 百万点的图元构造

借用点列省去了复制输入的开销。`Chart::figure` 仍为每个标记建立文字图元。
[计时程序](../../examples/expr_cost.rs)在 320 × 180 的绘图区画一百万个点，关闭连线，
生成 1,000,026 个图元。按[闭包计时的环境](../design/23-hxs-expressions.md#解析求值和出图)运行
`/usr/bin/time -f '%M' target/release/examples/expr_cost` 五次，取中位数。
构造图元用时 554.83 毫秒，未计 SVG 写出。整个进程的峰值常驻内存为 998,164 KiB。
只需位图时，还可对照[批量绘制散点](../design/16-png.md#密集数据图层)的测量。
