# 外部树与点列的核对

[Rust 接口](../INTEGRATIONS.md)可以直接读取调用方持有的树和点列。下面记录输入规模、测量条件和各次结果。

## 外部树与 Newick

necom（`af229fe`）的 `phylo/parser.rs` 先构造递归中间树，再写入按 NodeId 索引的节点表，使用 64 MiB 线程栈，嵌套上限为 4096。HelixLang 的 `crates/helixlang-engine/src/data/newick.rs` 用显式栈读取单棵树，跳过方括号注释。两种输入的区别见[树布局](../DESIGN.md#树布局)。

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
生成 1,000,026 个图元。按[闭包计时的环境](helixexpr.md#解析求值和出图)运行
`/usr/bin/time -f '%M' target/release/examples/expr_cost` 五次，取中位数。
构造图元用时 604.31 毫秒，未计 SVG 写出。整个进程的峰值常驻内存为 997,744 KiB。
只需位图时，还可对照[批量绘制散点](rendering.md#密集数据图层)的测量。

## 与 tva 核对六个点

对照版本为 tva 0.3.3（`5cd509f`）和 HelixLang `2ef6c99`。
tva 的命令在 `src/cmd_tva/plot/`，`src/libs/plot/` 中的 `scatter.rs`、`boxplot.rs`、
`heatmap.rs` 用 Ratatui 的 `TestBackend` 绘制一帧。`render.rs` 合并相邻格的颜色设置。

```bash
sample=$(mktemp)
printf 'x\ty\n1\t1\n2\t4\n3\t2\n4\t6\n5\t3\n6\t5\n' > "$sample"
for size in 40x10 80x24; do
    cols=${size%x*}
    rows=${size#*x}
    tva plot point -x x -y y -l --cols "$cols" --rows "$rows" "$sample"
    tva plot box -y y --cols "$cols" --rows "$rows" "$sample"
    tva plot bin2d -x x -y y --cols "$cols" --rows "$rows" "$sample"
done
rm "$sample"
```

HelixLang 取两轴范围 `[1,6]`，用相同的六个点分别绘制 40 × 10 和 80 × 24 两种尺寸。
运行以下命令查看散点、折线、箱线图和带轴的密度图。记号位置按各自的轴读，行号从 1 起。

```console
$ cargo test --test terminal tva_series -- --nocapture
$ cargo test --test terminal density_axes -- --nocapture
```

- 折线的两个局部峰值在 `[2,4]` 和 `[4,6]`。tva 的纵轴在小窗口为 0 到 10，
  大窗口为 0 到 6。HelixLang 在两个窗口都保留输入的范围。
- tva 的 `src/libs/aggregation/math.rs` 在排序后按 `p × (n − 1)` 插值，
  五数摘要为 `[1,2.25,3.5,4.75,6]`。中位线在 tva 两幅图的第 5、14 行，
  在 `box_chart` 两幅图的第 4、11 行。两幅字符图的箱体上沿分别在第 2、6 行，下沿在第 6、17 行。
- 两端均有六个非空分箱，最高计数为 1。tva 默认在每个方向分 30 箱，
  一个箱在屏幕上可能占多个字符。`density_chart` 中这六个点各占一格。
  对照时排除图例，按分箱计数。

## 与 tva 核对统计量

将两个仓库放在同一目录，运行 `python3 tools/check_tva_plot.py`。
[核对程序](../../tools/check_tva_plot.py)构建本仓库的 `hxs` 和相邻仓库的 `tva` 库，
用临时程序调用 `tva::libs::plot`，把两边的输出分别与预期数字比较。
正常构建和 `cargo test` 不需要另一个仓库。程序使用相邻仓库的工作目录，复测时记录两边的提交和本地改动。
上节使用的 tva 0.3.3 在小样本箱须、大原点回归和箱界归属上与下表有差异。

| 样本 | 应检查的读数 |
| --- | --- |
| `[1,2,3,20]`、`[0,17,18,19]` | 上须 7.25、下须 12.75，分别排除 20 和 0 |
| `[880,880,880,860]`、`[890,810,810,820]` | 下须 875、上须 837.5，分别排除 860 和 890 |
| `[0.5,B,B,B,B+2,B+4]`，B 为 2⁵³ | 减去 B 后上四分位数为 1.5，上围栏为 3.75。上须为 B+2，两端离群点为 0.5 和 B+4 |
| 横坐标从 b 到 b+3，纵坐标 1、3、5、7 | b 取 0、10⁸、10⁹、10¹²，斜率均为 2，截距为 1−2b |
| 两轴范围 0 到 1，横向 9 箱、纵向 2 箱 | 第七条内界 `7 × (1/9)` 的前一个浮点数落在第七箱，界上与后一个浮点数落在第八箱。最大值归末箱 |

前四组用 [ggplot2 4.0.5](../design/19-layered-graphics.md#ggplot2-的层和尺度) 独立复算。
每组读数存入 `y`，运行 `p <- ggplot(data.frame(y), aes(x = "sample", y = y)) + geom_boxplot()`。
`ggplot_build(p)$data[[1]]` 的 `ymin`、`lower`、`middle`、`upper`、`ymax` 和 `outliers` 应与核对程序逐项相同。

第五组若从舍入后的上箱沿 B+2 重算围栏，就会漏掉 B+4。离群值须按下标取回原观测，从偏移量加回 B 会丢掉 0.5。

二维分箱取 `step = 1.0/9.0`，直接算 `floor((7*step)/step)` 会得到 6。归箱时用实际箱界比较，
不能把界上值和它前一个浮点数当作同一点。矩阵每行沿横轴排列，tva 的一维数组按 `2*i+j` 取数，
其中 i、j 分别是从零开始的横箱号和纵箱号。tva 的 `f64` 输入只用于核对两端都能表示的数。
整数与浮点数混用时另跑[换序测试](large-data-graphics.md#换序和工作额度)。

数值核对程序不经过终端排版。在 tva 仓库用上表中 b 为 10⁹ 的四个点另查终端图。

```bash
printf 'x\ty\n1000000000\t1\n1000000001\t3\n1000000002\t5\n1000000003\t7\n' |
    cargo run --locked --bin tva -- plot point --regression -x 1 -y 2 --cols 96 --rows 18
```

点和回归线应同时可见，横轴刻度应能区分 1000000000、1000000002 和 1000000004。
若把刻度文字转回数值来定位，首尾标签舍入成相同文字时，轴宽会变为零。定位应使用格式化前的数值范围。
含 `benches/plot.rs` 的 tva 仓库可用 `cargo bench --bench plot` 测量十万行的回归、箱线统计和二维分箱，计时不含读表和绘制。

## 十万与百万个点

在 Linux x86_64、rustc 1.100.1、HelixLang `2ef6c99` 上用 release 构建。
序号 `i` 为 `usize`，从 0 开始，点由 `((i % 1000) as f64, (i / 1000) as f64)` 生成。
两轴范围都是 `[0,1000]`，输出 80 × 24 格，无颜色。

每个入口单独启动七次，逐项取中位数。`scatter_chart` 和 `density` 直接读取迭代器，
生成点的时间计入绘制。`render` 先将各点存为半径为 1 的实心圆，单列这次构造的耗时。
绘制计时包含生成字符串，写出另计标准输出重定向至 `/dev/null` 并刷新的时间。
峰值常驻内存由 GNU time 统计，包含输入和已有图元。

| 点数 | 入口 | 构造图元（毫秒） | 绘制（毫秒） | 写出（微秒） | 峰值（KiB） |
| ---: | --- | ---: | ---: | ---: | ---: |
| 100,000 | `scatter_chart` | 无 | 0.637 | 5.11 | 3,584 |
| 100,000 | `density` | 无 | 0.402 | 5.30 | 3,288 |
| 100,000 | `render` | 32.95 | 91.84 | 4.03 | 98,012 |
| 1,000,000 | `scatter_chart` | 无 | 6.317 | 4.50 | 3,548 |
| 1,000,000 | `density` | 无 | 3.867 | 5.03 | 3,304 |
| 1,000,000 | `render` | 303.02 | 920.51 | 4.10 | 948,520 |

散点图带坐标轴，密度图按格累计，图稿预览保留原画框的宽高比。三种结果的内容不同。

`cargo test --release --test terminal density_throughput -- --ignored --nocapture`
也计入了生成点的时间。[这个测试](../../tests/terminal.rs)的序号推断为 `i32`。
同机用测试副本只改变序号类型，百万点七次中位数分别为 `i32` 的 20.67 毫秒和 `usize` 的 3.84 毫秒。
两种输入生成的字符图逐字节相同。复测分箱成本时要固定输入的生成方式。
