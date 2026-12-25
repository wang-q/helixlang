# 终端字符绘图

已有图稿用 `terminal::render` 预览。手上只有点列或分箱计数时，可用[统计图接口](#按行列排布统计图)，
按可用的行列重新安排坐标轴和标签。默认构建包含终端后端。Rust 库需启用 `png` 特性。
两个入口都直接生成字符串。

```console
$ hxs figures/cube.hxs --terminal --cols 80 --rows 24
$ hxs figures/cube.hxs --ascii -o cube.txt
$ hxs figures/cube.hxs -o cube.ansi
```

## 预览已有图稿

[预览器](../../src/render/terminal.rs)读取已有图稿的 `Figure`，沿用其中的图元位置。
字符网格的尺寸、选字和标签限制见[终端预览](../spec/output.md#终端预览)。

- 树枝等水平、垂直线段按连接方向合并。每格用四个方向标记保存线段，遇到分叉时再选对应的线框字符。
- 点阵模式复用 PNG 的绘制过程。先在内存画布上合成几何图元，再按每格八个点的透明度选字符。
  这样能保留图元叠放次序。纯文本会丢失颜色差异，相邻实心填充可能连成一片。
- 标签单独按显示宽度占格，避免把文字栅格化成难以辨认的点阵。

[终端测试](../../tests/terminal.rs)用 `((A,B),(C,D));` 核对叶名和线框分叉，
另查右边界、中文、组合字符、控制字符和 ASCII 输出。

## 按行列排布统计图

数值轴按给出的范围定位，内部刻度取 1、2、5 的十进制倍数，优先保留两端标签。
调用方给出统计结果、系列次序和显示范围。字符格只在终端绘制时取整。

### 散点和折线

`scatter_chart` 和 `line_chart` 接收点迭代器、横纵坐标范围和 `Options`。
同一格中的不同点位可以叠加，ASCII 模式每格至多一个 `*`。
折线按输入顺序连接，非有限或越界的点报错。

[多系列图](../INTEGRATIONS.md#多系列点线图)用 `series_chart` 依次叠加各系列。
每组分别指定单列宽的标记、图例和是否连线。采样点所在格优先显示标记。
回归线由调用方提供采样点，方程可写入图例。标题和图例各占独立行。

### 箱线图和柱状图

`box_chart` 接收横坐标和五数摘要，依次为下须、下四分位数、中位数、上四分位数、上须。
箱体宽三列。多个分位数落在同一行时优先显示中位数。`category_boxes` 按输入顺序
为类别等分横轴，`grouped_boxes` 另接收离群点。离群点与箱体同格时保留箱体。

`category_bars` 从零线分别向上、向下画正负柱，纵轴范围须包含零。
`grouped_bars` 每类接收一至四个数，可以并排，也可以按正负分别堆叠。
高度不足一格的分段可能不可见。分类标签与柱子、箱体共用类别中心。

### 密度和分箱

`density(points, x, y, &options)` 逐个读取 `(f64, f64)`，每格一个分箱。
区间左闭右开，最后一格含上限。跳过范围外的点，非有限输入和无效范围报错。
80 列、24 行的 `u64` 计数数组占 15,360 字节，另需字符串和调用方输入的空间。

计数达到最密格的 5%、20%、40%、60%、80% 时，分别显示 `·░▒▓█` 或 ASCII 的 `.:+*#`。
低于 5% 的格显示为空白。要看稀少的点，可改用散点图。

`density_chart` 先给轴、刻度、密度图例和最高计数留位，再用剩余的格分箱。
改变行列数会改变分箱边界。已有固定计数时，[`binned_chart`](../../src/render/terminal/charts.rs)
接收从左下角起逐行排列的计数和横向箱数。每个箱占一格或多格，格数不足时报错。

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
