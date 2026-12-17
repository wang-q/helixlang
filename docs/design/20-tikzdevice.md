# tikzDevice 与 HelixLang 输出能力核对

基线为 HelixLang `fd3fe84` 和本地 `ref/tikzDevice` 0.12.6（`c7a370e`）。按独立绘图库已经算好图元位置、需要交给写出端的操作核对。R 图形设备、统计变换和 TeX 文档生成保持在项目范围之外。

下文保留审计时的状态。后续实现和实测见[位图与分页](17-library.md#位图与分页)。

## 设备回调

参考 `src/tikzDevice.c` 第 412–420、481–519 行。下表区分已实现的回调和只登记了名字的回调。测试文件名相对于 HelixLang 的 `tests/`。

| 设备职责 | 对应能力与边界 | 核对入口 |
| --- | --- | --- |
| size、newPage、close | Figure 保存画框和图元。每毫米 6 个逻辑像素，印刷 SVG 和 PDF 按物理尺寸输出。透明底可叠加背景矩形。CLI 可批量分文件，单份 PDF 只有一页。tikzDevice 的 onefile 合并的是 TeX 输出 | frame.rs、cli.rs、hybrid.rs |
| line、polyline、polygon、circle、rect | 开闭路径、圆、矩形、描边和填充独立着色。支持端帽、接合、斜接限制、虚线与相位。R 线型编码和 lwdUnit 需调用方换算 | path_options.rs、dash_expand.rs、ink.rs |
| path | 复合路径保留各子路径，nonzero 和 evenodd 均可用。绘制带孔区域时保留子路径，merge 会补线 | paths_stmt.rs、boolean.rs |
| clip | 参考设备替换矩形窗口。HelixLang 的连续整页裁切取交集，换窗口用并列裁切组。顶层混合位图不能直接插进裁切组 | clip.rs、page_clip.rs、figure_layout.rs |
| metricInfo、strWidth | Font 可查字宽、上伸、下伸、字形覆盖，Face 可按字重和斜体量宽。字体行高与单字实际墨迹边界有区别。无通用复杂文字整形 | metrics.rs、text_height.rs、word_ink.rs |
| text | 支持旋转、基线、左右和居中对齐、多行、公式。普通 SVG 可由查看器替换字体，印刷 SVG 插入位图时固定使用系统字体模式 | rotate.rs、wrap.rs、math.rs、embed.rs |
| raster | 支持 RGBA、透明蒙版、缩放、顶层顺序与局部栅格化。位图按轴对齐的正尺寸矩形放置，缺少独立旋转、反射和插值选择 | png.rs、hybrid.rs |
| cap、locator、activate、deactivate、mode | 参考端声明不支持捕获和交互定位。HelixLang 可从 Figure 输出 PNG，无交互设备生命周期 | png.rs |
| setPattern、setClipPath、setMask 及 release | 参考端第 1734–1750 行返回空值或空操作。HelixLang 已有图案、路径裁切、渐隐及独立透明组，不等于任意外部蒙版 | pattern.rs、fading.rs、opacity.rs |

## R 层的 18 个导出名

按 `NAMESPACE` 分组，入口细节见 `R/tikz.R`、`R/latexStrWidth.R`、`R/cacheMetrics.R` 和 `R/tikzAnnotate.R`。

- `tikz`、`setTikzDefaults`、`tikzCompilerInfo`、`tikzTest` 管理设备、默认值和 TeX 环境。HelixLang 用 CLI、Rust 返回值和构建测试。导言、包列表、页脚、控制台 TeX 输出、独立颜色文件和编译器选择无需移植。
- `getLatexCharMetrics`、`getLatexStrWidth`、`anyMultibyteUTF8Characters`、`sanitizeTexString` 服务于 TeX 度量和输入。HelixLang 直接读字体，字符串按输出格式转义。无需维护外部 TeX 度量缓存。
- `gridToDevice`、`grid.tikzCoord`、`tikzCoord`、`tikzCoordGrob` 对应坐标转换与命名点。可用 viewport、路径锚点和组变换。没有 R grid 的当前设备上下文。
- `grid.tikzNode`、`tikzNode`、`tikzNodeGrob`、`grid.tikzAnnotate`、`tikzAnnotate`、`tikzAnnotateGrob` 对应节点与附加标注。可用文字、公式、引脚、图块和浮动组。任意 TeX 注入及延迟刷新不适用。

## 位图实测

第 1540 行附近的旧注释称位图尚未实现。实际第 1590–1667 行重排行列、调用 R 写 PNG，并向 PGF 传递角度与插值选项。
用 Poppler 的 `pdfimages -list` 查看 `tests/testthat/standard_graphs/` 的现成样图。只统计彩色图像，排除 smask。

| 样图 | 观察结果 |
| --- | --- |
| base_raster.pdf | 6 × 4 图像中同时出现 yes 和 no |
| base_raster_noresample.pdf | 3 × 3，yes |
| raster_reflection.pdf | 87 × 61，前两幅均为 no |
| grid_raster.pdf | 87 × 61，yes |

本机 R 包为 0.12.6。以下脚本在临时目录运行，生成两个 PNG 和一份 TikZ 片段。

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

用 article 加载 tikz，在 `tikzpicture[x=1pt,y=1pt]` 环境中输入 `probe.tex`，以 Tectonic 0.16.9 编译主文件。
片段写出 0 度和 12 度，插值分别为 false 和 true。生成的 PDF 含两张 2 × 2 彩图和两张透明蒙版，两张彩图的 interp 均为 no。
因此验收需分别检查源选项、PDF 对象和实际显示。此实验没有调用 TeX 文字度量，不能推断 Tectonic 可直接替代该包全部编译器调用，也没有重跑全部 R 样图。

## 对独立绘图库的影响

`src/render/png/layers.rs` 对原始位图采用最近邻采样。`svg::to_print_svg` 使用系统字体模式并写入内嵌 PNG，未指定 image-rendering。`pdf::to_pdf_with_rasters_and_metadata` 可同时写标题与替代文字。三者的查看器缩放效果不能由原始像素一致推断。

优先核对分类热图的锐利边界、混合 SVG 字体可移植性和位图裁切。旋转与翻转按实际图稿需求安排。多页输出沿用[现有计划](../PLAN.md)，不引入运行时 R 或 TeX 依赖。
