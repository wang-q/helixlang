# 图形输出核对

## 同一份图稿的跨格式核对

`cargo test --example grouped` 用同一张表比较图稿和 Rust 直接生成的图元，
逐字节核对 SVG 和 PNG，并检查 PDF 能否写出。关闭默认特性时跳过 PNG。
`cargo run --example hybrid` 生成同一份数据的矢量图和混合图，见[印刷尺寸](../design/16-png.md#局部栅格化与印刷尺寸)。

沿用[专题测试](../../tests/topics.rs)的图稿与变量，调用 `compile_with` 得到 `Figure`。
普通 SVG 逐字节比对。另用 `png::to_png`（倍率 1）、`pdf::to_pdf` 和开启文字轮廓的
`svg::to_svg_with_options` 写出同一份图，按图稿核对三个入口的报错。

图元位置和次序见[几何回归测试](../../tests/audit_regressions.rs)，
渐变、透明度、裁切和文字范围另做[跨格式像素检查](../design/16-png.md#跨格式像素检查)。

混合 PDF 的[热图测试](../../tests/hybrid.rs)还检查同一份文件能同时保留位图、文档标题、
整图替代文字与字符映射。调用入口见[位图与分页](../INTEGRATIONS.md#位图与分页)。

[位图测试](../../tests/raster_output.rs)另查翻转、插值和裁切。
`svg::to_print_svg_with_subsets` 同时嵌入 PNG 和文字所需字形。Firefox 实测两种采样下的 Heatmap 标签均可选中，宽度与完整嵌入字体相差不到 0.00001 像素。Poppler 检查两份 PDF，原图均保留 2 列 1 行，插值标志分别为 yes 和 no。

## 与 tikzDevice 核对位图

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
