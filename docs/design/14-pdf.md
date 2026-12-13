# PDF 写出端

2026-12-13 定的。代码还没有写，这一篇只回答三件事：要写多少、IR 里的东西各映射成什么、
哪些画不出来。触发条件是 `helixplay` 的 `docs/SPLIT.md` S4。

## 现在的位置

`svg.rs` 是唯一的写出端：`svg::to_svg(&Figure) -> String`（`src/svg.rs:44`），
`svg::to_html(&Figure, title)`（`src/svg.rs:73`）是同一份 IR 换一层壳。CLI 按后缀认格式，
只有 `.svg` 与 `.html`（`src/bin/hxs.rs:69`）。

`docs/HELIXLANG.md` 现在写 PDF 从写出的 SVG 转（`:2631-2632`、`:2840-2841`），那是工具链
`tools/svg2pdf.py` 的做法。crate 里加 PDF 之后这三处要改成"直接读 IR"。

## 读什么，写成什么

输入只有 `&Figure`：`items`、`bounds`、`font`（`src/ir.rs:1733`、`:1768`）。不读 AST，不读
SVG，也不碰 `parse` 与 `compile`。新文件 `src/pdf.rs`，导出
`pub fn to_pdf(fig: &Figure) -> Result<Vec<u8>, String>`。返回字节而不是字符串，因为内容流是
二进制。失败的 `String` 是中文，和 `compile` 的报错同一副口径。

页面只有一页。`MediaBox` 就是 `bounds`：宽高乘一个系数，见下一节。

## 页面与坐标

IR 的 y 向上，PDF 的用户空间也向上，原点在左下。写 SVG 时要给每个 y 加负号（`src/svg.rs:396`），
写 PDF 不用；把原点平移到 `bounds.min` 即可。

一个逻辑单位是六十分之一厘米（`src/units.rs:1-9`），PDF 的点是七十二分之一英寸，所以整页乘
`28.3465 / 60 = 0.472441`。有了这层变换，`bounds` 换成厘米正好，字号、线宽、虚线都跟着缩，
不必各自换算一次。变换写成内容流开头的 `cm`：`s 0 0 s -minx*s -miny*s cm`。

文件结构是 Catalog、Pages、Page、Contents、字体、ExtGState、Pattern、Shading 几类对象，
xref 手写；对象号与偏移量要两遍才写得出来。内容流不压缩：Flate 要新依赖，而不压缩换来逐字节
稳定的输出，`tests/golden/*.pdf` 才能直接比。时间戳与随机 ID 都不写。

## 文字

四路字体：

| IR | 字体 |
| --- | --- |
| `Face::Ui`、正体 | `Figure.font` 的那份字节 |
| `Face::Ui`、粗体或斜体 | 内置的 NotoSansSC-ascii-bold 与 Arimo-ascii-italic 三份 |
| `Face::Serif` | 内置的 NotoSerifSC-ascii 与 Tinos-ascii-italic 四份 |
| `Face::Mono` | base-14 Courier，不嵌 |

Mono 可以不嵌，是因为 `Face::Mono` 的步长是 0.600 em（`src/font.rs:484`），PDF 的 Courier 是
600/1000，同一串字在两边的行宽相同。代价是 Courier 只覆盖 Latin，等宽段里的汉字要报错。

嵌入用 Type0 + CIDFontType2 + Identity-H，`CIDToGIDMap` 用 Identity，字形的编号就是 CID。
`FontDescriptor` 的 Ascent 与 Descent 取 `Font` 的两个数（`src/font.rs:278`）；BBox 在 `head`
表里，`font.rs` 还没开这个口，要补一个。不做子集化，
整份嵌：内置的 ASCII 子集十二到一百五十八 KB，`helixplay` 的中文子集五百五十五 KB；一份图
通常只用两三份。

PDF 要一张字形到码位的表才能选中与搜索（ToUnicode CMap）。`font.rs` 现在只有正向
（字符查字形），没有反向；在 `pdf.rs` 里用 ttf-parser 遍历 cmap 的 format 4 与 12 建表，
BMP 之外的汉字走 format 12。`font.rs` 还要开一个 `pub(crate)` 的字节访问口，现在
`bytes` 是私有字段。

缺字要报错，不按 1em 估宽画空白。`Face::Ui` 用 `Font::measured`（`src/font.rs:252`）判，
Serif 用内置字体的同一个函数判，Mono 判 ASCII。报错带上是哪个字、哪个 face 与 cut。

