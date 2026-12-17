# 14 · PDF 写出端

`tools/svg2pdf.py` 把 `hxs` 写出的 SVG 交给浏览器印成一页，`--engine krilla` 换 `tools/svg-pdf`；
两条都读 SVG，分别由浏览器与 krilla 排版写出。`helixplay` 的
`docs/SPLIT.md` 要的是另一条：`hxs` 直接读 IR 写 PDF，字仍是字，书里能选中、能搜索（S4）。
这页记录这条路的设计与当前实现，代码在 `src/render/pdf/`。语法与语义以
[`HELIXLANG.md`](../HELIXLANG.md) 为准；本页只解释 PDF 写出端的实现选择。

## 依赖

`pdf-writer = "0.15"`，typst 写 PDF 对象、流与 xref 的那一层；
`subsetter = { version = "0.2", default-features = false }`，typst 的字体子集器，把页面用到的
字形裁出来。

- `pdf-writer` 的依赖树只有少量基础包；`subsetter` 关掉 `variable-fonts` 后只增加
  `rustc-hash`。`krilla` 还会带入 `skrifa`、`rustybuzz`、`subsetter`、`tiny-skia-path` 与图像
  编解码库，因此只给 SVG 转 PDF 的工具放在独立 crate。
- 字宽已由 `src/text/font.rs` 用 `ttf-parser` 量过，这里不 shaping、不 bidi、不做字宽回退。
  子集器只裁嵌入的那份字节，布局仍用原字体的 advance。
- 输出字节由我们排，金样才能逐字节比。

字体、着色、图案与遮罩因此自己写。`pdf-writer` 不校验间接引用，也不检查必填字段。

`Cargo.toml` 的 `[dependencies]` 使用 `pdf-writer` 与 `subsetter`；`pdf-writer` 不加 feature，
`subsetter` 明确关掉 `variable-fonts`，免得把 `skrifa`、`write-fonts`、`kurbo` 一起拉进来。wasm
目标的体积成了问题再门控。

## 接口

`src/render/pdf/mod.rs` 提供三个写出函数。

```rust
pub fn to_pdf(figure: &Figure) -> Result<Vec<u8>, String>
pub fn to_pdf_with_metadata(figure: &Figure, metadata: PdfMetadata<'_>) -> Result<Vec<u8>, String>
pub fn to_pdf_with_alt(figure: &Figure, metadata: PdfMetadata<'_>, alt: &str) -> Result<Vec<u8>, String>
```

标题、作者、主题属于输出文件。同一张图可以在写出时指定不同的文档信息，IR 保持不变。
`PdfMetadata` 的 `title`、`author`、`subject` 均为 `Option<&str>`。
写出端用 `pdf-writer` 的 `TextStr` 编码提供的字段。三项都为 `None` 时省略 `/Info`，
输出与 `to_pdf` 逐字节相同。

`src/bin/hxs.rs` 的 `--pdf` 与 `-o` 的 `.pdf` 后缀都调用同一个 PDF 写出端；`destination()` 将
`.svg`、`.html`、`.pdf` 视为文件名，其他 `-o` 路径视为目录。

## 页面与坐标

- 一逻辑像素是 1/60 cm（`src/units.rs` 的 `MM = 6`），换成点是 `72 / 2.54 / 60 = 0.472441`。
- `MediaBox [0 0 w h]`，`w`、`h` 是 `bounds` 的宽高乘 0.472441。
- 内容流开头 `q` 加一条 `cm`：`[0.472441 0 0 0.472441 -x0*0.472441 -y0*0.472441]`。之后的路径
  照 IR 的坐标写，纵坐标不取负，PDF 与 IR 都是 y 向上。
- 线宽、虚线、字号在同一条 `cm` 下，不再逐个换算。

## 文件骨架

`Pdf::new()` 建文档，catalog 与 pages 两棵对象树相互引用，每页一个 `Page`，MediaBox 是
`[0 0 w h]` 的矩形，页面内容写进 `Chunk::stream`，`Pdf::finish()` 收 xref 与 trailer。

