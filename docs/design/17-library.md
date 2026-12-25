# Rust 绘图库接口核对

调用方负责选列、分组和统计。HelixLang 可接收已经定位的图元，也可按数值范围绘制多系列点线图。
下表是当前调用建议，未承诺跨版本兼容。升级时用两个例子核对输出。

| 调用场景 | 建议入口 | 边界 |
| --- | --- | --- |
| 直接画图 | `Item`、`Style`、`P`、`figure_of` | 纵坐标向上，每毫米 6 个逻辑像素。使用默认样式补齐未设置的字段 |
| 字体与布局 | `Font::from_bytes`、`Face::width`、`bounds_of`、`figure_of_with` | 度量和写出使用同一份字体。空图可能没有有效面积，固定版面显式设置 `Figure.bounds` |
| 语言输入 | `compile`、`compile_with`、`compile_with_font` | 保留编译诊断。手工构造图元不会自动执行语言层的阴影、锯齿与虚线展开 |
| 注册图块 | `Library::register_pic`、`register_pic_with` | `usepic` 只在当前库查找。`Library::compile_with_source_map` 同时给出[正文和调用位置](../HELIXLANG.md#55-源码位置) |
| 矢量输出 | `svg::to_svg`、`pdf::to_pdf` | 默认 SVG 由查看器选择字体。PDF 缺字时返回错误 |
| 密集图层 | `png::render`、`png::Layer`、`png::rasterize` | 仅启用 `png` 即可。显式给出画框和图层顺序，位图不参与自动边界计算 |
| 印刷输出 | `svg::to_print_svg`、`pdf::to_pdf_with_rasters` | 插入位置对应顶层图元下标。需要标题或整图替代文字时调用 `pdf::to_pdf_with_rasters_and_metadata` |

## 集成核对

- `cargo test --example grouped` 比较同一张分组图的语言输入和 Rust 输入。SVG 和 PNG 逐字节比较，PDF 检查能否写出。
- `cargo run --example hybrid` 用同一份碱基组成数据生成纯矢量图和混合图。[印刷尺寸与图层](16-png.md#局部栅格化与印刷尺寸)记录采样规则。
- 外部项目优先使用构造函数，避免复制整份 `Figure` 字段表。解析器、AST、源码映射与语法键表适合编辑器和语言工具，绘图数据结构无需依赖这些接口。
- `Figure.items` 和 `Figure.bounds` 可分别修改。修改图元后应重新计算自动边界，或保留调用方指定的固定画框。

### 同一份图稿的跨格式核对

沿用[专题测试](../../tests/topics.rs)的图稿与变量，调用 `compile_with` 得到 `Figure`。
普通 SVG 逐字节比对。另用 `png::to_png`（倍率 1）、`pdf::to_pdf` 和开启文字轮廓的
`svg::to_svg_with_options` 写出同一份图，按图稿核对三个入口的报错。

默认 SVG 可以由查看器补字。[PNG](../../tests/png.rs)、[PDF](../../tests/pdf.rs) 与
[轮廓 SVG](../../tests/outline.rs) 都需要字体提供字形。遇到缺字时，用 `Font::from_bytes`
读入含相应字形的字体，再调用 `compile_with_font` 重新排版。更换字体可能改变字宽和画框。
图元位置和次序见[几何回归测试](../../tests/audit_regressions.rs)，
渐变、透明度、裁切和文字范围另做[跨格式像素检查](16-png.md#跨格式像素检查)。

混合 PDF 的[热图测试](../../tests/hybrid.rs)还检查同一份文件能同时保留位图、文档标题、
整图替代文字与字符映射。调用入口见[位图与分页](#位图与分页)。

## 构造路径和安排图层

以下接口接收逻辑像素坐标，见 `tests/construction.rs`。返回的 `Subpath` 可直接放入 `Item::Path`，描边与填充由调用方设置。

| 操作 | Rust 入口与边界 |
| --- | --- |
| 三点圆与弧 | `geom::circle_through` 返回圆心和半径。共线时报错。`arc_through` 在第二点分段，按顺序经过三点 |
| 插值 | `geom::bezier_through` 按两段弦长之比确定中间点的参数。`hobby` 使用单位张力和单位端点卷曲度，闭合时不重复首点 |
| 顶点 | `geom::polygon` 与 `star` 从给定角度逆时针排点，角度用度，星形另给内半径 |
| 拼接 | `geom::merge_path` 将开放子路径接成一条，间隙用直线连接，最后可选择闭合 |
| 映射 | `geom::viewport` 从数据范围和画框得到六个仿射系数。`transform_path` 同时变换端点和控制点，描边宽度不变 |
| 平面 | `geom::project_plane` 接收投影后的原点和两个基向量，适用于正交投影的任意坐标平面。透视投影和遮挡仍由 `project` 处理 |
| 排序 | `geom::layered_figure` 按有符号整数深度从小到大排序，同深度保留输入次序并合并为一层。使用内置字体 |
| 组透明度 | `png::Layer::Group` 在独立透明画布上绘制子层，再统一应用 0 到 1 的不透明度。每层嵌套增加一幅画布。可经 `png::rasterize` 嵌入 SVG 与 PDF，组内内容随之栅格化 |

图稿中的 `spline` 用 `via="hobby"` 选择插值，用 `via="circle"` 等选择三点构造。
`paths(merge=true)` 拼接开放子路径。保留矢量内容时可用 `group(opacity=0.5)` 或 `Item::Opacity`。
图稿中分层与排序的区别见[层内的绘制顺序](04-ink.md#层内的绘制顺序)。

## 位图与分页

`png::Raster::from_rgba(bounds, width, height, rgba)` 接收从上到下排列的 RGBA8 行，保留原始行列数。分类热图默认用最近邻。连续色带可调用 `.interpolate(true)`，PNG 使用双线性采样，SVG 从 pixelated 改为 auto，PDF 为图像和透明蒙版设置 Interpolate。查看器可自行决定最终显示方式。

`.place(degrees, flip_x, flip_y, clip)` 替换上一次放置参数。先沿指定方向翻转，再绕图像中心逆时针旋转，最后按页面坐标的矩形裁切。图像不会扩大画框。PNG 使用 `png::Layer::Image(&image)`，印刷 SVG 和 PDF 沿用顶层图元下标插入位图。把轴和标签放在图像之后，裁切不影响它们。可运行 `cargo test --test raster_output` 验证。

`svg::to_print_svg_with_subsets` 同时嵌入 PNG 和文字所需字形。Firefox 实测两种采样下的 Heatmap 标签均可选中，宽度与完整嵌入字体相差不到 0.00001 像素。Poppler 检查两份 PDF，原图均保留 2 列 1 行，插值标志分别为 yes 和 no。

用 `pdf::to_pdf_pages(&[&first, &second])` 按输入顺序合并图稿。页面尺寸与共享字形见[页面与局部位图](../spec/output.md#页面与局部位图)。

逐页插入位图或设置替代文字时，用 `pdf::to_pdf_document`。下面的例子在第二页的第一个图元之前插入位图，标题用于整份文档。

```rust
use helixlang::pdf::{PdfMetadata, PdfPage, to_pdf_document};

let images = [(0, &heatmap)];
let mut pages = [PdfPage::new(&first), PdfPage::new(&second)];
pages[0].alt = Some("Cover");
pages[1].alt = Some("Heatmap");
pages[1].images = &images;
let metadata = PdfMetadata { title: Some("Data"), ..Default::default() };
let bytes = to_pdf_document(&pages, metadata)?;
```

`images` 字段需要默认启用的 `png` 特性。下标等于本页图元数时，位图放在最后，超过图元数时报错。
设置了 `alt` 的页面在文档结构树中各占一个 Figure，按页序排列。省略 `alt` 时该页仍会输出，空字符串或纯空白会报错。
可运行 `cargo test --test pdf_pages` 核对跨页字体、位图和替代文字。

### 与 tikzDevice 核对位图

核对 R 图形设备时，参考 [tikzDevice](https://github.com/daqana/tikzDevice) 0.12.6（`c7a370e`）
的 `src/tikzDevice.c` 第 412–420、481–519 行。按回调检查路径、裁切、度量、位图和换页。
R 的设备管理、TeX 编译和交互回调留在参考实现中。

- 路径保留各子路径的边界与填充规则。传入 R 的线型和 `lwdUnit` 时，由调用方换算为线型和逻辑像素。
- `clip` 替换矩形窗口。HXS 的嵌套裁切取交集，改用另一个窗口时写两个并列裁切组。
- `metricInfo` 和 `strWidth` 对应字体度量，HelixLang 直接读取字体文件。
- `newPage` 换页后，`onefile` 决定各页是否共用一个 TeX 文件。HelixLang 用 `PdfPage` 逐页组织图稿。

只查回调名容易误判。第 1734–1750 行的图案、裁切路径和蒙版回调返回空值或执行空操作。
第 500 行的注释把位图也列作空实现，但 `TikZ_Raster` 第 1590–1667 行按宽高的符号翻转行列，
调用 R 写出 PNG，再把旋转角和插值选项传给 PGF。

在临时目录运行以下 R 脚本。第二次调用交换左右边界，再旋转 12°。

```r
options(tikzLatex=Sys.which("tectonic"))
library(tikzDevice)
tikz("probe.tex", width=3, height=2, bareBones=TRUE)
par(mar=rep(0,4))
plot.new()
plot.window(c(0,1),c(0,1))
rect(.1,.1,.9,.9,col="#ff000080")
img=as.raster(matrix(c("red","green","blue","black"),2))
rasterImage(img,.1,.2,.4,.7,interpolate=FALSE)
rasterImage(img,.9,.2,.6,.7,angle=12,interpolate=TRUE)
dev.off()
```

用 `article` 文档加载 `tikz`，在 `tikzpicture[x=1pt,y=1pt]` 中写 `\input{probe.tex}`。
片段中的角度分别为 0° 和 12°，插值分别为 `false` 和 `true`。用 Tectonic 0.16.9 编译后，
`pdfimages -list` 列出两张 2 × 2 彩图及各自的灰度软蒙版，两张彩图的 `interp` 都为 `no`。

同样检查 `tests/testthat/standard_graphs/` 下的样图，只统计彩图。
`base_raster.pdf` 的 6 × 4 图像有 `yes` 也有 `no`，`base_raster_noresample.pdf` 的 3 × 3 图像为 `yes`。
两份 87 × 61 的样例中，`raster_reflection.pdf` 为 `no`，`grid_raster.pdf` 为 `yes`。
复核插值时应分别查看源选项、PDF 图像对象和实际显示。
这个实验没有调用 TeX 文字度量。运行 HelixLang 的[位图测试](../../tests/raster_output.rs)无需 R 或 TeX。

## 直接绘制外部树

[图稿中的树](../spec/trees.md)从 Newick 文本读入。`tree::draw_indexed` 从根 ID 开始，按调用方给出的子节点顺序遍历。回调借出标签和子节点切片，入枝长度用 `f64`。以 necom 的 `Tree` 为例，已有根节点 `root` 和绘图选项 `options` 时可这样调用。

```rust
let items = helixlang::tree::draw_indexed(root, |id| {
    let n = tree.node(id)?;
    Some((n.name().unwrap_or(""), n.length().unwrap_or(1.0), n.children()))
}, &options)?;
```

示例将缺失枝长按 1 处理。根枝长不参与计算。找不到节点、重复访问同一 ID、非根枝长为负或非有限、累计距离溢出时返回错误。标签允许重复。布局会复制标签、记录子节点下标并用集合检查 ID，无需序列化或构造第二棵 Newick 树。常数时间查询时，遍历的预期时间和额外空间随节点数和标签总长度线性增长。

### 两个解析器的边界

necom（`af229fe`）的 `phylo/parser.rs` 先构造递归中间树，再写入按 NodeId 索引的节点表，使用 64 MiB 线程栈，嵌套上限为 4096。HelixLang 的 `src/data/newick.rs` 用显式栈读取单棵树，跳过方括号注释。保留这个独立入口供 .hxs 和 WASM 使用。NHX 的解释留给调用方，暂缓抽取公共 crate。若要共享解析代码，先对齐注释保留、缺失枝长和多树输入语义。

本机 release 构建下，每种树各一万叶，不写枝长。各进程读入字符串后单次计时，峰值为整个进程的 RSS，单位 KiB。两者保存的字段不同，数值只供定位瓶颈。

| 树形 | necom 解析 / 峰值 | HelixLang 解析 / 峰值 |
| --- | --- | --- |
| 平衡 | 7.01 ms / 9272 | 1.60 ms / 5552 |
| 星状 | 2.61 ms / 5040 | 0.70 ms / 3760 |
| 梳状 | 超出嵌套限制 | 1.37 ms / 5556 |

以 necom 的 NodeId 直接绘制前两组，分别有 39997 和 20001 个图元，逐项对照 HelixLang 从同一字符串生成的图元，调试输出一致。仓库内用 `cargo test --test tree indexed_tree_matches_newick` 核对三种布局与错误输入，无需安装 necom。

## 多系列点线图

`chart::Chart` 借用数据和标签。横纵坐标范围须有限且递增，点须在范围内。图例按系列输入顺序排列，每项由标记和名称组成，六种颜色循环使用。连线依次经过输入点。

```rust
use helixlang::chart::{Chart, Series};

let data = [(0., 1.), (1., 3.), (2., 2.)];
let chart = Chart {
    series: &[Series { label: "samples", points: &data, marker: 'o', connect: true }],
    x: [0., 2.],
    y: [0., 4.],
    titles: ["time", "value"],
};
let figure = chart.figure(320., 180.).unwrap();
let svg = helixlang::svg::to_svg(&figure);
let preview = chart.terminal(&Default::default()).unwrap();
```

宽和高以逻辑像素计，只包含绘图区。刻度标签、标题和图例会扩大成图边界。同一份 Figure 可交给 PDF 和 PNG 写出端。终端直接读取点列，标记须占一列。终端和 PNG 入口需要默认启用的 `png` 特性。

两种布局都保留范围端点，内部刻度沿用 [HXS 的步长选择规则](../spec/charts.md#范围与刻度)。标签按字体宽度或终端列宽分别避让。HXS 仍可单独指定步长和次刻度。跨后端核对见 `tests/chart_api.rs`。

借用点列省去了复制输入的开销。`Chart::figure` 仍为每个标记建立文字图元。
[计时程序](../../examples/expr_cost.rs)在 320 × 180 的绘图区画一百万个点，关闭连线，
生成 1,000,026 个图元。按[闭包计时的环境](23-hxs-expressions.md#解析求值和出图)运行
`/usr/bin/time -f '%M' target/release/examples/expr_cost` 五次，取中位数。
构造图元用时 554.83 毫秒，未计 SVG 写出。整个进程的峰值常驻内存为 998,164 KiB。
只需位图时，还可对照[批量绘制散点](16-png.md#密集数据图层)的测量。