`pos` 是基线起点：写 SVG 时 `y` 取 `-pos.y`，锚点交给 `text-anchor`（`src/svg.rs:396`）。
PDF 里用 `Tm` 放基线，锚点换算复用 `span`（`src/svg.rs:922`）。

`text_length` 在 PDF 里没有对应属性。先按 `Face::width` 算自然宽，再按差值与字数给 `Tc`
（每个字后加同一段间距）。这样一行里第二种颜色不会压进第一段，字形本身也不被拉宽，与 SVG 的
`lengthAdjust="spacing"` 一致。

旋转绕盒子中线，枢轴与 SVG 相同：横坐标取两端的中点，纵坐标是基线加半个行高
（`src/svg.rs:353-364`），用 `Tm` 的六个数写。

公式不必另做：`Item::Math` 的 `parts` 已经是矢量路径（`src/ir.rs:1518`），按普通路径写出，
不嵌字体，也不经过 TeX。`size <= 0` 的 `text` 不画，与 `src/svg.rs:339` 一致。

## 填充、描边、裁剪

| IR | PDF |
| --- | --- |
| `Paint::Solid` | `rg` / `RG`；透明度进 ExtGState 的 `ca` / `CA` |
| `Paint::Shade` | shading type 2（axial），两段 Function 2；`Coords` 由 `shade_line(angle)` 换到盒子的四个角 |
| `Paint::Radial` | type 3（两个同心圆）；非正方的盒子用 shading 字典的 `/Matrix` 拉成椭圆 |
| `Paint::Ball` | 第二步：type 3 加偏心内圆，五段 stop 写成 stitching function |
| `Paint::Pattern` | PatternType 1（tiling）；tile 的内容与尺寸照 `pattern_def`（`src/svg.rs:955-1134`）搬，坐标不翻 y |
| `Paint::Fade` | ExtGState 的 `/SMask`，灰度 Form 里放 axial 或 radial shading，`/S /Luminosity` |
| `Item::Clip` | `W n`；`evenodd` 的填充规则用 `W* n` |

`Rgba` 的 a 小于 1 时不止 Solid 一列：Solid 用 ExtGState 的 `ca` / `CA`，Shade、Radial、
Pattern 与 Fade 的不透明度要另立一张灰度 SMask，与 Fade 那一行走同一条路。

描边照 `svg.rs` 的次序写：`w`、`J`、`j`、`M`、`d`（虚线相位放进 `d` 的第二个数组）。双线
（`Style::double` 与 `core`）是两遍描边，第一遍宽 `2 × width + core`，第二遍宽 `core`，与
`src/svg.rs` 的写法一致。填充规则是 `f` 与 `f*`。影子不用另做：`Style::shadow` 在 IR 里已经
是"同一路径放大后垫底的 `Fade`"。

## 分两步，先做什么

第一步是 0.2.0 的 MVP：路径、文字、公式、Clip、Solid、Shade、Radial、虚线、双线与透明度；
Mono 走 Courier；ToUnicode 与缺字报错都进这一步，没有 ToUnicode 的 PDF 选中出来是字形编号；
`hxs -o x.pdf` 按后缀认 PDF。`helixplay` 的 51 屏能先出来。

第二步补 Ball、Pattern、Fade，以及跨后端的一致性测试。

一致性测试不逐像素。同一份 `.hxs` 出 SVG 与 PDF，读回 PDF 的内容流，比记号的条数、位置、
颜色与字串（S4 的口径），再加一条"画不出来的东西返回 `Err`"。金样放 `tests/golden/*.pdf`，
因为输出不压缩、不写时间戳，可以逐字节比。

版本按 minor 走 0.2.0：新增模块与 CLI 后缀，不动 `Figure` 与 `Item`，对已有的调用方是加号。

## 还没定的

- 子集化。整份嵌入现在够用：内置那份十二到一百五十八 KB，`helixplay` 的中文子集五百五十五 KB。
  真要缩，得自己重排 `loca` 与 `glyf`，那是另一个工程。
- 中文的粗体与衬线。内置的只有 ASCII，`Figure.font` 只有一份；要支持得给 `Figure` 加字体表，
  那是 IR 变更，等有真实用例。
- Mono 段里的非 Latin 字：报错，还是退回 `Figure.font`。TikZ 的 `\ttfamily` 遇中文会落到
  CJK fallback，这里先按报错定。
- Pattern 的 tile 尺寸照 `pgflibrarypatterns.code.tex` 的毫米数原样搬，还是按 IR 的盒子缩放。