`pdf-writer` 给每种对象一个 writer：`type0_font`、`cid_font`、`font_descriptor`、`cmap`、
`function_shading`、`exponential_function`、`stitching_function`、`tiling_pattern`、
`form_xobject`、`ext_graphics`、`page` 与 `pages`。内容流是 `Chunk::stream` 写的一串字节，
挂到 `Page::contents`。

内容流不压缩。`pdf-writer` 的说明写着它不替调用方压缩，流按传进去的字节写；要压缩得自己引
`flate2`。不压缩，金样才能逐字节比。

Resources 只写用得上的：`/Font`（每个用到的 face 与 cut 一份）、`/ExtGState`（每个透明度与蒙版的组合一份）、
`/Shading`（每种渐变一份）、`/Pattern`（每种瓦片与墨色一份）、`/XObject`（SMask 的 Form）。

内容算子由 `Content` 生成：`m`/`l`/`c`/`h` 建路径，`f`/`f*`/`S`/`B` 落墨，`q`/`Q` 存栈，
`w`/`J`/`j`/`M`/`d` 写描边，`rg`/`RG` 给颜色，`gs` 取 ExtGState，`W`/`n` 裁剪，`sh` 填渐变，
`/Pattern cs` 与 `scn` 填图案，`BT`/`ET`/`Tf`/`Tm`/`Tj`/`Tc` 写字。

复合路径落笔保留 IR 的子路径边界：每支从自己的 `m` 起笔，只有 `closed` 为真的那支写 `h`，
最后整条路径只落墨一次。弧长与范围仍用展平几何计算，不能拿它代替落笔路径，否则子路径之间
会连出直线，单支收口也会丢失。渐变、图案、蒙版和裁切使用同一套边界读取。

## 字体

| run | 字 |
| --- | --- |
| Ui，`Cut::Plain` | 调用方的 `Figure.font`（`--font`），没给就是 `NotoSansSC-ascii.ttf` |
| Ui，`Cut::Bold` | 同族的 `--bold-font`；没给就用 `NotoSansSC-ascii-bold.ttf` |
| Ui，`Cut::Italic` | 同族的 `--italic-font`；没给就用 `Arimo-ascii-italic.ttf` |
| Ui，`Cut::BoldItalic` | 先 `--italic-font`，没有就 `--bold-font`，都没有才用 `Arimo-ascii-bold-italic.ttf` |

粗体、斜体、粗斜体不再一律是内置：CJK 字族一个文件一个权重，哪一份算“粗”只有调用方知道
（`Font::with_bold` / `with_italic`，命令行是 `--bold-font` / `--italic-font`）。粗斜体没有
第四份文件，回退次序如上；把一份斜体再加粗要另画一套轮廓。

衬线四种仍是 crate 内置：正 `NotoSerifSC-ascii.ttf`，粗 `NotoSerifSC-ascii-bold.ttf`，
斜 `Tinos-ascii-italic.ttf`，粗斜 `Tinos-ascii-bold-italic.ttf`。

Mono 四种不嵌字体，用 PDF 的 base-14 `Courier`。`src/text/font.rs` 中 `Face::MONO_ADVANCE = 0.600`
与 Courier 的 600/1000 相同，换过去宽度不变。

嵌入的三件事：

- 字体对象 `Type0`，`/Encoding /Identity-H`，`/DescendantFonts` 指向 CID 字体。
  TrueType 走 `CIDFontType2` + `FontFile2` + `/CIDToGIDMap /Identity`，CID 就是 GID；
  CFF 走 `CIDFontType0` + `FontFile3`，流里是裸 `CFF ` 表（`/Subtype /CIDFontType0C`），
  不写 `/CIDToGIDMap`，CID 仍是 GID。`FontDescriptor` 写 `Ascent`、`Descent`、`FontBBox`
  与 `Flags`。
