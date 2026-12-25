# 集成配方

Rust 调用方可以[编译图稿](#rust-调用入口)，也可以[直接生成图元](#rust-调用方直接生成图元)。
已有数据时可直接传入[树节点](#直接绘制外部树)、[点列](#多系列点线图)和[位图](#位图与分页)。
用命令行生成文档插图见 [Pandoc](#pandoc-html)、[Quarto](#quarto-html) 和 [GitHub Actions](#github-actions-批量生成)。

## Rust 调用入口

- 已有 `.hxs` 字符串时，用 `compile` 得到 `Figure`。传入变量用 `compile_with`，
  同时指定字体用 `compile_with_font`。还要取得[程序返回值](spec/programs.md#取得结果)时用 `execute` 一组接口。
- 图元已排好位置时，用 `figure_of` 计算画框。调用方自行设置 `Style`，
  语言层的阴影、锯齿与虚线空档调整只在编译图稿时展开。
- 将同一份 `Figure` 传给 `svg::to_svg` 或 `pdf::to_pdf`。
  需要实际字形的写出端遇到[缺字](spec/output.md#字体与缺字)会报错。
  用 `Font::from_bytes` 读入含这些字的字体后，须用同一份字体重新排版。
  PNG、终端预览和局部位图需要 `png` 特性，默认构建已启用。

优先用构造函数创建图元。改变 `Figure.items` 后，需重新计算 `Figure.bounds` 或保留调用方指定的固定画框。
公开接口与版本规则见[接口约定](COMPATIBILITY.md)。

## Rust 调用方直接生成图元

[分组图样例](../examples/grouped.rs)只使用公开接口。它读取[同一张表](topics/groups.tsv)，
在两个绘图区分别绘制平均 GC 含量和窗口数。运行以下命令可以生成 SVG 并与[专题图稿](topics/groups.md)比较。

```console
$ cargo run --quiet --no-default-features --example grouped > grouped.svg
$ cargo test --no-default-features --example grouped
```

使用 `compile_with` 时，`chart` 计算数据到坐标的映射，排列刻度和图例。直接生成 `Item` 时，
调用方决定这些位置，并显式指定描边颜色和线宽。`Style::default()` 的描边和填充都为空。
样例把标签中心的纵坐标减去 `字号 × Font::half()` 得到基线，横轴标题则直接给出基线。

按绘制顺序将图元传给 `figure_of`，即可沿用编译器的画框计算。使用自定义字体时改用
`figure_of_with`，排版时也要使用同一份字体。样例中的背景矩形将两幅图的总范围定为
542 × 358 个逻辑像素。测试比较两种方式的画框尺寸和完整 SVG 字节，并检查直接生成的图元能否写出 PDF。

### 绘制前测量标签与面板

`bounds_of(&items, &font)` 接受已排版的图元切片，返回逻辑像素坐标下的轴对齐包围盒。
例如先用 `compile_with_font` 排好一个两行图例，再把 `&legend.items` 和 `&legend.font` 传给
`bounds_of`，即可在组合整张图前确定留白。只量其中一行时，传入该行各段对应的切片。
`Item::Text` 与 `Item::Math` 的 `pos` 保存各段的基线锚点。旋转时还需结合 `rotate` 和字盒中心定位。

没有图元贡献范围时返回 `None`。行间的空行影响后续基线位置。缺字时预量沿用字体的估宽规则，
需要嵌入字体的写出端仍会检查字符覆盖。包围盒计入描边和箭头，忽略整幅图的 `bbox` 与 `trim`。

并排绘制两个面板时，每个 `Item::Clip` 只放本面板的数据图元，轴标题和共用图例放在两个容器之外。
裁切容器按裁切区域的几何范围计算，即使数据只覆盖其中一部分也保留整个面板。

### 构造路径和安排图层

[几何接口](../tests/construction.rs)使用逻辑像素。构造出的 `Subpath` 可以直接放入 `Item::Path`。

- `geom::circle_through` 从三点求圆心与半径，共线时报错。`geom::arc_through` 在第二点分段。
  `geom::bezier_through` 用两段弦长之比确定中间点的参数。
- `geom::hobby` 用单位张力和单位端点卷曲度插值，闭合时不重复首点。
  `geom::polygon` 和 `geom::star` 从给定角度逆时针排点，角度用度，星形另给内半径。
  `geom::merge_path` 用直线接起开放子路径，最后可选择闭合。
- `geom::viewport` 从数据范围和画框求出六个仿射系数，`geom::transform_path` 同时变换端点与控制点，
  描边宽度不变。`geom::project_plane` 用投影后的原点和两个基向量作正交投影。
  透视与遮挡由图稿的 [`project`](spec/projection.md) 处理。
- `geom::layered_figure` 以有符号整数为深度，按从小到大的顺序排图元。
  相同深度按原顺序合并为一层，使用内置字体。图稿内的排序见[图层内的次序](spec/painting.md#图层内的次序)。
  要合成一组矢量图元再调整不透明度，用 `Item::Opacity`。

## 直接绘制外部树

[图稿中的树](spec/trees.md)从 Newick 文本读入。已有树的调用方可以使用 `tree::draw_indexed`，
从根 ID 开始，按给定的子节点顺序遍历。回调借出标签和子节点切片，入枝长度用 `f64`。
下例中 `tree` 是 necom 的 `Tree`，`root` 是根 ID，`options` 是 `helixlang::tree::Options`。

```rust
let items = helixlang::tree::draw_indexed(root, |id| {
    let n = tree.node(id)?;
    Some((n.name().unwrap_or(""), n.length().unwrap_or(1.0), n.children()))
}, &options)?;
```

示例将缺失枝长按 1 处理，根枝长不参与计算。找不到节点、重复访问同一 ID、非根枝长为负或非有限、
累计距离溢出时返回错误。标签允许重复。布局复制标签、记录子节点下标并用集合检查 ID，无需重新构造 Newick。
常数时间查询时，遍历的预期时间和额外空间随节点数和标签总长度线性增长。
[外部树核对](maintenance/hosts.md#外部树与-newick)比较两种输入生成的图元。

## 多系列点线图

`chart::Chart` 借用点列和标签。横纵坐标范围须有限且递增，点须在范围内。
连线依次经过输入点，图例按系列输入顺序排列，各系列循环使用六种颜色。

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

320 和 180 是绘图区的宽高，单位为逻辑像素。刻度标签、标题和图例会扩大画框。
`terminal` 直接读取点列，标记须占一列。两种布局都保留范围端点，
内部刻度沿用[图表的步长选择规则](spec/charts.md#范围与刻度)，分别按字体宽度和终端列宽避让。
[点线图测试](../tests/chart_api.rs)核对两种布局。
`figure` 为每个标记建立文字图元，内存用量见[百万点实测](maintenance/hosts.md#百万点的图元构造)。

## 位图与分页

`png::Raster::from_rgba(bounds, width, height, rgba)` 接收从上到下排列的 RGBA8 行，保留原始行列数。
分类热图默认用最近邻采样。连续色带可调用 `.interpolate(true)`，PNG 使用双线性采样，
SVG 从 `pixelated` 改为 `auto`，PDF 为图像和透明蒙版设置 `Interpolate`。
[插值核对](maintenance/rendering.md#与-tikzdevice-核对位图)分别检查导出文件和查看器的显示结果。

`.place(degrees, flip_x, flip_y, clip)` 替换上一次放置参数。先沿指定方向翻转，
再绕图像中心逆时针旋转，最后按页面坐标的矩形裁切。PNG 用 `png::Layer::Image(&image)` 放置位图。
`svg::to_print_svg` 和 `pdf::to_pdf_with_rasters` 按[顶层图元下标](spec/output.md#页面与局部位图)插入位图。
把轴和标签放在图像之后，裁切不影响它们。`svg::to_print_svg_with_subsets` 可同时嵌入 PNG 和文字所需字形。

用 `pdf::to_pdf_pages(&[&first, &second])` 按输入顺序合并两份 `Figure`。逐页插入位图或指定替代文字时，
用 `pdf::to_pdf_document`。下例把 `png::Raster` 类型的 `heatmap` 放在第二页的第一个图元之前，
标题用于整份文档。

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

`images` 字段需要 `png` 特性。两页的替代文字分别为 Cover 和 Heatmap。
单页带位图的文档也可用 `pdf::to_pdf_with_rasters_and_metadata`。
[分页测试](../tests/pdf_pages.rs)核对跨页字体、位图和替代文字。

## Pandoc HTML

让 Markdown 和生成的 SVG 放在同一目录。`report/index.md`：

```markdown
# Report

![Tree diagram](tree.svg)
```

生成图和 HTML：

```console
$ mkdir -p report
$ hxs figures/tree.hxs -o report/tree.svg
$ pandoc --standalone report/index.md -o report/index.html
```

`report/index.html` 与 `tree.svg` 相邻，图片链接可直接打开。需要 PDF 文件时，可由 `hxs` 直接写出：

```console
$ hxs figures/tree.hxs --pdf -o report/tree.pdf
```

## Quarto HTML

在 `report.qmd` 中引用输出目录里的 SVG：

```markdown
---
title: "Report"
format: html
---

![Tree diagram](report-assets/tree.svg)
```

先生成资源，再运行 Quarto：

```console
$ mkdir -p report-assets
$ hxs figures/tree.hxs -o report-assets/tree.svg
$ quarto render report.qmd
```

`.qmd` 里的相对路径按项目根目录解析。

## GitHub Actions 批量生成

工作流要使用能读懂图稿语法的编译器。0.3.x 的发布包无法编译使用 `as` 绑定的图稿。
下面的 `.github/workflows/render-figures.yml` 适用于包含 HelixLang 源码和图稿、通过 crates.io 引入 HelixExpr 的检出目录。
当前开发分支使用[同级仓库](design/23-hxs-expressions.md#依赖与发行)，构建前还需在运行器上提供 `../helixexpr`。
它按当前提交的锁文件编译 `hxs`，再分别处理普通图稿和带 TSV 的图稿。

```yaml
name: Render figures

on:
  push:
  pull_request:
  workflow_dispatch:

permissions:
  contents: read

jobs:
  render:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v7
      - uses: actions-rust-lang/setup-rust-toolchain@v2
      - name: Build hxs
        run: |
          cargo build --locked --release -p helixlang --bin hxs
          echo "$GITHUB_WORKSPACE/target/release" >> "$GITHUB_PATH"

      - name: Compile figures
        run: |
          hxs figures/tree.hxs figures/primer.hxs -o out/figures
          hxs figures/coverage.hxs --data figures/coverage.tsv -o out/figures

      - uses: actions/upload-artifact@v7
        with:
          name: figures
          path: out/figures/*.svg
```

只存图稿的仓库可以在安装步骤中使用与图稿版本匹配的预编译程序。
输入路径和 `--data` 表名沿用本地 `hxs` 的规则。任意一幅图编译失败时，命令以非零状态退出。
GitHub artifact 用于下载构建结果，不会自动提交或发布到站点。