- `/W` 列出用到的字的宽度，`adv = Font::advance(ch) * 1000` 四舍五入；`/DW 1000` 兜底。
- `/ToUnicode` 给 `bfchar` 表（`UnicodeCmap`），GID 映回字符，字才能选中与搜索。

写文件前，每个 face 按 `entry.chars` 的旧 GID 建 `GlyphRemapper`，调
`subsetter::subset(font.bytes(), 0, &remapper)`。子集删掉 `cmap`，新 GID 从 1 连续编号；
`Identity-H` 与 `/CIDToGIDMap /Identity` 正好把新 GID 当 CID，`/W` 与 `/ToUnicode` 都按新 GID
写，内容里的 `Tj` 也从 `Entry.cids` 取新 GID。布局、`font_width` 仍用原字体的 advance，不随
子集变。

`subsetter` 能吃 TrueType 与 CFF，按输入决定返回什么：TrueType 回一份子集字体，CFF 回一份
OpenType 容器，里面是要嵌的 `CFF ` 表；写出端从表目录里取出 `CFF ` 再写 `/FontFile3`。
只有带 `glyf` 的 TrueType 与带 `CFF ` 表的 OpenType 能嵌入；CFF2 与其他轮廓格式在 PDF 写出时
报错。它们仍可能通过 `Font::from_bytes` 并用于量字或 SVG。该构造函数仍只取 TTC 的 index 0，
其他 face 不选。

`src/text/font.rs` 已有 `pub(crate) bytes()` 与 `face()`：前者给子集器，后者取轮廓表、`FontBBox`
与字宽。

画字：

```text
BT /F1 <size> Tf 1 0 0 1 <x> <y> Tm <gid…> Tj ET
```

- 锚点：`Anchor::West` 的 `x` 就是 `pos.x`，`Center` 减半个宽，`East` 减整个宽
  （`src/render/svg/mod.rs` 的 `span()`）。
- 颜色用 `rg` 加 `ExtGState` 的 `/ca`；`Text.color` 与 `Rgba.a` 都走这条。
- 旋转绕文字盒子中心，与 `src/render/svg/mod.rs` 的文字 `rotate=` 分支同一个轴。`Tm` 写成
  `T(轴) R(θ) T(-轴) T(x, y)`，
  θ 用 IR 的 `rotate`，PDF 与 IR 同向，不取负。
- `text_length`：PDF 没有 `textLength`，用 `Tc` 补差。`Tc` 对每个字都加一次，摊的是字与字之间的
  空档，所以写 `(目标宽 - 自然宽) / (字数 - 1)`，与 SVG `lengthAdjust="spacing"` 的除数相同；单字
  没有空档，忽略。写完 `Tj` 把 `Tc` 归零。图里排版给出的 `text_length` 就是自然宽，这一项通常是 0；
  它管的是外部 IR 把 `text_length` 设成别的数。多个字符调整字距后，锚点定位与旋转中心都按目标宽度计算。
- 空文字不收集字体；`size <= 0` 的文字与公式也不画、不收集字体或检查缺字（`src/render/svg/mod.rs` 与
  `src/render/pdf/text.rs` 的写出分支）。
- 公式字形的 `size <= 0` 时，PDF 绘制与字体收集都会跳过该字形；收集条件与 `Ctx::math` 的绘制
  条件相同。公式其余部件仍照常写出。

缺字在写流之前查完，`Font::measured(ch)` 为假就报错。Mono 只认 ASCII。
不同字符可以共用一个字形，字符到字形的映射全部保留；`ToUnicode` 为每个字形选一个字符，
有歧义的文字段或数学字形另写 `ActualText`，供复制与搜索使用。

## 填充

每条路径先过 `geom::resolve(item)`：`Seg::Line` 写 `l`，`Seg::Cubic` 写 `c`，`Seg::Arc` 用
`geom::arc_cubics(center, r, from, sweep)` 折成 `c`，`closed` 写 `h`。圆、椭圆、圆角矩形与扇形
都在这条路上，`src/render/pdf/path.rs` 不另写几何。

- `Solid`：`rg` 或 `RG`；alpha 写 `ExtGState` 的 `/ca`、`/CA`。
- `Shade`：轴向着色（Type 2），轴由 box 与 `angle` 定，函数 Type 2（`C0`、`C1`、`N=1`、`/Domain [0 1]`）。
  缺 `/Domain` 时 MuPDF 只给 `C0`，纯色。两端 alpha 不同时颜色仍写 RGB，透明度另做一张灰度
  SMask（见「蒙版」）；两端相同就只写 `/ca`。
- `Radial`：径向着色（Type 3），内圆半径 0，外圆由 `edge` 定。`svg` 的 `r=0.5` 是 box 的一半，
  所以是椭圆：`/Matrix` 试过的几个读者不吃，改用 `sh` 前面多一条 `cm` 把椭圆缩出来。
- `Ball`：同是 Type 3，五个停 0、0.18、0.36、0.5、1，前两站往白里调 85% 与 25%，后三站往黑里
  调 30%、50%、100%（`tikz.code.tex:639-645`）。`svg` 的光在 y 向下的 30% 处，PDF 的 `fy` 写
  0.7。
- `Fade`：平色加一张径向灰 mask。颜色照 `rgba` 的 RGB 写成不透明，mask 在 0 与 0.85 两站取
  `Rgba.a`，到 1 处归零；单位圆用 form 的 `cm` 拉成 box 的椭圆。`shadow` 的影子就是这一种。
- `Pattern`：Tiling Pattern。`/BBox` 与 `/XStep`、`/YStep` 是瓦片的 IR 尺寸，`/Matrix` 写页面那条
  `cm`。pattern space 先经 `/Matrix` 映到默认用户空间，不再乘页面 CTM，所以这一条不能省，也不能
  写成 identity：identity 会让 6.33 IR 的格子变成 6.33pt，正好大一倍。瓦片内容按 `Tile` 的几何
  在 y 向上写，五种各自画：`dots` 四角各一颗 0.5pt 的点，`fivepointed-stars` 按五个角，`bricks`
  五段 0.8pt 的线，`horizontal-lines-light-blue` 的两条带连底色，`crosshatch-dots-light-steel-blue`
  的底色与两对点；后两种自带颜色，`patterncolor` 只给前三种。图案挂在图的原点，不随 `rotate=`
  转，与 SVG 的 `userSpaceOnUse` 同口径。
- `Clip`：`q`、区域路径 `W n`、子项、`Q`。区域是任意 `Item`，按 `Item::Clip` 的顺序递归。
- 其余：`d` 写虚线（数组与 `dashphase`），`J`/`j`/`M` 写端头、折角与 miter，`w` 写线宽，
  `fillrule` 决定 `f` 还是 `f*`。`double` 画两遍：先宽 `2*width + core` 的 border 色，再宽
  `core` 的 `double` 色（`src/render/svg/mod.rs` 的 `put()`）。
- `Style.fading` 是整项外面的遮罩：先 `q`，给这一项戴上 mask，再画，最后 `Q`。刷子（描边与
  箭头）也在里面，才与 `svg` 的 `write_item` 同口径。填充自己带坡（`Fade`、或两端 alpha 不同
  的渐变）时，这一项先画进一张隔离的组：组里戴填充的坡，页面上给组戴 `fading=`，两层透明度
  相乘，见「蒙版」。
- `Item::Math` 的 `parts` 是路径，照 `PathCmd` 画。

箭头不在 IR 里。`src/render/svg/mod.rs` 的 `arrows()` 用 `geom::arrow_ends`、`tips::shortening`、
`tips::seats`、`tips::placed` 取轮廓，PDF 走同一条路：实心头填充，空心头按 `tips::pen` 的
宽度描边。

## 蒙版

`Paint::Fade`、两端 alpha 不同的渐变、`Style.fading` 都落成 Luminosity 的 SMask。一张 mask
是一个 Form XObject：Resources 里放一条 DeviceGray 的 Function shading，Group 的 `/CS` 也是
DeviceGray，form 的内容就是 `sh`（径向的再先 `cm`）。

form 的 `BBox` 与 form 里的坐标都写 IR 的逻辑像素。`gs` 是在页面开头那条 `cm` 生效之后发出
的，[ISO 32000-2 11.6.5.1](https://ia601607.us.archive.org/2/items/iso-32000-2-2020-sponsored/ISO_32000-2-2020_sponsored.pdf#71#163#71)
把这条 `cm` 算进蒙版的坐标，所以 form 不再加 `/Matrix`。

三种来源的灰度坡：

- `Paint::Fade`：Radial，`coords=[0.5 0.5 0 0.5 0.5 0.5]`，坡是 0 处 `a`、0.85 处 `a`、1 处 0；
  `cm` 用 box 的宽高，把单位圆拉成椭圆。
- 渐变端点 alpha：Shade 复制颜色渐变的轴（`reach = 0.5*(|sin|+|cos|)`），Radial 复制同一
  条单位圆 `cm`。两端的 alpha 差小于 1e-6 就不做 mask，只写 `/ca`。
- `Style.fading`：框取 `item_bounds(item, 图自身的字体)`，与 `src/render/svg/mod.rs` 的 `masked` 同一
  组坡：`side` 沿角度线性；`circle` 到 `solid` 保持 1，再落到 0；`ring` 在 `solid` 处为 0，
  中点 `mid=(solid+1)/2` 处为 1，到 1 又回 0。mask 区域在墨迹框外放
  `m = max(0.5*max(w,h), 2)`。

`Ctx::alpha` 记着当前流里的 `(ca, CA, mask)`，与要写的一样就不重写。`gs` 只改它点名的参数，
所以从有 mask 的状态回到没有时必须显式写 `/SMask /None`。裁切组或遮罩作用域结束后清空缓存，
因为栈里的状态已经回退；只为渐变填充建立的局部裁剪栈不改透明度状态，也不清缓存。

`Style.fading` 与 `Paint::Fade`、或与两端 alpha 不同的渐变同时出现时是两张 mask。一个图形
状态只认一张 `/SMask`，所以这一项画进一张 `/Group << /S /Transparency /I true /CS /DeviceRGB >>`
的 Form：组的内容照常写，填充的坡是组自己的 SMask；页面在 `Do` 之前给组戴 `fading=` 的
SMask。两张坡的灰度相乘，与 SVG 里 `<g mask>` 套一个自带 alpha 的形状同口径。`Fade` 的颜色
本身写成不透明，透明度只由 mask 给。

## 数值与错误

- 写出前检查页面边界、图元几何、样式参数、颜色通道与公式部件里的数值，都必须通过
  `is_finite`；页面宽高为 0 或负也报错。库调用方直接构造的 IR 同样执行这项检查。
- 错误是 `String`，英文，与 `compile` 的 `Diag` 分开；CLI 印到 stderr 后退出。

## 测试

`tests/pdf.rs`：

- 一条线、一个矩形、一段文字，出 PDF 后以 `%PDF-` 开头；同一 `Figure` 连出两次，字节相同。
- `figures/tree.hxs` 出的文件里有 `/FontFile2`、`/ToUnicode`、`/Identity-H`；抽取文字用
  PyMuPDF 手工核过，字能选中。
- Mono 里的汉字、Ui 字体里没有的字，都是英文错误。
- `Fade`、两端 alpha 不同的渐变、`Style.fading` 的文件里有 `/SMask`、`/Luminosity` 与
  `/DeviceGray`；`ball` 有 `/FunctionType 3` 与四条 Type 2（五站四段）；蒙版之后回到无蒙版的
  状态里有 `/SMask /None`。
- 渐变端点 alpha 与 `fading=` 同在一项时写两条 `/SMask`，组带 `/I true`，填充的坡在组里、
  `fading=` 在组外。
- 五种图案各写一条 `/PatternType 1`、`/PaintType 1` 与 `/TilingType 1`，`dots` 的 `BBox` 是
  6.326277；图案仍能戴 `fading` 的 SMask。
- 字体子集：用 `NotoSansSC-ascii.ttf`（112 KB）出一份带字的 PDF，`/Length1` 小于原字体的一半，
  `/ToUnicode` 与 `/Identity-H` 仍在；`minimal.pdf` 随之缩小。
- CFF 字体（`tests/fixtures/cff-subset.otf`，Source Han Sans 的四个字母的子集）出
  `/CIDFontType0`、`/CIDFontType0C` 与 `/FontFile3`，没有 `/CIDFontType2`。
- 金样放 `tests/golden/pdf/`，逐字节比；升 `pdf-writer` 时说明字节变化。

## 与文档的同步

已同批改：

- `docs/HELIXLANG.md` 的 §3「三个出口」与 §8 的代码位置；
- `README.md` 的 PDF 一节与库示例；
- `CHANGELOG.md` 的 Unreleased。

## 已经落地的

1. `Cargo.toml` 加 `pdf-writer = "0.15"`，`src/lib.rs` 导出 `pdf` 模块。
2. `src/render/pdf/` 写页面、坐标、路径、`Solid`、`Clip`；`tests/pdf.rs` 覆盖写出结构、字体、遮罩、图案与金样。
3. 字体表、`ToUnicode`、文字与 `text_length`、缺字错误。
4. `Shade`、`Radial`、虚线、`double`。
5. `hxs --pdf` 与 `-o *.pdf`；金样 `tests/golden/pdf/minimal.pdf`、`shades.pdf` 与 `patterns.pdf`。
6. `Fade`（含 `shadow` 的副本）、渐变两端 alpha、`Style.fading` 走 Luminosity 的 SMask，
   `Ball` 写成五停点的径向坡；五种 `Pattern` 写成 Tiling Pattern。
7. 字体按页用到的字子集化：`subsetter 0.2`，`default-features = false`。`minimal.pdf` 从
   114 KB 降到几 KB；TTC 仍只取 index 0。
8. `fading=` 与填充自带的坡同用时，用一张隔离的组把两张 SMask 相乘；
   `tests/pdf.rs` 的 `a_fading_mask_multiplies_with_a_gradient_alpha` 钉住这一结构。
9. CFF 轮廓出 `CIDFontType0`，`/FontFile3` 里是子集容器中取出的裸 `CFF ` 表；
   `tests/fixtures/cff-subset.otf` 是测试字体，`tests/pdf.rs` 钉住字体对象的写法。
   `subsetter` 对 CFF 的输入回 OpenType 容器，所以写出端要读表目录。`CFF2` 不支持，也不
   打算做：要实例化就得引 skrifa，中文字体只有字重、没有四切面，收益不抵依赖。
10. 每个 cut 一份调用方给的脸：`Font` 带同族的粗体与斜体文件，`Cut::face` 按 cut 取；
   命令行 `--bold-font` / `--italic-font`，`tests/faces.rs` 钉住量宽、回退、PDF 嵌入与 SVG
   预览的 family。

## 还没定

- 中文的衬线：正体、粗体、斜体已能由调用方指定，`face=serif` 仍是内置的 ASCII 衬线；
  要换得给 `face=serif` 也开一条“调用方给文件”的路。
- 要不要给 `pdf-writer` 标版本上限。

## 整图替代文字

`pdf::to_pdf_with_alt` 将页面内容包在 MCID 为 0 的 Figure 中，结构树中的 Figure 指向该页与内容编号。
页面的 `StructParents` 为 0，父树的第零项指回该结构元素。替代文字写入 `Alt`。不传替代文字时仍按原样写出。
